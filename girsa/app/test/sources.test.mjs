// Guards over the source itself, for the two mistakes that were spread across it.
//
// These are not unit tests and they are the only kind of test that could have
// caught either finding. Both were *a string in the wrong place*, repeated: the
// sibling's name misspelled in six sites, and a raw caught error interpolated
// into user-facing text in thirteen. A test of any one module passes while the
// other twelve sites are still wrong, which is precisely how they survived.
//
// So these read the files. A fourteenth site cannot appear without this going red.

import { check, ok } from "./harness.mjs";
import { readdir, readFile } from "node:fs/promises";
import path from "node:path";
import { dirOf } from "../tools/paths.mjs";

const HERE = dirOf(import.meta.url);
const SRC = path.resolve(HERE, "..", "src");

/** kaf-samekh-bet: a transliteration of the Latin "Ksav", and not a word. */
const MISSPELLING = "כסב";

/**
 * A raw caught error assigned straight into something the reader reads.
 *
 * `String(e)` is fine as an argument to `trouble()` or `raw()`. It is not fine as
 * a `textContent`, nor as a hole in a Hebrew sentence.
 *
 * The right-hand side is matched loosely on purpose: the site that was on the
 * toolbar of the first screen was a ternary, not a bare assignment, and a pattern
 * tight enough to look precise would have walked straight past it.
 */
const RAW_INTO_UI = [
  /\.(?:textContent|innerText)\s*=[^;]*String\(\s*e\w*\s*\)/,
  /\.(?:textContent|innerText)\s*=[^;]*\$\{[^}]*\bwhy\s*\}/,
];

/** A comment is not something a reader sees; these files discuss the bug. */
function isComment(line) {
  const s = line.trim();
  return s.startsWith("//") || s.startsWith("*") || s.startsWith("/*");
}

async function sources() {
  const names = (await readdir(SRC)).filter((f) => f.endsWith(".ts"));
  const out = [];
  for (const f of names) out.push([f, await readFile(path.join(SRC, f), "utf8")]);
  return out;
}

