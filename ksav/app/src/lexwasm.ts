// The in-editor wasm lexer: the engine's own `ksav-lex` crate compiled to a
// small synchronous WebAssembly module, compiled and installed on first use on
// the main thread.
//
// The engine's `scan` service is async, and synchronous readers (`deferred.scan`,
// `scan`, ...) cannot await it. This module closes that gap
// with the *same* Rust lexer rather than a second implementation: the engine's
// `scan` service and this module both call `ksav_lex::scan_parts`, so the
// passes, UTF-16 conversion and the #384 opener/closer split are one source.
//
// The interface is a few C-ABI exports — no wasm-bindgen, no imports, no JS
// glue to ship:
//
//   ksav_reserve(len) -> ptr        room for the UTF-8 input text
//   ksav_scan(len) -> out_len       scan the first len bytes of that buffer
//   ksav_result_ptr() -> ptr        the last answer's bytes
//   ksav_lex_abi() -> 5             refuse a stale artifact
//
// The answer is the aligned word layout documented in `ksav/lexwasm/src/lib.rs`
// (not the engine's JSON: on the 634 KB sefer the engine's JSON tree cost 527 ms
// to build and 770 ms to parse, while the lexer is 25 ms). `readLexWasm` takes
// typed-array views over the module's own memory and hands them to a reader,
// which builds the scan's facts straight out of them — no intermediate wire
// objects and no second validating/copying pass (#443).
//
// The module's bytes are emitted next to the .wasm by `npm run build:lex`
// (`ksav/tools/lexwasmbuild.mjs`) as `lexpkg/ksav_lex_wasm_bytes.ts`, and the
// module is compiled and installed on the first scan: the lexer is there
// synchronously, with no fetch and no fallback scanner.

import { LEX_WASM_BASE64 } from "./lexpkg/ksav_lex_wasm_bytes";

interface LexExports {
  memory: WebAssembly.Memory;
  ksav_reserve(len: number): number;
  ksav_scan(len: number): number;
  ksav_result_ptr(): number;
  ksav_classify(len: number): number;
  ksav_args(len: number, from: number, to: number, mode: number): number;
  ksav_is_name_start(c: number): number;
  ksav_is_name_ch(c: number): number;
  ksav_lang_en(c: number): number;
  ksav_lex_abi(): number;
  ksav_note_dest(cmd_len: number, args_len: number): number;
  ksav_note_destination(text_len: number, from: number, cmd_len: number): number;
  ksav_file_body(
    text_len: number,
    entry_len: number,
    name_len: number,
    companion_len: number,
    heads_count: number,
    home_code: number,
    grouped: number,
    near: number,
  ): number;
  ksav_note_ptr(): number;
}

/**
 * The lexer's answer as one word view over the module's memory (ABI 3).
 *
 * `words` is the whole result buffer: the 24-word header followed by every
 * section, all offsets in words (`LEX_HEADER`). The view is valid only inside
 * the `readLexWasm` callback: the next scan rewrites the result buffer. A
 * reader that keeps a fact copies it out there.
 *
 * Section shapes are documented in `ksav/lexwasm/src/lib.rs`; in short:
 * frames stride 4 (`open, close, name, flags`), closers stride 1
 * (`pos * 2 + structural`), ranges stride 2 (`from`, `to` with bit 31 marking
 * an unterminated comment/raw), closes stride 2 (`open, close`), heads stride 4
 * (`from, nameFrom, nameTo, flags`), names as byte offsets into a UTF-8 blob.
 */
export interface LexImage {
  words: Int32Array;
}

