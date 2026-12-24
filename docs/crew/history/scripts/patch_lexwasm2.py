p = '~/.cache/ksav-crew/w-scan/ksav/app/src/lexwasm.ts'
s = open(p).read()

s = s.replace('''// Nothing here runs at import: a build without the artifact stays on the
// TypeScript scanner until `loadLexWasm()` succeeds (or a test installs bytes).''',
'''// The module's bytes are emitted next to the .wasm by `npm run build:lex`
// (`ksav/tools/lexwasmbuild.mjs`) as `lexpkg/ksav_lex_wasm_bytes.ts`, and the
// module is compiled and installed on the first scan: the lexer is there
// synchronously, with no fetch and no fallback scanner.''')

s = s.replace('''// The in-editor wasm lexer: the engine's own `ksav-lex` crate compiled to a
// small synchronous WebAssembly module, loaded once at startup on the main
// thread.''', '''// The in-editor wasm lexer: the engine's own `ksav-lex` crate compiled to a
// small synchronous WebAssembly module, compiled and installed on first use on
// the main thread.''')

# add import after the leading comment block (before interface LexExports)
s = s.replace('''interface LexExports {''', '''import { LEX_WASM_BASE64 } from "./lexpkg/ksav_lex_wasm_bytes";

interface LexExports {''')

# ensureInstalled helper + readLexWasm start
s = s.replace('''/** Whether the wasm lexer is installed and will be used by `readLexWasm`. */''',
'''/** The module's bytes from the base64 build output. */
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

/** Whether the wasm lexer is installed and will be used by `readLexWasm`. */''')

s = s.replace('''export function readLexWasm<T>(text: string, read: (image: LexImage) => T): T | null {
  const ex = installed;
  if (!ex) return null;
  try {''', '''export function readLexWasm<T>(text: string, read: (image: LexImage) => T): T | null {
  try {
    const ex = installed ?? installEmbedded();''')

# remove defaultLexWasmUrl and loadLexWasm
start = s.index("/** The URL the dev server and a bundled app serve the module at. */")
end = s.index("\n", s.rindex("}"))  # end of file
# find the loader block precisely: from comment to EOF
s = s[:start].rstrip() + "\n"
open(p, 'w').write(s)
print("ok")
