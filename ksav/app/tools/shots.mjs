// Screenshots of the main screens, on one page a person can look through in a
// minute (#154). The `screenshots` job of `deploy.yml` runs this on the built
// site and uploads the folder; nothing waits for it.
//
// Usage:  node tools/shots.mjs [out-dir]
//
// It needs the built browser bundle (the one with the engine inside) and a
// Chromium. It asserts nothing about pixels. It does exit 1 when a screen could
// not be reached, after taking all the others, so that a missing picture is not
// mistaken for a complete set.

import { mkdirSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const VIEWPORT = { width: 1366, height: 768 };
const LANGS = [
  { code: "en", name: "English" },
  { code: "he", name: "Hebrew" },
];

const leaf = (id, mode, link = { leader: null, mode: "unlinked" }) => ({
  kind: "leaf",
  id,
  view: { scope: { part: "body" }, mode },
  link,
  scrollTop: 0,
});

/** The body beside its typeset pages. */
const PREVIEW_PANES = {
  kind: "split",
  id: "s1",
  dir: "row",
  frac: 0.5,
  a: leaf("p1", "writer"),
  b: leaf("p2", "preview", { leader: "p1", mode: "scroll" }),
};

const NOTES_DOC = {
  en: `#h1[A chapter with notes]

A paragraph with a note #fnote[The first note, with #bold[bold] words in it.] and more words #fnote[The second note, #italic[in italics].] before the end.

Another paragraph #fnote[A third note.] to finish.
`,
  he: `#כותרת1[פרק עם הערות]

פסקה עם הערה #הערה[ההערה הראשונה, ובה #הדגשה[מילים מודגשות].] ועוד מילים #הערה[ההערה השנייה, #נטוי[בכתב נטוי].] לפני הסוף.

פסקה נוספת #הערה[הערה שלישית.] לסיום.
`,
};

/** Forty sections, each with a footnote: several pages of everything. */
export function longDoc(lang) {
  const section = (n) =>
    lang === "en"
      ? `#h2[Section ${n}]\n\n${"The quick brown fox jumps over the lazy dog, and the sentence carries on. ".repeat(6)}#fnote[A note on section ${n}.]\n`
      : `#כותרת2[סעיף ${n}]\n\n${"זהו משפט ארוך שנכתב כדי למלא את השורה, והוא ממשיך עוד קצת הלאה. ".repeat(6)}#הערה[הערה על סעיף ${n}.]\n`;
  return Array.from({ length: 40 }, (_, i) => section(i + 1)).join("\n");
}

const escapeHtml = (s) =>
  String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);

/** The page that shows every picture: one section per language, then what is missing. */
export function contactSheet(shots, failures) {
  const sections = LANGS.map(({ code, name }) => {
    const figures = shots
      .filter((s) => s.lang === code)
      .map(
        (s) =>
          `<figure><figcaption>${escapeHtml(s.title)}</figcaption>` +
          `<a href="${escapeHtml(s.file)}"><img loading="lazy" src="${escapeHtml(s.file)}" alt="${escapeHtml(s.title)}"></a></figure>`,
      )
      .join("\n");
    return `<h2>${name}</h2>\n${figures}`;
  }).join("\n");
  const missing = failures.length
    ? `<h2>Not captured</h2>\n<ul>${failures.map((f) => `<li>${escapeHtml(f)}</li>`).join("")}</ul>\n`
    : "";
  return `<!doctype html>
<meta charset="utf-8">
<title>Ksav screens</title>
<style>
body { font: 16px system-ui, sans-serif; margin: 2rem; }
figure { margin: 0 0 2rem; }
figcaption { margin-bottom: .5rem; font-weight: 600; }
img { max-width: 100%; border: 1px solid #888; }
</style>
<h1>Ksav screens</h1>
${missing}${sections}
`;
}

/** Put `text` in the editor `selector` finds, with the caret at `caret` (0 to 1) of it. */
async function write(page, selector, text, caret = 0) {
  await page.evaluate(
    ({ selector, text, caret }) => {
      const view = document.querySelector(selector).cmView.rootView.view;
      view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: text } });
      view.focus();
      view.dispatch({ selection: { anchor: Math.floor(view.state.doc.length * caret) }, scrollIntoView: true });
    },
    { selector, text, caret },
  );
  // A compile, and the note boxes that are drawn from its answer.
  await page.waitForTimeout(4000);
}