/** The header word indices of the ABI-3 result layout (`ksav/lexwasm/src/lib.rs`). */
export const LEX_HEADER = {
  textLength: 0,
  frameCount: 1,
  frameOffset: 2,
  closerCount: 3,
  closerOffset: 4,
  commentCount: 5,
  commentOffset: 6,
  strictCommentCount: 7,
  strictCommentOffset: 8,
  rawCount: 9,
  rawOffset: 10,
  stringCount: 11,
  stringOffset: 12,
  groupCount: 13,
  groupOffset: 14,
  closeCount: 15,
  closeOffset: 16,
  headCount: 17,
  headOffset: 18,
  nameCount: 19,
  nameOffsetOffset: 20,
  nameBlobLength: 21,
  nameBlobOffset: 22,
  passes: 23,
  nodeCount: 24,
  nodeOffset: 25,
  nodeGroupCount: 26,
  nodeGroupOffset: 27,
  cellRefCount: 28,
  cellRefOffset: 29,
  valueCount: 30,
  valueOffset: 31,
} as const;

/** The fixed header's length in words. */
const LEX_HEADER_WORDS = 32;

let installed: LexExports | null = null;
let calls = 0;
let failures = 0;
let lastError: string | null = null;

const encoder = new TextEncoder();

// The module's input buffer, cached between calls: a view into wasm memory
// stays valid until the memory grows, and `ksav_reserve` does not move it once
// the capacity is there.
let inputPtr = 0;
let inputCapacity = 0;
let inputView: Uint8Array | null = null;

function exportsOf(instance: WebAssembly.Instance): LexExports {
  // The module's exports are checked by name below; typing them as the ABI
  // shape beside the DOM's own index signature is what lets the check and the
  // calls read the same object.
  const ex = instance.exports as WebAssembly.Exports & Partial<LexExports>;
  if (typeof ex.ksav_reserve !== "function" || typeof ex.ksav_scan !== "function" ||
      typeof ex.ksav_result_ptr !== "function" ||
      typeof ex.ksav_note_dest !== "function" || typeof ex.ksav_note_destination !== "function" ||
      typeof ex.ksav_file_body !== "function" ||
      typeof ex.ksav_note_ptr !== "function" ||
      !(ex.memory instanceof WebAssembly.Memory)) {
    throw new Error("lexwasm: the module does not export the ksav_lex ABI");
  }
  if (ex.ksav_lex_abi?.() !== 5 || typeof ex.ksav_classify !== "function") {
    throw new Error("lexwasm: unexpected lexer ABI version");
  }
  return ex as LexExports;
}

/** Install a compiled module or instance, synchronously. */
export function installLexWasm(source: BufferSource | WebAssembly.Module | WebAssembly.Instance): void {
  const instance = source instanceof WebAssembly.Instance
    ? source
    : new WebAssembly.Instance(
        source instanceof WebAssembly.Module ? source : new WebAssembly.Module(source),
        {},
      );
  installed = exportsOf(instance);
  inputPtr = 0;
  inputCapacity = 0;
  inputView = null;
  lastError = null;
}

/** The module's bytes from the base64 build output. */
function wasmBytes(): Uint8Array {
  const binary = atob(LEX_WASM_BASE64);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);
  return bytes;
}

/** Compile and install the shipped module, synchronously, on first use. */
function installEmbedded(): LexExports {
  if (installed === null) installLexWasm(wasmBytes());
  return installed as LexExports;
}

/** Whether the wasm lexer is installed and will be used by `readLexWasm`. */
export function lexWasmReady(): boolean {
  return installed !== null;
}

/** Scans actually answered by the wasm lexer since the last reset. */
export function lexWasmCalls(): number {
  return calls;
}

/** Calls that fell back to the TypeScript scanner because the module failed. */
export function lexWasmFailures(): number {
  return failures;
}

/** The last load or call error, for a diagnostic; null after success. */
export function lexWasmError(): string | null {
  return lastError;
}

export function resetLexWasmCounters(): void {
  calls = 0;
  failures = 0;
}

/**
 * Scan `text` through the module and hand the answer's typed-array views to
 * `read`. Null when the module is not installed or failed (the caller then
 * scans in TypeScript); the failure is counted and recorded.
 */
