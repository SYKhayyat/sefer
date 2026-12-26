import { check, ok, notOk } from "./harness.mjs";
import { Backs, sameReturn } from "../.tmp-test/history.mjs";

const point = (at, extra = {}) => ({
  tab: 0,
  pane: 4,
  slug: "bavli/berakhot",
  at,
  linksOpen: true,
  linksAt: at,
  ...extra,
});

export function run() {
  const backs = new Backs();
  notOk("a fresh tab has nowhere to go back to", backs.peek(0));
  check("and popping it is null, not an error", backs.pop(0), null);

  const first = point("girsa:x/1#1");
  const second = point("girsa:x/2#2");
  backs.push(0, first);
  backs.push(0, second);
  check("back returns the newest point first", backs.pop(0), second);
  check("and then the one before it", backs.pop(0), first);
  check("until the stack is empty", backs.depth(0), 0);

  backs.push(0, first);
  backs.push(1, second);
  check("tabs keep separate stacks", backs.peek(0), first);
  check("so going back in tab 1 does not touch tab 0", backs.pop(1), second);
  check("and tab 0 still has its own point", backs.pop(0), first);

  backs.push(0, first);
  backs.push(0, { ...first });
  check("the same point twice does not make a second back press", backs.depth(0), 1);
  backs.push(0, { ...first, at: "girsa:x/2#2", linksAt: "girsa:x/2#2" });
  check("a different passage is a different point", backs.depth(0), 2);

  const capped = new Backs(2);
  capped.push(0, point("1"));
  capped.push(0, point("2"));
  capped.push(0, point("3"));
  check("a deep chain keeps the most recent points", capped.depth(0), 2);
  check("and the oldest falls off the bottom", capped.pop(0).at, "3");
  check("then the next oldest of the kept pair", capped.pop(0).at, "2");

  ok("two identical points compare equal", sameReturn(first, { ...first }));
  notOk(
    "a different links panel is a different point",
    sameReturn(first, { ...first, linksOpen: false }),
  );

  // Closing one tab used to clear every tab's back history, not just the tab
  // that closed. The stacks after the closed index also have to move down with
  // their tabs.
  const closing = new Backs();
  closing.push(0, point("a", { tab: 0 }));
  closing.push(1, point("b", { tab: 1, pane: 5 }));
  closing.push(2, point("c", { tab: 2, pane: 6 }));
  closing.closed(0);
  check("closing the first tab drops its own back history", closing.peek(0).at, "b");
  check("and the point now names the tab it is in", closing.peek(0).tab, 0);
  check("the next tab's history moves down with it", closing.peek(1).at, "c");
  check("and names its new tab", closing.peek(1).tab, 1);
  check("and the closed tab's own history is gone", closing.peek(2), null);
  closing.closed(1);
  check("closing the last tab leaves the earlier one alone", closing.peek(0).at, "b");
  check("and has no stack of its own", closing.peek(1), null);

  // Dragging a tab used to clear every tab's back history. A reorder changes
  // no tab's content, so each stack — and the tab each point records — has to
  // follow its tab to the new index (#111).
  const dragging = new Backs();
  dragging.push(0, point("a", { tab: 0 }));
  dragging.push(1, point("b", { tab: 1, pane: 5 }));
  dragging.push(2, point("c", { tab: 2, pane: 6 }));
  dragging.moved(0, 2);
  check("dragging the first tab to the end keeps its back history", dragging.peek(2).at, "a");
  check("and the point now names the tab it is in", dragging.peek(2).tab, 2);
  check("the tab it passed moves down one with its history", dragging.peek(0).at, "b");
  check("and names its new tab", dragging.peek(0).tab, 0);
  check("the last tab moves down one with its history", dragging.peek(1).at, "c");
  check("and names its new tab", dragging.peek(1).tab, 1);
  dragging.moved(2, 0);
  check(
    "and dragging it back puts every stack where it was",
    [dragging.peek(0).at, dragging.peek(1).at, dragging.peek(2).at],
    ["a", "b", "c"],
  );
}
