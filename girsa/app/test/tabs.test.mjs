// The tab strip's two verbs that are not about one tab: the overflow menu
// threshold and the order in which "close others" has to be sent to the shell.

import { check, ok } from "./harness.mjs";
import { closeOthersOrder, draggedFrom, livePaneIds, overflowing, TAB_OVERFLOW } from "../.tmp-test/tabs.mjs";

export async function run() {
  ok("the tab menu waits until the strip has outgrown a scan", overflowing(TAB_OVERFLOW + 1));
  ok("a strip within the limit needs no menu", !overflowing(TAB_OVERFLOW));
  ok("a caller can set its own limit", !overflowing(8, 8) && overflowing(3, 2));

  check(
    "close others goes from the end so original indices stay valid",
    closeOthersOrder(4, 1),
    [3, 2, 0],
  );
  check("closing others around the first tab", closeOthersOrder(3, 0), [2, 1]);
  check("closing others around the last tab", closeOthersOrder(3, 2), [1, 0]);

  check("close others declines a single tab", closeOthersOrder(1, 0), []);
  check("close others declines an impossible active index", closeOthersOrder(3, 3), []);
  check("close others declines a negative active index", closeOthersOrder(3, -1), []);
  check("close others declines a fractional active index", closeOthersOrder(3, 1.5), []);

  // --- a pane in another tab is still open -----------------------------------
  //
  // Pruning the views against the active tab's panes deleted the other tabs'
  // views on every switch, so coming back rebuilt the sefer and lost the scroll
  // position and folded headings. The workspace's full set is what decides.
  const tabs = [
    { panes: [{ id: 1 }, { id: 2 }] },
    { panes: [{ id: 3 }] },
  ];
  check("panes in every tab are live, not only the active tab's", [...livePaneIds(tabs)].sort((a, b) => a - b), [1, 2, 3]);
  check("a workspace with no tabs has no live panes", [...livePaneIds([])], []);
  check("a closed pane is not live", livePaneIds([{ panes: [{ id: 1 }] }]).has(2), false);

  // --- a drop that is not a tab carries no tab index -------------------------
  //
  // `Number("")` is 0, so a selected word or a file dropped on the strip moved
  // tab 0 to the drop target. Only a whole non-negative number names a tab.
  check("the tab a drag started on is its index", draggedFrom("3"), 3);
  check("zero is a real tab when it is said", draggedFrom("0"), 0);
  check("surrounding space does not make an index", draggedFrom(" 2 "), 2);
  check("an empty payload is not tab zero", draggedFrom(""), null);
  check("nor is a missing payload", draggedFrom(undefined), null);
  check("nor a null one", draggedFrom(null), null);
  check("nor words", draggedFrom("hello"), null);
  check("nor a fraction", draggedFrom("1.5"), null);
  check("nor a negative index", draggedFrom("-1"), null);
}