export function readLexWasm<T>(text: string, read: (image: LexImage) => T): T | null {
  try {
    const ex = installed ?? installEmbedded();
    // Encode straight into the module's input buffer: a UTF-16 unit takes at
    // most three UTF-8 bytes, so `3 * length` always fits.
    let capacity = text.length * 3 + 4;
    let view: Uint8Array;
    if (inputView !== null && inputCapacity >= capacity) {
      view = inputView.buffer === ex.memory.buffer
        ? inputView
        : (inputView = new Uint8Array(ex.memory.buffer, inputPtr, inputCapacity));
    } else {
      capacity = Math.max(capacity, 4096);
      inputPtr = ex.ksav_reserve(capacity);
      if (!inputPtr) throw new Error("lexwasm: reservation failed");
      inputCapacity = capacity;
      view = inputView = new Uint8Array(ex.memory.buffer, inputPtr, capacity);
    }
    let encoded = encoder.encodeInto(text, view);
    if (encoded.read < text.length) {
      capacity = capacity * 2 + 64;
      inputPtr = ex.ksav_reserve(capacity);
      inputCapacity = capacity;
      view = inputView = new Uint8Array(ex.memory.buffer, inputPtr, capacity);
      encoded = encoder.encodeInto(text, view);
      if (encoded.read < text.length) throw new Error("lexwasm: input did not fit");
    }
    const length = ex.ksav_scan(encoded.written);
    if (length < 0) throw new Error("lexwasm: scan refused the input");
    const base = ex.ksav_result_ptr();
    const buffer = ex.memory.buffer;
    if ((base & 3) !== 0 || (length & 3) !== 0 || base + length > buffer.byteLength) {
      throw new Error("lexwasm: answer outside module memory");
    }
    const words = new Int32Array(buffer, base, length >> 2);
    if (words.length < LEX_HEADER_WORDS) throw new Error("lexwasm: answer shorter than its header");
    const image: LexImage = { words };
    const answer = read(image);
    calls++;
    return answer;
  } catch (err) {
    failures++;
    lastError = err instanceof Error ? err.message : String(err);
    return null;
  }
}

/** Room for `capacity` UTF-8 bytes in the module's input buffer. */
function noteInput(ex: LexExports, capacity: number): Uint8Array {
  if (inputView !== null && inputCapacity >= capacity && inputView.buffer === ex.memory.buffer) {
    return inputView;
  }
  inputCapacity = Math.max(capacity, 4096);
  inputPtr = ex.ksav_reserve(inputCapacity);
  if (!inputPtr) throw new Error("lexwasm: reservation failed");
  inputView = new Uint8Array(ex.memory.buffer, inputPtr, inputCapacity);
  return inputView;
}

const decoder = new TextDecoder();

/** The destination a note's arguments name — `channels.pickFor` in Rust. */
export function lexNoteDestination(
  command: string,
  args: string,
): { dest: string; region: string | null } {
  const ex = installed ?? installEmbedded();
  const cmd = encoder.encode(command);
  const arg = encoder.encode(args);
  const view = noteInput(ex, cmd.length + arg.length);
  if (ex.memory.buffer !== view.buffer) return lexNoteDestination(command, args);
  view.set(cmd, 0);
  view.set(arg, cmd.length);
  const length = ex.ksav_note_dest(cmd.length, arg.length);
  if (length < 0) throw new Error("lexwasm: the note destination was refused");
  const ptr = ex.ksav_note_ptr();
  const bytes = new Uint8Array(ex.memory.buffer, ptr, length);
  const nul = bytes.indexOf(0);
  if (nul < 0) throw new Error("lexwasm: malformed note destination");
  const dest = decoder.decode(bytes.subarray(0, nul));
  const region = nul + 1 < length ? decoder.decode(bytes.subarray(nul + 1)) : null;
  return { dest, region };
}

