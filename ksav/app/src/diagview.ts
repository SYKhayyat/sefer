// Putting a diagnostic somewhere the writer can act on it.
//
// # Where it goes, and why not the status strip (#124)
//
// It went in the status bar: a 32px strip at the bottom of the window with
// `overflow: hidden` and an ellipsis. A compiler message is a sentence — the one
// that made this a bug was 1,215px of text in a 957px slot — so the writer got
// the first two thirds of the reason their sefer would not compile, and the UAT
// report put it as *"the preview covers the message"*.
//
// The strip was never the right owner. It is chrome for one-word facts ("ready",
// "3 pages"), and it is the only place in the window that cannot grow. So
// diagnostics have their own region now, above the status bar and **in the
// layout** rather than over it: it takes the space it needs and the panes get the
// rest, which is the only arrangement in which "cannot be obscured by the
// preview" is true by construction instead of by stacking order.
//
// The engine now reports a line, a column, the command a message is about and the
// nearest real command when the one written does not exist (see
// `engine/src/diagnostics.rs`). This module is the other half: turning that into
// one line of status bar, one mark in the editor, and one click that goes there.
//
// Two arithmetic facts have to be right and are the whole reason this is a module
// with tests rather than four lines in `main.ts`:
//
//  1. **The engine counts lines in the body it was sent, not in the document the
//     writer sees.** `compile.ts` prepends the custom-command preamble, so every
//     line the engine reports is offset by however many lines that preamble has.
//     The caller knows what it prepended; the engine cannot.
//  2. **Bracket healing does not move lines.** The speculative compile sends the
//     *healed* copy, so a line number could in principle be about text the writer
//     did not type. It cannot be: healing only inserts closers and deletes stray
//     ones, and neither is a newline. There is a test below that holds that,
//     because if it ever stops being true every line number here becomes a lie.

import type { Diagnostic } from "./api";
import { getLang, t, tf, type Lang } from "./i18n";

export interface Shown {
  /** The diagnostic, unchanged. */
  d: Diagnostic;
  /** 1-based line in the *writer's* document, or null when there is none. */
  line: number | null;
  /** 1-based column, or null. */
  column: number | null;
  /** The one line a compact notice shows: location and a shortened message. */
  said: string;
  /**
   * The whole message, for the problems region.
   *
   * `said` is what identifies a diagnostic for dismissal and what fits in a
   * strip; this is what the writer has to read to fix the document, so it is not
   * shortened. Whitespace is collapsed, because a compiler wraps its own
   * messages at eighty columns and those newlines are not the writer's.
   */
  detail: string;
  /** The preamble lines `line` was counted past, kept so it can be worded again. */
  offset: number;
  /** Set for the writer view, which hides the compiler's own words. */
  plain?: boolean;
}

/**
 * How many lines a preamble occupies in front of the body.
 *
 * `compile.ts` builds `preamble + "\n\n" + body`, so the body starts on the line
 * after the blank one — that is `lines(preamble) + 2` lines down, and the offset
 * to subtract is one less than the line the body's first line becomes.
 */
export function preambleLines(preamble: string | undefined): number {
  const text = preamble?.trim();
  if (!text) return 0;
  return text.split("\n").length + 1;
}

/** An engine line, in the writer's own document. */
export function lineInDocument(engineLine: number | null | undefined, offset: number): number | null {
  if (engineLine == null) return null;
  const line = engineLine - offset;
  // A line inside the preamble is not a line in the document. Saying nothing is
  // the honest answer; pointing at the writer's line 1 would be a wrong ref.
  return line >= 1 ? line : null;
}

/** How much of a message the status bar will show before it is cut. */
export const MAX_MESSAGE_CHARS = 200;

export function shorten(msg: string, max = MAX_MESSAGE_CHARS): string {
  const oneLine = onOneLine(msg);
  return oneLine.length > max ? oneLine.slice(0, max - 1) + "…" : oneLine;
}

/** A compiler message as one line: its own wrapping is not the writer's. */
function onOneLine(msg: string): string {
  return msg.replace(/\s+/g, " ").trim();
}

