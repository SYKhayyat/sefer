// A diagnostic's line, in the writer's own document.
//
// The engine reports a line in the body it was *sent*, and what it is sent is
// `customCommands + "\n\n" + document` — sometimes the *healed* copy of the
// document at that. Two arithmetic facts have to hold or every line number the
// status bar prints is a lie:
//
//   1. the preamble's line count is subtracted, and
//   2. healing does not move any line.
//
// The second one is a property of the engine's `brackets analyze` answer now
// (#444), so it is asserted where the engine can be asked: `test/rules/
// editrules.mjs`, `brackets · analyze · healing moves no line`, over the same
// corpus this file used to sweep.

import { check, ok, notOk, installChrome } from "./harness.mjs";
import { getLang, setLang } from "../.tmp-test/i18n.mjs";
import {
  onWordsAtLine,
  preambleLines,
  lineInDocument,
  show,
  shown,
  keyOf,
  oneLanguage,
  plainSaid,
  markedLines,
  shorten,
  MAX_MESSAGE_CHARS,
  drawDiagnostics,
  drawFailure,
  rewordDiagnostics,
  forgetDismissed,
  toggleWarnings,
  clearWarningCount,
} from "../.tmp-test/diagview.mjs";

const err = (over) => ({ severity: "error", message: "m", raw: "r", line: null, column: null, ...over });