export async function run() {
  const files = await sources();
  check("there is source to check", files.length > 10, true);

  // ------------------------------------------------------- the sibling's name
  const misspelled = [];
  for (const [f, body] of files) {
    body.split("\n").forEach((line, i) => {
      if (!isComment(line) && line.includes(MISSPELLING)) misspelled.push(`${f}:${i + 1}`);
    });
  }
  check("nowhere in src spells the sibling כסב", misspelled, []);

  // ------------------------------------------ the caller's own fire-and-forget
  //
  // The seam in `controls.ts` catches a handler's **return value**; it cannot
  // see a handler that starts its own async work and returns `void`. The
  // `void (async () => …)()` spelling dropped that rejection a level above the
  // seam — reported in nobody's face, and untouchable by anything the seam
  // does. `controls::tap` is the floor beneath it, and this is the guard that
  // keeps the spelling from coming back: a fire-and-forget is
  // `tap((async () => …)())`, never `void (async …)`. A twenty-second site
  // cannot appear without this going red.
  const dropped = [];
  for (const [f, body] of files) {
    body.split("\n").forEach((line, i) => {
      if (isComment(line)) return;
      if (/\bvoid\s*\(\s*async\b/.test(line)) dropped.push(`${f}:${i + 1}`);
    });
  }
  check("no fire-and-forget drops a rejection above the seam", dropped, []);

  // ------------------------------------ a handler handed straight to a listener
  //
  // `addEventListener` does not read a handler's return value, so a handler
  // that is `async` and is passed straight to it has its rejection dropped at
  // the listener — an unhandled rejection, in nobody's face, and untouchable
  // by anything the seam does, because the handler never went through the
  // seam. The fix is the same shape as `tap`: the handler becomes
  // `() => { tap((async () => …)()); }`, so the rejection reaches
  // `window.reportError` like every other. A thirteenth site cannot appear
  // without this going red.
  const listenerDrops = [];
  for (const [f, body] of files) {
    body.split("\n").forEach((line, i) => {
      if (isComment(line)) return;
      if (/addEventListener\(\s*[^,]*,\s*async\b/.test(line)) {
        listenerDrops.push(`${f}:${i + 1}`);
      }
    });
  }
  check("no async handler is handed straight to a listener", listenerDrops, []);

  // -------------------------------------------------- raw errors in the UI
  const leaks = [];
  for (const [f, body] of files) {
    if (f === "trouble.ts") continue; // the one module allowed to hold the raw string
    body.split("\n").forEach((line, i) => {
      if (RAW_INTO_UI.some((re) => re.test(line))) leaks.push(`${f}:${i + 1}`);
    });
  }
  check("no raw caught error is assigned into user-facing text", leaks, []);

  // ---------------------------------------------- and no refusal from the wire
  //
  // The same defect from the other side. `RAW_INTO_UI` above catches a caught
  // *exception* going on the screen unread; this catches a `trouble` **field**,
  // which is the same sentence arriving by the front door.
  //
  // It found three, all of them years old. `main.ts` put `state.trouble` at the
  // top of the window — four lines of Latin file paths across a right-to-left
  // Hebrew window, with `../../corpus.` reversed into `.corpus./../..` by the
  // bidi algorithm, which is finding 19. `scanview.ts` printed `ShelfError`'s
  // English under a scanned page, and `laneview.ts` printed a download's IO
  // error where the progress line goes. Nobody would have filed the second and
  // third; they are the first one on a smaller surface.
  //
  // It found a fourth on the toast, which is why the pattern is not only about
  // `textContent`: `clipboard::put` codes all three of its failures and
  // `main.ts` handed the coded string straight to `announce`, so a reader whose
  // clipboard was busy got `no-clipboard: Empty clipboard error, code =
  // OSError(1418): Thread does not have a clipboard open.` — the exact sentence
  // quoted at the top of `trouble.ts` as the reason that module exists.
  //
  // The rule is not *never touch `.trouble`* — it is that what reaches a reader
  // goes through `trouble.ts`, which is where a name becomes a sentence and the
  // developer's string becomes a hover.
  const SHOWN = [
    /\.(?:textContent|innerText)\s*=[^;]*\.trouble\b/,
    /\bannounce\(\s*[\w.]*\.trouble\b/,
    /\.say\(\s*[\w.]*\.trouble\b/,
  ];
  const printed = [];
  for (const [f, body] of files) {
    if (f === "trouble.ts" || f === "api.ts") continue;
    body.split("\n").forEach((line, i) => {
      if (isComment(line)) return;
      if (SHOWN.some((re) => re.test(line))) printed.push(`${f}:${i + 1}`);
    });
  }
  check("no refusal from the wire is printed without being read", printed, []);

  // ------------------------------------------------------ every control has a name
  //
  // An accessibility snapshot listed 29 controls and **neither text field was among
  // them** — not the search box, which is the one control the whole application is
  // about. A placeholder is not a name.
  //
  // `controls.ts` cannot make an unnamed control, because the name is a required
  // argument. This is the other half: a control built by hand, bypassing it, is a
  // failure here rather than an accessibility finding a year later.
  const bare = [];
  for (const [f, body] of files) {
    if (f === "controls.ts") continue; // where they are made, with a name
    body.split("\n").forEach((line, i) => {
      if (isComment(line)) return;
      if (/createElement\(\s*["'](?:input|textarea|select)["']\s*\)/.test(line)) {
        bare.push(`${f}:${i + 1}`);
      }
    });
  }
  check("no text field, textarea or select is built without a name", bare, []);

  // A `<button>` carries its own name in its text, so it is allowed — except when
  // its face is a glyph, which is not a name. `controls::glyph` is for those.
  const glyphs = [];
  for (const [f, body] of files) {
    if (f === "controls.ts") continue;
    body.split("\n").forEach((line, i) => {
      if (isComment(line)) return;
      // Only a *button*: a `…` in a paragraph is a spinner, and a spinner is not a
      // control anybody has to be able to name and press.
      if (
        /\.textContent\s*=\s*["'](?:×|−|\+|⚙|»|«)["']/.test(line) &&
        !/createElement\(\s*["']p["']\s*\)/.test(line)
      ) {
        glyphs.push(`${f}:${i + 1}`);
      }
    });
  }
  check("no glyph is used as a button's name", glyphs, []);

  // ------------------------------------------------ one place decides what a sefer is called
  //
  // > *"hebrew and english ui. all seforim names in hebrew ui should be heb all
  // > in english ui should be english."*
  //
  // There was nothing to switch, because fifteen places each reached for
  // `he_title` themselves. `names.ts` is the funnel now — `sefer()` and
  // `alsoCalled()` — and this is what keeps a sixteenth from appearing. `api.ts`
  // is exempt: it declares the shape of what Rust sends, and declaring a field is
  // not choosing between two of them.
  const reaching = [];
  for (const [f, body] of files) {
    if (f === "names.ts" || f === "api.ts") continue;
    body.split("\n").forEach((line, i) => {
      if (isComment(line)) return;
      const NAMED = new RegExp("(he_title|en_title)");
      if (NAMED.test(line)) reaching.push(`${f}:${i + 1}`);
    });
  }
  check("no module outside names.ts picks a sefer's language for itself", reaching, []);

  // One `button`, not four. There were four — `main.ts`, `scanview.ts`,
  // `linksview.ts` and `writing.ts` — which is the "two readers of one value" shape
  // this project bans, applied to the thing every screen is made of.
  const makers = files.filter(
    ([f, b]) => f !== "controls.ts" && /(?:^|\n)\s*(?:private )?(?:function )?button\(label:/.test(b),
  );
  check("there is one `button` helper", makers.map(([f]) => f), []);

  // ------------------------------------------- and the modules are used, not copied
  //
  // A constant nothing imports is not a single source of truth, it is a
  // fourteenth string.
  const importsNames = files.filter(([f, b]) => f !== "names.ts" && /from "\.\/names(\.ts)?"/.test(b));
  check("`names.ts` has readers", importsNames.length > 0, true);
  const importsTrouble = files.filter(([f, b]) => f !== "trouble.ts" && /from "\.\/trouble(\.ts)?"/.test(b));
  check("`trouble.ts` has readers", importsTrouble.length > 0, true);
  const importsPresence = files.filter(([f, b]) => f !== "presence.ts" && /from "\.\/presence(\.ts)?"/.test(b));
  check("`presence.ts` has readers", importsPresence.length > 0, true);

  // ------------------------------- a panel whose subject a reader cannot guess
  //
  // Asked what he could see in the chain panel and in the links panel, the
  // reader answered both times: *"All of it — I don't know what I'm looking
  // at."* Later, plainer: *"idk what links is."*
  //
  // Neither panel was missing an explanation. `say.ts` carries `chainForwardWhy`,
  // `chainBackWhy`, `chainForksWhy`, `linksShowWork` — four good sentences,
  // every one of them written to answer this — and all four are on `title`,
  // which is to say on a tooltip a reader has to already suspect is worth
  // hovering for. An explanation nobody can find is not an explanation.
  //
  // These two and not every panel: the bookcase and the search box announce
  // their own subject by being a bookcase and a search box. What earns a
  // sentence is a panel whose **subject** is not obvious from looking at it,
  // and the two the reader named are exactly those.
  const ABSTRACT = ["chainview.ts", "linksview.ts"];
  const unexplained = files
    .filter(([f]) => ABSTRACT.includes(f))
    .filter(([, b]) => !/\babout\(say\(/.test(b))
    .map(([f]) => f);
  check("a panel a reader cannot name says what it is for, on the screen", unexplained, []);
  // …and it is the shared control, so the sentence is styled and placed once.
  const owner = files.find(([f]) => f === "controls.ts");
  check(
    "`about()` is in controls.ts with the rest of the furniture",
    !!owner && /export function about\(/.test(owner[1]),
    true,
  );

  // ------------------------------------- the picker's landing is not thrown away
  //
  // `Picker.openTab` hands the chosen row's destination — `tab`, `here` or
  // `newTab` — to its caller as a second argument, and the window's open-a-sefer
  // door wrapped that in a one-argument function. So its ⊞ button and Ctrl+Enter
  // silently opened a tab of their own instead of landing beside the reading.
  const main = files.find(([f]) => f === "main.ts")?.[1] ?? "";
  check(
    "the open-a-sefer door hands the picker a landing that is not dropped",
    main.includes("picker.openTab((slug, where) => void openSeferAt(slug, where));"),
    true,
  );
  check(
    "and does not wrap the picker in a one-argument opener",
    /picker\.openTab\(openTab\)/u.test(main),
    false,
  );

  // --------------------------- a hit opened beside lands in the pane it opened
  //
  // Ctrl+Enter on a result opens it into the tab the reader is in and should
  // land the *new* pane on the hit. It scrolled `beside` — the pane it was split
  // from, which holds a different sefer — so the jump found no such segment and
  // the new pane opened wherever it was last left.
  check(
    "a result opened here lands in the pane it opened, not the one it was split from",
    /const landed: PaneId\[\] = \[\];\s*await openBeside\(beside, \[slug\], \(pane\) => landed\.push\(pane\)\);/.test(
      main,
    ),
    true,
  );
  check(
    "and does not scroll the pane it was split from to the hit",
    /views\.get\(beside\)\?\.goTo\(\{ kind: "at", ids: \[id\] \}/u.test(main),
    false,
  );

  // ------------------------------------------- a scan pane takes the focus too
  //
  // `views` holds reading panes and `scans` holds photographed ones. Moving the
  // focus walked `views` only, so a focus ring never followed the reader into a
  // scan, nor left it when they clicked away.
  const focused = main.slice(
    main.indexOf("async function whenFocused("),
    main.indexOf("function redrawTabs(", main.indexOf("async function whenFocused(")),
  );
  ok("the window's focus function is where this guard looks", focused.length > 0);
  ok(
    "a scan pane is told when the focus moves, as a reading pane is",
    /for \(const \[id, scan\] of scans\) scan\.setFocused\(id === pane\);/.test(focused),
  );

  // ------------------------------- Enter on a button in the fix box is its own
  //
  // The correction box listens for Enter on the whole box, and its existing
  // corrections carry a `revert` button inside that box. Tab to revert and
  // press Enter saved the correction instead of reverting it, because the box
  // intercepted the key before the focused button could answer it.
  const fix = files.find(([f]) => f === "fix.ts")?.[1] ?? "";
  ok("the fix box is where this guard looks", fix.length > 0);
  ok(
    "only the input saves on Enter; a focused button answers itself",
    /if \(event\.target !== this\.input\) return;/.test(fix),
  );

  // ------------------------------ Enter on a dialogue's button is its click ---
  //
  // The print and date panels are hand-built dialogues with a keydown listener
  // on the panel. Both answered Enter by running the action, so tabbing to the
  // panel's close `×` and pressing Enter printed or converted instead of
  // closing it.
  check(
    "a button in the print dialog gets its own Enter",
    /if \(event\.target instanceof HTMLButtonElement\) return;\s*event\.preventDefault\(\);\s*event\.stopPropagation\(\);\s*go\.click\(\);/.test(
      main,
    ),
    true,
  );
  check(
    "and so does a button in the date dialog",
    /if \(event\.target instanceof HTMLButtonElement\) return;\s*event\.preventDefault\(\);\s*event\.stopPropagation\(\);\s*run\(\);/.test(
      main,
    ),
    true,
  );

  // ------------------------- a dead drawer's failure does not paint over the new
  //
  // The own-layer drawer takes a ticket per draw and its row helpers honour it,
  // but its `catch` wrote the error sentence straight into the note — so a slow
  // drawer that failed after the reader switched tabs put its refusal over the
  // tab that had loaded fine.
  const yours = files.find(([f]) => f === "yoursview.ts")?.[1] ?? "";
  ok("the own-layer drawer is where this guard looks", yours.length > 0);
  ok(
    "its failure is shown only while that draw still owns the drawer",
    /if \(this\.live\?\.current\(\)\) sayTrouble\(this\.note, e\);/.test(yours),
  );

  // ------------------- the marks drawer lists highlights, not bookmarks only
  //
  // `api.bookmarks()` is the bookmark-only *take me back* list. The drawer's
  // own Marks tab drew from it, so a highlight made on a page never appeared
  // in the one list meant to hold everything of yours.
  ok(
    "the marks drawer asks for every mark and not the bookmark list",
    yours.includes("api.marks()") && !yours.includes("api.bookmarks()"),
  );

  // ------------------------- a click's `pick` answer is newest-only and caught
  //
  // `moved` took a ticket and handled only its success; `pick` took neither, so
  // two clicks in a row let the slower old answer drag the other columns back,
  // and a refusal escaped a `void`ed call unannounced.
  const picked = main.slice(main.indexOf("async function whenPicked("), main.indexOf("async function whenFocused("));
  ok("the window's pick handler is where this guard looks", picked.length > 0);
  ok("a pick takes a ticket of its own per pane", /const pickers = new Map<PaneId, Latest>\(\);/.test(main));
  ok("and draws only if its answer is the newest", /await latest\.attempt\(\s*\(\) => api\.pick\(pane, at\),/.test(picked));
  ok(
    "and both moved and pick say a refusal instead of dropping it",
    (main.match(/\(e\) => announce\(trouble\(e, "follow"\)\.said, true\),/g) ?? []).length >= 2,
  );
}