/**
 * One language's half of a bilingual `"… · …"` message.
 *
 * The engine joins with `" · "` and `diagnostics.ts` with `"  ·  "`; the wider
 * separator is looked for first, because its halves may contain the narrow one.
 * A message with no separator is returned whole.
 */
export function oneLanguage(message: string, lang: Lang = getLang()): string {
  const sep = message.includes("  ·  ") ? "  ·  " : " · ";
  const at = message.indexOf(sep);
  if (at < 0) return message;
  return lang === "he" ? message.slice(0, at) : message.slice(at + sep.length);
}

/**
 * The writer view's sentence for a diagnostic: the interface language, what to
 * do, and no markup — that writer cannot see a `#` or a bracket, so a message
 * about one names nothing they can look for.
 *
 * Classified from Typst's own `raw` text, in the order `rephrase` in
 * `engine/src/diagnostics.rs` tries its families.
 */
export function plainSaid(d: Diagnostic): string {
  const raw = (d.raw || d.message).split("\n")[0];
  const lower = raw.toLowerCase();
  const bare = (name: string) => name.replace(/^#/, "");
  // Our own panics arrive already written for a writer, in both languages.
  const ours = raw.startsWith("panicked with: ") && d.message.includes(" · ");
  if (!ours) {
    if (raw.startsWith("unknown variable: ")) {
      const name = raw.slice("unknown variable: ".length).trim();
      return d.did_you_mean
        ? tf("diagPlainUnknownMeant", name, bare(d.did_you_mean))
        : tf("diagPlainUnknown", name);
    }
    if (raw.startsWith("missing argument: ")) return t("diagPlainMissing");
    if (lower.includes("unclosed string")) return t("diagPlainQuote");
    if (lower.startsWith("label `") && lower.includes("does not exist")) {
      const name = (raw.split("`")[1] ?? "").replace(/^<|>$/g, "");
      return tf("diagPlainRef", name);
    }
    if (lower.includes("unclosed delimiter")) return t("diagPlainUnclosed");
    if (lower.includes("unexpected argument")) return t("diagPlainExtra");
    if (lower.includes("unknown font family") || lower.includes("no font could be found")) {
      return t("diagPlainFont");
    }
    if (/packages[\\/]/.test(lower)) return t("diagPlainPackage");
    if (lower.includes("file not found") || lower.includes("failed to load")) return t("diagPlainFile");
    if (lower.includes("maximum") && lower.includes("depth")) return t("diagPlainDeep");
    if (lower.includes("index out of bounds")) return t("diagPlainList");
    if (/^expected .*, found /.test(lower) || lower.startsWith("cannot ")) return t("diagPlainValue");
    if (/expected|not valid in code|preceding hash/.test(lower)) return t("diagPlainSyntax");
    // An error nobody has put into two languages is the compiler's English.
    if (d.severity === "error" && !d.message.includes(" · ")) return t("diagPlainOther");
  }
  return onOneLine(oneLanguage(d.message)).replace(/#/g, "");
}

/**
 * One diagnostic, ready to show.
 *
 * The line comes first, because it is the thing the writer acts on, and it is
 * omitted rather than faked when there is none.
 */
export function show(d: Diagnostic, offset: number, writer = false): Shown {
  // The preamble offset belongs to the *open* document. A line reported from an
  // included chapter is already that chapter's own line — the engine's line map
  // put it there — and subtracting a preamble the chapter never carried would
  // move it, always in the direction of pointing at the wrong line.
  const fromPart = !!d.file;
  const line = fromPart ? (d.line ?? null) : lineInDocument(d.line, offset);
  const column = line == null ? null : (d.column ?? null);
  // The prefix is interface text: it reads in whichever language the window
  // is in, and the line number and column ride after it unchanged.
  const at =
    line == null
      ? ""
      : tf("diagLine", String(line)) + (column == null ? "" : `:${column}`);
  // The chapter's name in front of the line number, because in a twelve-chapter
  // sefer "line 12" is not a location.
  const where = !at && !fromPart ? "" : `${d.file ? `${d.file} · ` : ""}${at}${at ? " · " : ""}`;
  if (!writer) {
    return { d, offset, line, column, said: where + shorten(d.message), detail: where + onOneLine(d.message) };
  }
  // The writer view: no column, which counts characters that view does not show.
  const sentence = plainSaid(d);
  const chapter = d.file ? `${d.file} · ` : "";
  // That writer has no line numbers: the place is named by the words on it. A
  // line of an included chapter is not on screen to be quoted.
  const near = line == null || fromPart ? "" : clip(wordsAtLine(line));
  const detail = chapter + (near ? tf("diagPlainNear", near, sentence) : sentence);
  return { d, offset, line, column, said: shorten(detail), detail, plain: true };
}

export function shown(diags: Diagnostic[], offset: number, writer = false): Shown[] {
  return diags.map((d) => show(d, offset, writer));
}

/** Installed by the shell: the words the writing view shows on a line. */
let wordsAtLine: (line: number) => string = () => "";
export function onWordsAtLine(fn: (line: number) => string) {
  wordsAtLine = fn;
}

/** Enough words to find a place by. */
function clip(words: string): string {
  const all = onOneLine(words).split(" ");
  return all.length > 6 ? all.slice(0, 6).join(" ") + "…" : all.join(" ");
}

/**
 * The lines to mark in the editor, deduplicated and in order.
 *
 * Two diagnostics on one line is one mark. Marking twice draws the underline
 * twice and makes a single mistake look like two.
 */
export function markedLines(list: Shown[]): number[] {
  const lines = new Set<number>();
  // Only the open document's own errors. A line number from an included chapter
  // means nothing here, and underlining it would mark an innocent line.
  for (const s of list) {
    if (s.line != null && s.d.severity === "error" && !s.d.file) lines.add(s.line);
  }
  return [...lines].sort((a, b) => a - b);
}

/** Installed by the shell, so this module need not know about CodeMirror. */
let goToLine: (line: number, column: number | null) => void = () => {};
export function onGoToLine(fn: (line: number, column: number | null) => void) {
  goToLine = fn;
}

/** Take the writer to a line of the open document, for a panel that names one. */
export function goTo(line: number): void {
  goToLine(line, null);
}

/**
 * Installed by the shell: go to a line in an *included* document.
 *
 * Separate from `goToLine` because it is a different act — that one moves the
 * cursor, this one opens another document first. Without it, clicking an error
 * from chapter three would move the cursor to line 12 of whatever is open, which
 * is a confidently wrong answer and worse than no link at all.
 */
let goToPart: (file: string, line: number, column: number | null) => void = () => {};
export function onGoToPart(fn: (file: string, line: number, column: number | null) => void) {
  goToPart = fn;
}

/** Installed by the shell: mark these lines as holding an error, and no others. */
let markLines: (lines: number[]) => void = () => {};
export function onMarkLines(fn: (lines: number[]) => void) {
  markLines = fn;
}

/**
 * The diagnostics the writer has waved away — each one, by what it says.
 *
 * A compile fires on a 250 ms debounce after every keystroke, so a message about
 * something the writer is not currently editing — a font with no italic, say —
 * redraws itself over and over and there has to be a way to make it stop.
 *
 * This was one signature over the whole *set*, and it did not work, in two
 * separate ways that the report *"I have to re-dismiss the italics warning on
 * each new compile"* only shows the first of:
 *
 *   - the signature contained each diagnostic's **line number**, so typing
 *     anything above the warning renumbered it and dropped the dismissal — see
 *     `keyOf`;
 *   - and it was one key for the whole list, so fixing an unrelated error
 *     changed the set and brought every waved-away warning back with it.
 *
 * Both are the same mistake: the dismissal was attached to something other than
 * the thing being dismissed. A `Set` of individual keys is what "I have seen
 * this one" actually means, and it keeps the property the old design was after —
 * a genuinely new message has a key nobody has dismissed, so it is never
 * swallowed.
 */
const dismissed = new Set<string>();

/**
 * What identifies **one** diagnostic, for as long as the writer keeps typing.
 *
 * The file and the message, and deliberately **not the line**.
 *
 * # Why the line had to go
 *
 * The report was *"I have to re-dismiss the italics warning on each new
 * compile"*, and the reason is that this key used to be `line:said` over the
 * whole set. A compile fires 250 ms after a keystroke; a keystroke on any line
 * above the `#נטוי` renumbers it; the key changes; the dismissal is gone. So the
 * one act that redraws the banner — typing — was also the act that un-dismissed
 * it, and the feature could only work for a writer who had stopped writing.
 *
 * A warning that a font has no italic face is not *about* a line. It is about
 * the document's typography, and it is the same warning wherever the words move
 * to. Keying on what a diagnostic *says* rather than where it currently sits is
 * what makes "I have seen this" mean anything across an edit.
 *
 * # What that costs, stated rather than discovered
 *
 * Two occurrences of one message at two places share a key, so dismissing
 * either dismisses both. For the warnings this is aimed at — a missing face, a
 * font substitution, a capability the family does not have — that is not a cost
 * but the point: it is one fact about the document, reported once per site.
 *
 * It would be a real cost for errors, where two unclosed brackets are two
 * separate things to go and fix. Which is why errors are not dismissible at
 * all; see `canDismiss`.
 */
export function keyOf(s: Shown): string {
  return `${s.d.file ?? ""} ${s.d.message}`;
}

/**
 * Whether the writer may wave this one away.
 *
 * Warnings, and only warnings. An error means the document did not compile —
 * there is no page, and a banner offering to stop mentioning that would be the
 * product agreeing to lie about whether the writer's sefer exists. The old
 * dismissal made no distinction and could silence a failed compile, which
 * nobody had noticed because it also silenced itself on the next keystroke.
 */
function canDismiss(s: Shown): boolean {
  return s.d.severity !== "error";
}

/**
 * Forget every dismissal — called when the writer opens another document.
 *
 * The keys carry no document in them, and giving them one would be the wrong
 * repair: these messages come from the *engine*, about a compile, and the
 * engine's `file` is a part of the sefer rather than a library id. Clearing on
 * open says the same thing more simply, and says it in the place that knows a
 * document changed.
 *
 * It matters because the warnings this silences are claims about a document's
 * own typography. "This family has no italic face" is true of the sefer being
 * set, not of Ksav, and carrying a dismissal from one document into the next
 * would hide a real fact about the second one on the strength of the writer
 * having accepted it about the first.
 */
export function forgetDismissed(): void {
  dismissed.clear();
  // Opening the warnings was a look at this document's warnings, not the next's.
  warningsOpen = false;
}

/**
 * Whether the writer has asked to see the warnings (#149).
 *
 * Closed until the status bar's badge is pressed. It outlives a redraw: a
 * compile answers after every pause in typing, and a list that shut itself then
 * could not be read while fixing what it says.
 */
let warningsOpen = false;

/** What was last drawn, so the badge can draw it again, opened or closed. */
let drawn: { into: HTMLElement; list: Shown[] } | null = null;

/** A compile that never answered, and how to word it. */
let failed: { into: HTMLElement; say: () => string } | null = null;

/** Say in the problems region that the compile request itself failed. */
export function drawFailure(into: HTMLElement, say: () => string, raw: string): void {
  clearWarningCount();
  failed = { into, say };
  into.textContent = say();
  into.title = raw; // the machine's own string, one hover away
}

/**
 * Word what is on screen again, after the interface language or the writer view
 * changed: the sentences were built when the compile answered (#189).
 */
export function rewordDiagnostics(writer: boolean): void {
  if (failed) failed.into.textContent = failed.say();
  else if (drawn) drawDiagnostics(drawn.into, drawn.list.map((s) => show(s.d, s.offset, writer)));
}

/** The badge was pressed: open the warnings, or put them away. */
export function toggleWarnings(): void {
  warningsOpen = !warningsOpen;
  if (drawn) drawDiagnostics(drawn.into, drawn.list);
}

/**
 * The status bar's count of warnings (`#diag-badge`), hidden at none.
 *
 * The key and its argument are recorded on the element so a change of interface
 * language rewrites it (`localise`).
 */
function drawBadge(count: number): void {
  const badge = document.getElementById("diag-badge");
  if (!badge) return;
  badge.hidden = count === 0;
  badge.setAttribute("aria-expanded", String(warningsOpen && count > 0));
  const key = count === 1 ? "warningOne" : "warningsCount";
  badge.setAttribute("data-i18n", key);
  badge.setAttribute("data-i18n-args", JSON.stringify([count]));
  badge.textContent = count === 1 ? t("warningOne") : tf("warningsCount", count);
}

/**
 * Take the badge down, for a compile that never answered: what it counted is no
 * longer a claim about anything.
 */
export function clearWarningCount(): void {
  drawn = null;
  failed = null;
  drawBadge(0);
}

/**
 * Draw the diagnostics into the problems region (`#diagnostics`), and mark
 * their lines.
 *
 * Errors are always listed. Warnings are counted on the status bar's badge and
 * listed only once it has been pressed (#149): a document with five of them
 * gave a fifth of a laptop window to the list on every compile.
 *
 * Each one is a row that names a line, so it should go there. The message shown
 * is the whole thing (`detail`), not the strip form (`said`) — the strip was
 * the bug, and a sentence that only survives two thirds is how #124 arrived.
 * The raw compiler string stays on `title`, for the bug report, never as the
 * message.
 *
 * The region is emptied here when there is nothing to show; its CSS hides an
 * empty region (`:empty`), so a cleared pane and a never-populated one are the
 * same thing and there is no separate "shown" flag to drift.
 */
export function drawDiagnostics(into: HTMLElement, list: Shown[]) {
  into.replaceChildren();
  // A failed request leaves its own string on the hover; it is not about this.
  into.removeAttribute("title");
  drawn = { into, list };
  failed = null;
  // Per diagnostic, not per set. Dismissal used to be one signature over the
  // whole list, so fixing an unrelated error changed the set and brought every
  // waved-away warning back with it — which is the same defect as the line
  // numbers, one level up: the dismissal was attached to something other than
  // the thing dismissed.
  //
  // An error is never suppressed whatever is in the set; see `canDismiss`.
  const shown = list.filter((s) => !(canDismiss(s) && dismissed.has(keyOf(s))));
  // The tints follow what is actually being said. A warning nobody is being
  // shown must not leave its line coloured, or the banner is quiet and the
  // document still looks wrong with no way to ask why.
  markLines(markedLines(shown));
  const warnings = shown.filter(canDismiss);
  drawBadge(warnings.length);
  const listed = warningsOpen ? shown : shown.filter((s) => !canDismiss(s));
  if (!listed.length) return;

  if (listed.some(canDismiss)) {
    const row = document.createElement("div");
    row.className = "problem problem-dismiss";
    const close = document.createElement("button");
    close.type = "button";
    close.className = "diag-dismiss";
    close.textContent = "×";
    // Named and translated like every other control (#178). A bare "×" would
    // announce itself as nothing; this says which of the two acts it is.
    close.setAttribute("aria-label", t("dismiss"));
    close.setAttribute("data-i18n-label", "dismiss");
    close.title = t("dismiss");
    close.addEventListener("click", () => {
      // Only what it is entitled to silence. With an error and a warning both
      // up, the × takes the warning and leaves the error standing, rather than
      // clearing the bar and hiding a document that does not compile.
      for (const s of warnings) dismissed.add(keyOf(s));
      // Nothing is left to be open: a new warning arrives as a count again.
      warningsOpen = false;
      drawDiagnostics(into, list);
    });
    row.append(close);
    into.append(row);
  }

  for (const s of listed) {
    const row = document.createElement("div");
    row.className = "problem";
    row.dataset.severity = s.d.severity;
    if (s.line == null) {
      const span = document.createElement("span");
      span.className = "diag";
      span.textContent = s.detail;
      if (s.d.raw && !s.plain) span.title = s.d.raw;
      row.append(span);
    } else {
      const button = document.createElement("button");
      button.type = "button";
      button.className = "diag diag-go";
      button.textContent = s.detail;
      if (s.plain) button.title = t("diagPlainGo");
      else if (s.d.raw) button.title = s.d.raw;
      const { line, column } = s;
      const file = s.d.file;
      button.addEventListener("click", () =>
        file ? goToPart(file, line, column) : goToLine(line, column),
      );
      row.append(button);
    }
    into.append(row);
  }
}