export async function run() {
  // ---------------------------------------------------------- preamble offset

  check("no preamble is no offset", preambleLines(undefined), 0);
  check("an empty preamble is no offset", preambleLines("   \n  "), 0);
  // `pre + "\n\n" + body`: one line of preamble, then a blank line, so the
  // document's line 1 arrives as the engine's line 3.
  check("one line of preamble offsets by two", preambleLines("#let a = 1"), 2);
  check("three lines of preamble offset by four", preambleLines("a\nb\nc"), 4);

  check("an engine line becomes a document line", lineInDocument(3, 2), 1);
  check("and deeper down too", lineInDocument(27, 4), 23);
  check("with no preamble it is itself", lineInDocument(7, 0), 7);
  // A line inside the preamble is not a line in the document. Saying nothing
  // beats pointing at the writer's line 1.
  check("a line inside the preamble is withheld", lineInDocument(2, 2), null);
  check("no line stays no line", lineInDocument(null, 2), null);
  check("an absent line stays absent", lineInDocument(undefined, 0), null);

  // ---------------------------------------------------------- what is shown

  const located = show(err({ line: 9, column: 4, message: "משהו" }), 2);
  check("the line leads the sentence", located.said, "שורה 7:4 · משהו");
  check("and is the document's line", located.line, 7);

  const noColumn = show(err({ line: 3, column: null, message: "משהו" }), 0);
  check("no column, no colon", noColumn.said, "שורה 3 · משהו");

  const unlocated = show(err({ line: null, message: "משהו" }), 0);
  check("no line, no prefix", unlocated.said, "משהו");
  check("and no line to go to", unlocated.line, null);

  // The prefix is interface text, so an English window must not say `שורה`.
  {
    const was = getLang();
    setLang("en");
    check("the line prefix follows the interface language", show(err({ line: 7, column: 4, message: "m" }), 0).said, "line 7:4 · m");
    setLang(was);
  }

  // A line that resolves into the preamble is not shown as a location either.
  const inPreamble = show(err({ line: 1, column: 2, message: "משהו" }), 4);
  check("a preamble line is not offered as a place", inPreamble.said, "משהו");

  // ---------------------------------------------------------- dismissal

  // A dismissed warning stays dismissed when typing above it moves its line.
  check(
    "the dismissal key does not carry the line",
    keyOf(show(err({ line: 3, column: 1, message: "w" }), 0)),
    keyOf(show(err({ line: 9, column: 4, message: "w" }), 0)),
  );

  // ---------------------------------------------------------- the writer view

  {
    const was = getLang();
    check("the Hebrew half", oneLanguage("שלום · hello", "he"), "שלום");
    check("the English half", oneLanguage("שלום · hello", "en"), "hello");
    check("the wide separator wins", oneLanguage("א · ב  ·  a · b", "en"), "a · b");

    const stray = err({
      line: 3,
      column: 5,
      raw: "the character `#` is not valid in code",
      message: "יש בעיה ליד סימן # · Something's off near a #",
    });
    for (const lang of ["he", "en"]) {
      setLang(lang);
      const s = show(stray, 0, true);
      notOk(`no markup in the writer view (${lang})`, /[#\[\]]/.test(s.detail), s.detail);
      notOk(`one language (${lang})`, s.detail.includes(" · "), s.detail);
      notOk(`no line number (${lang})`, /[0-9]/.test(s.detail), s.detail);
      onWordsAtLine((line) => (line === 3 ? "  one two three four five six seven  " : ""));
      ok(`it says where, in words (${lang})`, show(stray, 0, true).detail.includes("one two three four five six…"), show(stray, 0, true).detail);
      onWordsAtLine(() => "");
    }
    setLang("en");
    ok(
      "an unknown command is named without its #",
      plainSaid(err({ raw: "unknown variable: foo", did_you_mean: "#for" })).includes("did you mean for?"),
    );
    check(
      "our own panic keeps its sentence",
      plainSaid(err({ raw: "panicked with: שגיאה · expected nothing", message: "שגיאה · expected nothing" })),
      "expected nothing",
    );
    check("the full view is unchanged", show(stray, 0).detail, `line 3:5 · ${stray.message}`);
    setLang(was);
  }

  // ---------------------------------------------------------- marks

  const list = shown(
    [
      err({ line: 5, column: 1 }),
      err({ line: 5, column: 9 }),
      err({ line: 2, column: 1 }),
      err({ line: null }),
      { severity: "warning", message: "w", line: 8, column: 1 },
    ],
    0,
  );
  // Two diagnostics on one line is one mark: two underlines reads as two
  // mistakes.
  check("lines are deduplicated and sorted", markedLines(list), [2, 5]);
  notOk("a warning does not mark a line as an error", markedLines(list).includes(8));

  // ------------------------------------------------- what is shown in full (#124)

  // The strip form is capped; the full form is what the writer reads to fix the
  // document, and it was the cap — 1,215px of message in a 957px strip — that
  // made a compile error unreadable at the moment it mattered.
  const longMessage = `יש שגיאה ארוכה מאוד: ${"פירוט ".repeat(80).trim()}`;
  const full = show(err({ line: 12, column: 3, message: longMessage, raw: "raw" }), 0);
  ok("the strip form is still capped", full.said.length <= MAX_MESSAGE_CHARS + 12, `${full.said.length} chars`);
  ok("…and marked as cut", full.said.endsWith("…"));
  check("the full form is not capped", full.detail.length, "שורה 12:3 · ".length + longMessage.length);
  notOk("…and has nothing to cut", full.detail.endsWith("…"));
  ok("…it is the whole message", full.detail.endsWith(longMessage));
  // One line, because a compiler wraps its own messages at eighty columns and
  // those newlines are not the writer's.
  check("the full form is one line", show(err({ line: 2, message: "a\n  b" }), 0).detail, "שורה 2 · a b");
  // A diagnostic with no line gets no location, in either form.
  check("no location, no prefix, in full either", show(err({ line: null, message: "משהו" }), 0).detail, "משהו");

  // ---------------------------------------------------------- shortening

  check("a short message is untouched", shorten("boom"), "boom");
  check("whitespace is flattened", shorten("a\n  b"), "a b");
  const long = shorten("z".repeat(500));
  check("a long one is capped", long.length, MAX_MESSAGE_CHARS);
  ok("and the truncation is visible", long.endsWith("…"));

  // ------------------------------------------- warnings wait behind a badge (#149)

  {
    const node = () => ({
      children: [],
      dataset: {},
      attrs: {},
      listeners: {},
      hidden: false,
      textContent: "",
      className: "",
      title: "",
      setAttribute(k, v) { this.attrs[k] = String(v); },
      removeAttribute(k) { delete this.attrs[k]; if (k === "title") this.title = ""; },
      addEventListener(type, fn) { (this.listeners[type] ??= []).push(fn); },
      append(...c) { this.children.push(...c); },
      replaceChildren(...c) { this.children = c; },
      click() { for (const fn of this.listeners.click ?? []) fn({ target: this }); },
    });
    const badge = node();
    const chrome = installChrome({
      document: { createElement: node, getElementById: (id) => (id === "diag-badge" ? badge : null) },
    });
    try {
      forgetDismissed();
      const box = node();
      const rows = () => box.children.map((r) => r.dataset.severity).filter(Boolean);
      const warn = (message) => ({ severity: "warning", message, raw: "r", line: null, column: null });

      drawDiagnostics(box, shown([warn("one"), warn("two")], 0));
      check("warnings are not listed until asked for", box.children.length, 0);
      check("…they are counted", [badge.hidden, badge.attrs["data-i18n"], badge.attrs["data-i18n-args"]], [false, "warningsCount", "[2]"]);
      check("…and the badge says it is closed", badge.attrs["aria-expanded"], "false");

      toggleWarnings();
      check("pressing the badge lists them", rows(), ["warning", "warning"]);
      check("…and the badge says it is open", badge.attrs["aria-expanded"], "true");

      drawDiagnostics(box, shown([warn("one")], 0));
      check("the next compile leaves the list open", rows(), ["warning"]);
      check("one warning is counted as one", badge.attrs["data-i18n"], "warningOne");

      toggleWarnings();
      check("pressing again puts them away", box.children.length, 0);

      drawDiagnostics(box, shown([err({ message: "broken" })], 0));
      check("an error is listed without a press", rows(), ["error"]);
      check("…and is not counted as a warning", badge.hidden, true);

      toggleWarnings();
      drawDiagnostics(box, shown([warn("three")], 0));
      box.children[0].children[0].click(); // the dismiss button
      check("dismissing empties the list", box.children.length, 0);
      check("…and takes the badge down", badge.hidden, true);
      drawDiagnostics(box, shown([warn("four")], 0));
      check("a new warning arrives as a count, not a list", [box.children.length, badge.hidden], [0, false]);

      clearWarningCount();
      check("a compile that never answered has no count", badge.hidden, true);

      // What is on screen is worded again for a new language or view (#189).
      const lang = getLang();
      try {
        const broken = err({ line: 9, column: 4, message: "שבור · broken", raw: "unclosed string" });
        const said = () => box.children[0].children[0].textContent;
        setLang("he");
        drawDiagnostics(box, shown([broken], 2));
        const before = said();
        setLang("en");
        rewordDiagnostics(false);
        check("a language switch rewords the list", said(), show(broken, 2).detail);
        ok("…which is not what it said before", said() !== before);
        rewordDiagnostics(true);
        check("the writer view rewords it too", said(), show(broken, 2, true).detail);
        rewordDiagnostics(false);
        check("…and back, on the same line", said(), show(broken, 2).detail);

        drawFailure(box, () => (getLang() === "he" ? "נכשל" : "failed"), "raw");
        setLang("he");
        rewordDiagnostics(false);
        check("a failed request is reworded too", box.textContent, "נכשל");
      } finally {
        setLang(lang);
      }
    } finally {
      forgetDismissed();
      chrome.restore();
    }
  }

  // ---------------------------------------------------------- healing keeps lines
  //
  // The whole location feature rides on this. `runCompile` sends the *healed* copy
  // to the engine, so if healing moved any line the engine's line numbers would be
  // about text the writer never typed. Asserted in `test/rules/editrules.mjs`
  // (`brackets · analyze · healing moves no line`), where the answer is the
  // engine's.
}
