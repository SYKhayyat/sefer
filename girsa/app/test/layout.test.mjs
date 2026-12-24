// The divider's keyboard moves, which are only arithmetic and direction.
//
// A vertical split is laid out right to left: its first child is the pane on
// the right, so its share grows as the divider moves left. The arrow keys used
// the same sign for both axes, so on a side-by-side split the right arrow
// moved the line left and the left arrow moved it right.

import { check } from "./harness.mjs";
import { arrowMove, nudged } from "../.tmp-test/layout.mjs";

export function run() {
  check("one press is a tenth of a per cent per step and is clamped", nudged(500, 10, [100, 900]), 510);
  check("clamps below the smallest share", nudged(100, -10, [100, 900]), 100);
  check("clamps above the largest share", nudged(900, 10, [100, 900]), 900);

  check(
    "on a side-by-side split the right arrow moves the divider right, shrinking the right-hand first pane",
    arrowMove("vertical", "ArrowRight"),
    -10,
  );
  check(
    "and the left arrow moves it left, growing that pane",
    arrowMove("vertical", "ArrowLeft"),
    10,
  );
  check("on a stacked split the down arrow moves the divider down", arrowMove("horizontal", "ArrowDown"), 10);
  check("and the up arrow moves it up", arrowMove("horizontal", "ArrowUp"), -10);
  check("a sideways arrow does nothing on a stacked split", arrowMove("horizontal", "ArrowRight"), null);
  check("and a vertical arrow does nothing on a side-by-side split", arrowMove("vertical", "ArrowDown"), null);
  check("any other key moves nothing", arrowMove("vertical", "a"), null);
}
