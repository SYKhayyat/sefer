import { readFileSync } from "node:fs";
import { check, ok } from "./harness.mjs";
import {
  aspectRatio,
  MAX_RENDER_WIDTH,
  MIN_RENDER_WIDTH,
  pageTurn,
  quantizedWidth,
  spreadPair,
  WIDTH_STEP,
} from "../.tmp-test/scanpage.mjs";

export function run() {
  check("nesting width stays inside the supported range", quantizedWidth(0), MIN_RENDER_WIDTH);
  check("a tiny viewport gets the minimum readable render", quantizedWidth(200, 1), MIN_RENDER_WIDTH);
  check("a huge viewport is capped", quantizedWidth(9000, 2), MAX_RENDER_WIDTH);

  const a = quantizedWidth(700, 1);
  const b = quantizedWidth(701, 1);
  check("widths in one step share a render", a, b);
  ok("and the shared width is a step boundary", a % WIDTH_STEP === 0);

  const retina = quantizedWidth(700, 2);
  ok("a retina screen asks for more pixels than a standard one", retina > a);
  check("bad device pixel ratios fall back to one", quantizedWidth(700, Number.NaN), a);

  check("aspect ratio is width over height", aspectRatio(1000, 500), 2);
  check("a degenerate page keeps a square placeholder", aspectRatio(0, 500), 1);
  check("a non-finite size keeps a square placeholder", aspectRatio(Number.NaN, 500), 1);

  check("single-page mode shows only the current page", spreadPair(3, 10, false), [3]);
  check("a spread shows the current page and the next", spreadPair(3, 10, true), [3, 4]);
  check("the last page of a spread has no dangling second page", spreadPair(10, 10, true), [10]);

  // --- a page turns leftward, and not while a box has the arrows -------------
  check("ArrowLeft turns forward, the way a Hebrew book opens", pageTurn("ArrowLeft"), 1);
  check("PageDown turns forward too", pageTurn("PageDown"), 1);
  check("ArrowRight turns back", pageTurn("ArrowRight"), -1);
  check("PageUp turns back", pageTurn("PageUp"), -1);
  check("any other key turns nothing", pageTurn("ArrowUp"), 0);
  check("a letter turns nothing", pageTurn("a"), 0);

  // --- the page-turn buttons read right-to-left ------------------------------
  //
  // A Hebrew book turns forward to the left, and the body's arrow keys already
  // turn it that way (`ArrowLeft` forward). The bar's two buttons were wired the
  // other way round for their place on screen: the right-hand one went forward
  // and the left-hand one went back, so a reader clicking left to go on went
  // back a daf.
  const scan = readFileSync(new URL("../src/scanview.ts", import.meta.url), "utf8");
  ok(
    "the previous-page button wears the rightward chevron and goes back",
    /const previous = button\("›", say\("scanPrev"\), \(\) => void this\.turn\(-1\)\);/u.test(scan),
  );
  ok(
    "the next-page button wears the leftward chevron and goes forward",
    /const next = button\("‹", say\("scanNext"\), \(\) => void this\.turn\(1\)\);/u.test(scan),
  );
  ok(
    "and the two sit either side of the page box, right for back and left for forward",
    /bar\.append\(\s*previous,\s*this\.pageBox,\s*next,/u.test(scan),
  );

  ok(
    "the scan's key handler leaves the arrow keys to a box being typed in",
    /target\.closest\("input, textarea, select, \[contenteditable='true'\]"\)/u.test(scan),
  );
  ok(
    "and uses the one page-turn rule the tests hold",
    /const by = pageTurn\(event\.key\);\s*if \(by !== 0\) void this\.turn\(by\);/.test(scan),
  );

  // --- a page turn drops the half-picked run, and an old answer stays behind --
  //
  // A scan highlight is two clicks on one page. `from` survived a page turn, so
  // the first word picked on page 3 armed a run whose second click landed on
  // page 4 — a highlight on a range nobody chose. And an `scan_fix` / `scan_mark`
  // answer that arrived after a turn replaced the new page's words or marks with
  // the old page's.
  const goTo = scan.slice(
    scan.indexOf("private async goTo("),
    scan.indexOf("private async goToPlace(", scan.indexOf("private async goTo(")),
  );
  ok("the scan's goTo is where this guard looks", goTo.length > 0);
  ok("turning the page drops the half-picked run", /this\.from = null;/.test(goTo));
  ok("and closes a correction box opened on the page left", /this\.stopCorrecting\(\);/.test(goTo));
  const pick = scan.slice(
    scan.indexOf("private async pick("),
    scan.indexOf("private markButton(", scan.indexOf("private async pick(")),
  );
  ok(
    "a highlight answer is dropped when the page turned while it was written",
    /const page = this\.page;[\s\S]*?const marks = await api\.scanMark\([^\n]*page[^\n]*\);[\s\S]*?if \(page !== this\.page\) return;/.test(
      pick,
    ),
  );
  ok(
    "a correction answer is dropped when the page turned while it was written",
    /const onPage = this\.page;[\s\S]*?const words = await api\.scanFix\([^\n]*onPage[^\n]*\);[\s\S]*?if \(onPage !== this\.page\) return;/.test(
      scan,
    ),
  );

  // --- J3: a 500-page scan measured ------------------------------------------
  //
  // The fixture scan opened while writing this (user-berachos-combined.pdf) is
  // 302 pages of 360x576 pt; 500 is the review's rounder number. The render
  // width depends on the pane and the screen, never on the page, so every page
  // of a 500-page sefer at a 760px pane on a 1.5x screen decodes at the same
  // quantised 1152px width and its 0.625 aspect gives 1843px of height: about
  // 2.12 megapixels per page, and no page can ask for more than the 3200px
  // ceiling. None of these steps re-measures per page: the aspect is cached
  // per sefer and the width only moves in 128px steps.
  {
    const pages = 500;
    const width = quantizedWidth(760, 1.5);
    const aspect = aspectRatio(360, 576);
    const height = width / aspect;
    const megapixels = (width * height) / 1e6;
    check("a 500-page scan's pages all share one render width (the window's size, not the page's)", width, 1152);
    ok("which is a step boundary", width % WIDTH_STEP === 0);
    ok("each page of the 500 is under 2.2 megapixels", megapixels < 2.2);
    ok("and the whole 500-page read stays under 1.1 gigapixels decoded", (width * height * pages) / 1e9 < 1.1);
    // A resize inside one 128px step must not queue a re-render for every pixel.
    const wobble = [700, 730, 745, 760].map((w) => quantizedWidth(w, 1.5));
    check("a resize inside one step does not change the render width", new Set(wobble).size, 1);
    const outside = [780, 900, 1000].map((w) => quantizedWidth(w, 1.5));
    ok("while a resize across a step does move to a new width", new Set(outside).size === outside.length);
    check("a retina screen at the same 760px pane stays at 1152px", quantizedWidth(760, 1.5), 1152);
    check("and a 1x screen at the same pane renders 768px, not 1152", quantizedWidth(760, 1), 768);
  }
  // --- a go-to-daf lookup cannot turn the page back ---------------------------
  //
  // The page number is a ticket for the draw, but `goToPlace` awaited
  // `scanPageOf` before calling `goTo`. Two daf entries in quick succession —
  // or one entry and an arrow key — let the older lookup answer last and move
  // the reader to the daf they had already left.
  const placeAt = scan.indexOf("private async goToPlace(");
  const placeEnd = scan.indexOf("private async draw(", placeAt);
  const place = placeAt >= 0 && placeEnd > placeAt ? scan.slice(placeAt, placeEnd) : "";
  ok("the go-to-daf method is where this guard looks", place.length > 0);
  ok("a daf lookup takes a ticket before asking", /const ticket = this\.places\.take\(\);[\s\S]*?await api\.scanPageOf/.test(place));
  ok("and a stale answer does not turn the page", /const ticket = this\.places\.take\(\);[\s\S]*?await api\.scanPageOf[\s\S]*?if \(!ticket\.current\(\)\) return;/.test(place));
  ok("turning the page supersedes a lookup still in flight", /private async goTo\(page: number\)[\s\S]*?this\.places\.take\(\);/.test(goTo));

  // --- a second Enter in the correction box cannot restore the old words ----
  //
  // The correction box stays open until `scanFix` answers, so pressing Enter
  // twice sends two writes. The older answer arriving last replaced the page's
  // words with the older correction and repainted every rectangle from it.
  ok(
    "a correction write takes a ticket and only the newest draws",
    /const ticket = this\.corrections\.take\(\);[\s\S]*?const words = await api\.scanFix\([^\n]*\);[\s\S]*?if \(!ticket\.current\(\)\) return;[\s\S]*?if \(onPage !== this\.page\) return;/.test(
      scan,
    ),
  );
  ok("opening another correction supersedes a write still in flight", /private correct\([\s\S]*?this\.corrections\.take\(\);/.test(scan));
  ok("turning the page supersedes a correction write too", /private async goTo\(page: number\)[\s\S]*?this\.corrections\.take\(\);/.test(goTo));
}