/** Read a note's own argument list at `from` in `text` — the Rust answer. */
export function lexNoteDestinationAt(
  text: string,
  from: number,
  command: string,
): { dest: string; region: string | null } {
  const ex = installed ?? installEmbedded();
  const t = encoder.encode(text);
  const cmd = encoder.encode(command);
  const view = noteInput(ex, t.length + cmd.length);
  if (ex.memory.buffer !== view.buffer) return lexNoteDestinationAt(text, from, command);
  view.set(t, 0);
  view.set(cmd, t.length);
  const length = ex.ksav_note_destination(t.length, from, cmd.length);
  if (length < 0) throw new Error("lexwasm: the note destination was refused");
  const ptr = ex.ksav_note_ptr();
  const bytes = new Uint8Array(ex.memory.buffer, ptr, length);
  const nul = bytes.indexOf(0);
  if (nul < 0) throw new Error("lexwasm: malformed note destination");
  const dest = decoder.decode(bytes.subarray(0, nul));
  const region = nul + 1 < length ? decoder.decode(bytes.subarray(nul + 1)) : null;
  return { dest, region };
}

export interface FiledBody {
  text: string;
  at: number;
  insertAt?: number;
  definitionFrom?: number;
  errand?: { file: string; entry: string };
}

const HOME_CODE: Record<string, number> = { inline: 1, file: 1, section: 2, companion: 3 };

/** Where a new deferred body is filed, and the text with it in — in Rust. */
export function lexFileNewBody(
  text: string,
  entry: string,
  name: string | undefined,
  grouped: boolean,
  home: string,
  near: number,
  companion: string,
  heads: readonly { from: number; to: number; sectionEnd: number }[],
): FiledBody {
  const ex = installed ?? installEmbedded();
  const t = encoder.encode(text);
  const e = encoder.encode(entry);
  const n = encoder.encode(name ?? "");
  const c = encoder.encode(companion);
  const h = new Uint8Array(heads.length * 12);
  const hv = new DataView(h.buffer);
  for (let i = 0; i < heads.length; i++) {
    hv.setUint32(i * 12, heads[i].from, true);
    hv.setUint32(i * 12 + 4, heads[i].to, true);
    hv.setUint32(i * 12 + 8, heads[i].sectionEnd, true);
  }
  const total = t.length + e.length + n.length + c.length + h.length;
  const view = noteInput(ex, total);
  if (ex.memory.buffer !== view.buffer) {
    return lexFileNewBody(text, entry, name, grouped, home, near, companion, heads);
  }
  let at = 0;
  view.set(t, at);
  at += t.length;
  view.set(e, at);
  at += e.length;
  view.set(n, at);
  at += n.length;
  view.set(c, at);
  at += c.length;
  view.set(h, at);
  const length = ex.ksav_file_body(
    t.length,
    e.length,
    name === undefined ? 0 : n.length,
    c.length,
    heads.length,
    HOME_CODE[home] ?? 1,
    grouped ? 1 : 0,
    near,
  );
  if (length < 0) throw new Error("lexwasm: the note filing was refused");
  const ptr = ex.ksav_note_ptr();
  const buffer = ex.memory.buffer;
  if (ptr + length > buffer.byteLength) throw new Error("lexwasm: answer outside module memory");
  const dv = new DataView(buffer, ptr, length);
  const word = (i: number) => dv.getUint32(i * 4, true);
  const missing = 0xffffffff;
  const at16 = word(0);
  const insertAt = word(1);
  const definitionFrom = word(2);
  const hasErrand = word(3) === 1;
  const errandLen = word(4);
  const textLen = word(5);
  let off = 24;
  const file = hasErrand ? decoder.decode(new Uint8Array(buffer, ptr + off, errandLen)) : "";
  off += errandLen;
  const outText = decoder.decode(new Uint8Array(buffer, ptr + off, textLen));
  return {
    text: outText,
    at: at16,
    insertAt: insertAt === missing ? undefined : insertAt,
    definitionFrom: definitionFrom === missing ? undefined : definitionFrom,
    errand: hasErrand ? { file, entry } : undefined,
  };
}

