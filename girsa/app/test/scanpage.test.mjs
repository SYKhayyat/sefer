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
}
