// The writing view shows no markup, and an edit beside what it hides does not
// corrupt it. Real keys in the built app.
//
//   node test/rules/markupwriter.mjs

import { openApp } from "../pageserve.mjs";
import { fileMenu, openWindow } from "./window.mjs";

const PICK_FILE = () => {
  window.showOpenFilePicker = async () => [
    {
      kind: "file",
      get name() {
        return window.__pick.name;
      },
      getFile: async () => new File([new Uint8Array(window.__pick.bytes)], window.__pick.name),
      queryPermission: async () => "granted",
      requestPermission: async () => "granted",
      isSameEntry: async (o) => o?.name === window.__pick.name,
    },
  ];
};

const DOC = `#set text(
  size: 12pt,
)
#headings_config(numbering: "1.1")

== Sub heading

some *bold* and _slanted_ words

- first item

+ numbered item

/ term: meaning

$ sum x $

\`\`\`js
let a = 1;
\`\`\`

see @fig <here> a~b

#box[boxed words] and#v(1em) done

#link("https://example.com")[a link]

#table(columns: 2, [*cell*], [#v(1em) two])
`;

let failed = 0;
const check = (id, ok, detail = "") => {
  if (!ok) failed++;
  console.log(`  ${ok ? "✓" : "✗"} markupwriter · ${id}${ok || !detail ? "" : `  — ${detail}`}`);
};

const app = await openApp({ wait: 1500 });
if (app.skip) {
  console.log(`SKIPPED markupwriter: ${app.skip}`);
  process.exit(1);
}
const { page, errors, close } = await openWindow(app, { init: [PICK_FILE] });
try {
  await page.evaluate((text) => {
    window.__pick = { name: "markup.ksav", bytes: [...new TextEncoder().encode(text)] };
  }, DOC);
  await fileMenu(page, "open");
  await page.waitForFunction(
    () => document.querySelector("[data-pane] .cm-content")?.cmView?.rootView?.view.state.doc.toString().includes("Sub heading"),
    null,
    { timeout: 20_000 },
  );
  await page.waitForTimeout(800);

  const source = () => page.evaluate(() => document.querySelector("[data-pane] .cm-content").cmView.rootView.view.state.doc.toString());
  const shown = () => page.evaluate(() => document.querySelector("[data-pane] .cm-content").innerText);
  /** The caret at `offset` from the first `needle`, then real keys. */
  const at = async (needle, offset = 0) => {
    await page.evaluate(
      ([needle, offset]) => {
        const v = document.querySelector("[data-pane] .cm-content").cmView.rootView.view;
        v.focus();
        v.dispatch({ selection: { anchor: v.state.doc.toString().indexOf(needle) + offset }, scrollIntoView: true });
      },
      [needle, offset],
    );
    await page.waitForTimeout(150);
  };
  const press = async (key) => {
    await page.keyboard.press(key);
    await page.waitForTimeout(250);
  };

  const text = await shown();
  const leaked = text.replace(/^let a.*$/gmu, "").match(/[#*_$@<>~`=[\]{}]|^[-+/] |\b(set|size|columns|headings_config|box|sum)\b/gmu);
  check("no source on screen", !leaked, `${JSON.stringify(leaked)} in ${JSON.stringify(text)}`);

  await at("Sub heading");
  await page.keyboard.type("x");
  await page.waitForTimeout(250);
  check("typing at a heading's start stays in the heading", (await source()).includes("== xSub heading"));
  await press("Backspace");
  await press("Backspace");
  check("Backspace at a heading's start takes the mark off", /\nSub heading\n/u.test(await source()), await source());

  await at("*bold*", 5);
  await page.keyboard.type("er");
  await page.waitForTimeout(250);
  check("typing at the end of bold stays bold", (await source()).includes("*bolder*"), await source());

  await at("some *", 4);
  await press("Delete");
  check("a word run into bold keeps it bold", (await source()).includes("some#הדגשה[bolder]"), await source());

  await at("\n)\n", 2);
  await page.keyboard.type("q");
  await page.waitForTimeout(250);
  check("typing after a code chip does not join the code", (await source()).includes(")\nq"), await source());

  await at("boxed words");
  await press("Backspace");
  check("Backspace takes an unknown wrapper off its words", (await source()).includes("\nboxed words and"), await source());

  await at("#v(1em) done", 7);
  await press("Backspace");
  check("Backspace removes a chip whole", (await source()).includes("and done"), await source());

  await at("@fig", 4);
  await page.keyboard.type("s");
  await page.waitForTimeout(250);
  check("letters after a reference do not change its name", (await source()).includes("@fig/**/s"), await source());

  await at("let a", 5);
  await page.keyboard.type("*");
  await page.waitForTimeout(250);
  check("typing in a fence is not escaped", (await source()).includes("let a* = 1;"), await source());

  const after = (await shown()).replace(/^let a.*$/gmu, "");
  check("still no source after the edits", !/[#$@<>`=[\]{}]|הדגשה/u.test(after), JSON.stringify(after));
  check("no page errors", !errors.length, errors.join("; "));
} finally {
  await close();
  await app.close();
}
process.exit(failed ? 1 : 0);