/** The facts a node classification needs, as `ksav_classify` reads them. */
export interface ClassifyFacts {
  heads: readonly { from: number; nameFrom: number; nameTo: number; hash: boolean; ctx: "content" | "code" }[];
  closes: readonly (readonly [number, number])[];
  comments: readonly { from: number; to: number; unterminated?: boolean }[];
  raws: readonly { from: number; to: number; unterminated?: boolean }[];
  strings: readonly { from: number; to: number }[];
}

/**
 * Ask the module to classify calls from facts a caller already has.
 *
 * Used by the engine scan wire (hydration and the changed-window splice): the
 * engine supplied the lexical facts, so the module must not lex the text
 * again, only decide what each call is. The packed request is the layout the
 * Rust `ksav_classify` reads: six u32 header words (text bytes, head, close,
 * comment, raw, string counts), the UTF-8 text padded to a word, then heads
 * (stride 4), closes (2), comments (2), raws (2) and strings (2), all u32
 * little-endian. The answer has the ABI-5 header with only the node, group,
 * cell-reference, value and name sections filled.
 */
export function classifyWithWasm<T>(text: string, facts: ClassifyFacts, read: (image: LexImage) => T): T {
  try {
    const ex = installed ?? installEmbedded();
    const encoded = encoder.encode(text);
    const textBytes = encoded.length;
    const pad = (4 - (textBytes & 3)) & 3;
    const total =
      24 +
      textBytes +
      pad +
      facts.heads.length * 16 +
      facts.closes.length * 8 +
      facts.comments.length * 8 +
      facts.raws.length * 8 +
      facts.strings.length * 8;
    const ptr = ex.ksav_reserve(total);
    if (!ptr) throw new Error("lexwasm: reservation failed");
    const bytes = new Uint8Array(ex.memory.buffer, ptr, total);
    const view = new DataView(bytes.buffer, bytes.byteOffset, total);
    view.setUint32(0, textBytes, true);
    view.setUint32(4, facts.heads.length, true);
    view.setUint32(8, facts.closes.length, true);
    view.setUint32(12, facts.comments.length, true);
    view.setUint32(16, facts.raws.length, true);
    view.setUint32(20, facts.strings.length, true);
    bytes.set(encoded, 24);
    let at = 24 + textBytes + pad;
    for (const h of facts.heads) {
      view.setUint32(at, h.from, true);
      view.setUint32(at + 4, h.nameFrom, true);
      view.setUint32(at + 8, h.nameTo, true);
      view.setUint32(at + 12, (h.hash ? 1 : 0) | (h.ctx === "code" ? 2 : 0), true);
      at += 16;
    }
    for (const [open, close] of facts.closes) {
      view.setUint32(at, open, true);
      view.setUint32(at + 4, close, true);
      at += 8;
    }
    const writeRange = (r: { from: number; to: number; unterminated?: boolean }): void => {
      view.setUint32(at, r.from, true);
      view.setUint32(at + 4, (r.to | (r.unterminated ? 0x80000000 : 0)) >>> 0, true);
      at += 8;
    };
    for (const c of facts.comments) writeRange(c);
    for (const r of facts.raws) writeRange(r);
    for (const s of facts.strings) writeRange(s);
    const length = ex.ksav_classify(total);
    if (length < 0) throw new Error("lexwasm: classification refused the input");
    const base = ex.ksav_result_ptr();
    const buffer = ex.memory.buffer;
    if ((base & 3) !== 0 || (length & 3) !== 0 || base + length > buffer.byteLength) {
      throw new Error("lexwasm: answer outside module memory");
    }
    const words = new Int32Array(buffer, base, length >> 2);
    if (words.length < LEX_HEADER_WORDS) throw new Error("lexwasm: answer shorter than its header");
    const answer = read({ words });
    inputPtr = ptr;
    inputCapacity = total;
    inputView = null;
    return answer;
  } catch (err) {
    failures++;
    lastError = err instanceof Error ? err.message : String(err);
    throw err instanceof Error ? err : new Error(String(err));
  }
}

