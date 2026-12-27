// The heading levels the menus list (#42).
//
// The model has no ceiling: `#כותרת(רמה: 12)` parses, nests, numbers, folds and
// enters the table of contents. The menus listed nine, so a writer whose sefer
// really had twelve levels could not pick the twelfth in the paragraph-style
// box and the styles panel could not style it. The owner's ruling is that they
// list the levels the document actually uses — and that a document using nine
// or fewer looks exactly as it did.
//
// Held here:
//
//   1. the answer — nine for a document that stays within them, and the
//      document's own depth when it goes deeper;
//   2. the two surfaces that draw the list ask for it rather than counting off
//      a nine of their own, and the box is rebuilt when the depth changes;
//   3. a level deeper than nine has a name in both languages.

import { check, ok, notOk } from "./harness.mjs";
import { readFileSync } from "node:fs";
import path from "node:path";
import { dirOf } from "../tools/paths.mjs";
import { MAX_LEVEL } from "../.tmp-test/spans.mjs";
import { headingsNow, levelCount, levelsFor } from "../.tmp-test/headings.mjs";
import { levelName } from "../.tmp-test/ribbon.mjs";
import { setLang } from "../.tmp-test/i18n.mjs";
import { stubHeadings } from "./fakeheadings.mjs";

const src = (f) => readFileSync(path.join(dirOf(import.meta.url), "..", "src", f), "utf8");
const RIBBON = src("ribbon.ts");
const STYLES_PANEL = src("stylespanel.ts");
const CONTEXTBAR = src("contextbar.ts");

export async function run() {
  const stub = stubHeadings();
  try {
    // ------------------------------------------------------------ 1. the answer
    const shallow = "#כותרת1[א]\n#כותרת(רמה: 3)[ב]\n#כותרת(רמה: 9)[ג]\n";
    const deep = "#כותרת1[א]\n#כותרת(רמה: 12)[ב]\n";
    // Awaited, as the surfaces that press an action do: while the answer is out
    // the shelf answers conservatively, and nine is both the conservative
    // answer and the answer for a shallow document — so a test that only
    // settled would pass by accident on the shallow one. The second await is
    // the one whose answer is read: an answer landing redraws the other
    // surfaces (`onEditAnswer`), and their redraw asks again.
    const shallowRows = await headingsNow(shallow);
    const deepRows = await headingsNow(deep);

    check("a document within nine is still offered nine", levelCount(shallow, shallowRows), MAX_LEVEL);
    check("and its list is the nine it always was", levelsFor(shallow, shallowRows).length, MAX_LEVEL);
    check("a document using twelve is offered twelve", levelCount(deep, deepRows), 12);
    check("...and the list reaches the level it wrote", levelsFor(deep, deepRows).at(-1), 12);
    ok(
      "...counting from one with no holes",
      levelsFor(deep, deepRows).every((n, i) => n === i + 1),
    );
    // A document the engine has not answered for yet is nine, not zero: the
    // conservative answer must not narrow the menus while the ask is out.
    check("no answer yet is nine, not nothing", levelCount(shallow, []), MAX_LEVEL);

    // ---------------------------------------------------------- 2. the surfaces
    ok(
      "the paragraph-style box lists this document's levels",
      /for \(const i of heads\.levelsFor\(doc\)\)/.test(RIBBON),
    );
    notOk(
      "...rather than a nine of its own",
      /for \(let i = 1; i <= heads\.MAX_LEVEL; i\+\+\)/.test(RIBBON),
    );
    ok(
      "the styles panel's level chooser lists this document's levels",
      /heads\.levelsFor\(docTextNow\(\)\)\.map\(\(n\): \[string, string\]/.test(STYLES_PANEL),
    );
    ok(
      "...and a ramp written for one level is wide enough to hold a deeper one",
      /function rampFor\(key: string\)[\s\S]{0,200}Math\.max\(heads\.MAX_LEVEL, headingLevel\)/.test(
        STYLES_PANEL,
      ),
    );
    ok(
      "a scalar spread over the levels keeps its value as deep as the level written",
      /Array<string>\(Math\.max\(heads\.MAX_LEVEL, headingLevel\)\)\.fill\(now\)/.test(STYLES_PANEL),
    );
    ok(
      "the box is rebuilt when the document's depth changes, not only its styles",
      /heads\.levelCount\(doc\)/.test(CONTEXTBAR),
    );

    // ----------------------------------------------------------------- 3. names
    for (const lang of ["he", "en"]) {
      setLang(lang);
      const nine = levelName(9);
      ok(`level 9 has a name in ${lang}`, nine.length > 0 && !nine.includes("{0}"));
      check(`level 12 is the numbered form in ${lang}`, levelName(12), nine.replace(/9/, "12"));
      ok(`...and is not the bare key in ${lang}`, !levelName(12).startsWith("oneLevel"));
    }
    setLang("he");
  } finally {
    stub.restore();
    setLang("he");
  }
}