async function main(out) {
  // Imported here so that a test can read the functions above without the
  // browser harness.
  const { openApp } = await import("../test/pageserve.mjs");
  mkdirSync(out, { recursive: true });
  const shots = [];
  const failures = [];

  for (const { code } of LANGS) {
    /** One screen: get there, then take it. A screen that fails does not stop the rest. */
    const shot = async (page, slug, title, reach = async () => {}) => {
      const file = `${code}-${slug}.png`;
      try {
        await reach();
        await page.waitForTimeout(400);
        await page.screenshot({ path: join(out, file) });
        shots.push({ lang: code, file, title });
        console.log(`wrote ${file}`);
      } catch (e) {
        failures.push(`${file}: ${String(e.message).split("\n")[0]}`);
      }
    };

    /** A fresh window in this language, for one group of screens. */
    const session = async (what, options, body) => {
      let app;
      try {
        app = await openApp({ wait: 4000, engine: true, settings: { lang: code }, ...options });
        if (app.skip) throw new Error(app.skip);
        app.page.setDefaultTimeout(15_000);
        await app.page.setViewportSize(VIEWPORT);
        const shown = await app.page.evaluate(() => document.documentElement.lang);
        if (shown !== code) failures.push(`${code} ${what}: the interface came up in "${shown}"`);
        await body(app.page);
      } catch (e) {
        failures.push(`${code} ${what}: ${String(e.message).split("\n")[0]}`);
      } finally {
        await app?.close?.();
      }
    };

    await session("writer view", { writerView: true }, async (page) => {
      await shot(page, "writer", "Writer view");
      await shot(page, "notes", "Notes", async () => {
        await write(page, ".cm-content", NOTES_DOC[code]);
        await page.waitForFunction(() => document.querySelectorAll("[data-pane]").length > 1);
      });
    });

    await session("long document", { writerView: true }, async (page) => {
      await shot(page, "long", "Long document, middle", () => write(page, ".cm-content", longDoc(code), 0.5));
    });

    await session("preview", { writerView: true, panes: PREVIEW_PANES }, async (page) => {
      const editor = '[data-pane="p1"] .cm-content';
      const pages = () => page.waitForSelector('[data-pane="p2"] .page', { timeout: 60_000 });
      await shot(page, "preview", "Preview", async () => {
        await write(page, editor, NOTES_DOC[code]);
        await pages();
      });
      await shot(page, "preview-long", "Preview of a long document", async () => {
        await write(page, editor, longDoc(code));
        await pages();
      });
    });

    await session("ribbon and menus", {}, async (page) => {
      const tabs = await page.$$eval(".ribbon-tabs .ribbon-tab", (all) =>
        all.filter((t) => !t.hidden).map((t) => ({ id: t.getAttribute("data-tab"), label: t.textContent.trim() })),
      );
      if (!tabs.length) failures.push(`${code} ribbon: no tabs`);
      for (const { id, label } of tabs) {
        await shot(page, `tab-${id}`, `Ribbon tab: ${label}`, () => page.click(`.ribbon-tab[data-tab="${id}"]`));
      }

      const menus = await page.$$eval("#shell-menubar > .menu", (all) =>
        all.map((m) => ({ id: m.getAttribute("data-menu"), label: m.querySelector(".menu-btn").textContent.trim() })),
      );
      if (!menus.length) failures.push(`${code} menus: none found`);
      for (const { id, label } of menus) {
        await shot(page, `menu-${id}`, `Menu: ${label}`, async () => {
          const bar = page.locator("#shell-menubar");
          if ((await bar.getAttribute("data-folded")) !== "open") await page.click(".shell-menu-btn");
          await page.click(`#shell-menubar > .menu[data-menu="${id}"] > .menu-btn`);
          await page.waitForSelector(`#shell-menubar > .menu[data-menu="${id}"] > .menu-list.open`);
        });
        await page.keyboard.press("Escape");
      }

      await shot(page, "file", "The File page", async () => {
        // The menu bar stays open after its last menu and lies over the File button.
        if ((await page.locator("#shell-menubar").getAttribute("data-folded")) === "open") {
          await page.click(".shell-menu-btn");
        }
        await page.click(".ribbon-file");
        await page.waitForSelector("#backstage");
      });
    });
  }

  writeFileSync(join(out, "index.html"), contactSheet(shots, failures));
  console.log(`${shots.length} screenshots in ${out}`);
  for (const f of failures) console.error(`not captured: ${f}`);
  if (failures.length || !shots.length) process.exitCode = 1;
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  await main(resolve(process.argv[2] ?? join(tmpdir(), "ksav-shots")));
}