/** One call into the module's argument walker. */
function withArgsText<T>(text: string, from: number, to: number, mode: number, read: (words: Int32Array) => T): T {
  try {
    const ex = installed ?? installEmbedded();
    const encoded = encoder.encode(text);
    const ptr = ex.ksav_reserve(encoded.length || 1);
    if (!ptr) throw new Error("lexwasm: reservation failed");
    if (encoded.length > 0) new Uint8Array(ex.memory.buffer, ptr, encoded.length).set(encoded);
    const length = ex.ksav_args(encoded.length, from, to, mode);
    if (length < 0) throw new Error("lexwasm: argument walk refused the input");
    const base = ex.ksav_result_ptr();
    const buffer = ex.memory.buffer;
    if ((base & 3) !== 0 || (length & 3) !== 0 || base + length > buffer.byteLength) {
      throw new Error("lexwasm: answer outside module memory");
    }
    return read(new Int32Array(buffer, base, length >> 2));
  } catch (err) {
    failures++;
    lastError = err instanceof Error ? err.message : String(err);
    throw err instanceof Error ? err : new Error(String(err));
  }
}

/**
 * `spans.ts::splitArgs` / `splitArgsRaw` from the engine's lexer rules.
 *
 * Only the stretch asked about crosses into the module. The walk reads nothing
 * outside it, and a drawing asks this once per command: sending the document
 * each time made the cost of a sefer quadratic.
 */
export function wasmSplitArgs(text: string, from: number, to: number, raw: boolean): { from: number; to: number }[] {
  const end = Math.min(to, text.length);
  const start = Math.min(from, end);
  const part = text.slice(start, end);
  return withArgsText(part, 0, part.length, raw ? 1 : 0, (words) => {
    const count = words[0];
    if (count < 0 || words.length < 1 + count * 2) throw new Error("lexwasm: argument answer too short");
    const out = new Array<{ from: number; to: number }>(count);
    for (let i = 0; i < count; i++) out[i] = { from: start + words[1 + i * 2], to: start + words[2 + i * 2] };
    return out;
  });
}

/** `spans.ts::topLevelColon` from the engine's lexer rules. */
export function wasmTopLevelColon(text: string, from: number, to: number): number {
  const end = Math.min(to, text.length);
  const start = Math.min(from, end);
  const part = text.slice(start, end);
  return withArgsText(part, 0, part.length, 2, (words) => {
    if (words.length < 1) throw new Error("lexwasm: argument answer too short");
    return words[0] === 0 ? -1 : start + words[0] - 1;
  });
}

/** Whether a UTF-16 code unit may begin a command name, from the lexer's rule. */
export function wasmIsNameStart(c: number): boolean {
  return (installed ?? installEmbedded()).ksav_is_name_start(c) === 1;
}

/** Whether a UTF-16 code unit may continue a command name. */
export function wasmIsNameCh(c: number): boolean {
  return (installed ?? installEmbedded()).ksav_is_name_ch(c) === 1;
}

/** Whether a command name's first character is Latin (English spelling). */
export function wasmLangEn(c: number): boolean {
  return (installed ?? installEmbedded()).ksav_lang_en(c) === 1;
}

/** One past the name that begins at `at`, or `at` itself. */
export function wasmNameEnd(text: string, at: number): number {
  if (at >= text.length || !wasmIsNameStart(text.charCodeAt(at))) return at;
  let end = at + 1;
  while (end < text.length && wasmIsNameCh(text.charCodeAt(end))) end++;
  return end;
}

/** The start of the name ending at `end`, or `end` itself. */
export function wasmNameStartBefore(text: string, end: number): number {
  const stop = Math.min(end, text.length);
  let i = stop;
  while (i > 0 && wasmIsNameCh(text.charCodeAt(i - 1))) i--;
  return i < stop && wasmIsNameStart(text.charCodeAt(i)) ? i : stop;
}
