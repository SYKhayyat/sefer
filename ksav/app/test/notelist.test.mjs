// The multi-note view's model: rows from a scope, the virtual window, and the
// two directions of editing (`decisions/2026-11-23-frontends-are-views-in-boxes.md`
// §4, step 6).
//
// The viewport arithmetic is the part the design asks for and the shipped
// single-editor list never had: only rows near the screen are live. These
// checks hold the window to its edges and to the spacers that keep the scroll
// height equal to the full list.

import { check, ok, notOk } from "./harness.mjs";
import { ChangeSet, Text } from "@codemirror/state";
import * as list from "../.tmp-test/notelist.mjs";

/** A note span with only what the scope and the rows read. */
function span(from, to, depth, series = "הערה", bodyFrom = from + 1, bodyTo = to - 1) {
  return { from, to, bodyFrom, bodyTo, depth, series, hasBody: true, command: "הערה", text: "", deferred: null };
}

export async function run() {
  // ---------------------------------------------------------- the window

  {
    const heights = [10, 10, 10, 10, 10];
    const w = list.windowOf(heights, 0, 20, 0);
    check("at the top the first two rows are live", [w.start, w.end], [0, 2]);
    check("…with no spacer above them", w.top, 0);
    check("…and the rest below", w.bottom, 30);

    const mid = list.windowOf(heights, 25, 20, 0);
    check("in the middle, the rows in view are live", [mid.start, mid.end], [2, 5]);
    check("…the spacer above is the rows already scrolled past", mid.top, 20);
    check("…and the spacer below is what is left", mid.bottom, 0);

    const last = list.windowOf(heights, 30, 20, 0);
    check("at the bottom only the last rows are live", [last.start, last.end], [3, 5]);
    check("…with the bottom spacer empty", last.bottom, 0);

    const over = list.windowOf(heights, 20, 20, 1);
    check("overscan keeps a row either side", [over.start, over.end], [1, 5]);

    const tall = list.windowOf([40, 40, 40, 40], 40, 30, 0);
    check("a tall row that crosses the whole viewport is live", [tall.start, tall.end], [1, 2]);

    const none = list.windowOf([], 0, 500);
    check("no rows, no window", [none.start, none.end, none.top, none.bottom], [0, 0, 0, 0]);

    // The invariant the spacers exist for: top + live heights + bottom is the
    // height of the whole list, at every scroll position.
    let held = true;
    for (let top = 0; top <= 50; top += 3) {
      const w2 = list.windowOf(heights, top, 17, 1);
      const live = heights.slice(w2.start, w2.end).reduce((a, b) => a + b, 0);
      if (w2.top + live + w2.bottom !== 50) held = false;
    }
    ok("spacers keep the total scroll height equal to the list's", held);
  }

  // ---------------------------------------------------------- rows from a scope

  {
    const doc = "אבג";
    // No notes in a plain string; rowsOf must answer empty rather than throw.
    check("a document with no notes has no rows", list.rowsOf(doc, { part: "notes" }).length, 0);
  }

  // ---------------------------------------------------------- following the primary

  {
    // A rows-shaped list, with a document whose Text-like object answers sliceString.
    const text = (s) => Text.of(s.split("\n"));
    const row = (from, to, id = "r" + from) => ({
      id,
      range: { from, to },
      marker: 0,
      label: "1",
      series: "הערה",
      depth: 0,
      text: "",
    });

    // A change wholly inside the row is the row's own change.
    {
      const rows = [row(10, 20)];
      const s = "0".repeat(30);
      const changes = ChangeSet.of([{ from: 12, to: 14, insert: "xyz" }], 30);
      const [f] = list.followPrimary(rows, changes, text(s.slice(0, 12) + "xyz" + s.slice(14)));
      check("a change inside the row moves its range by the same delta", f.range, { from: 10, to: 21 });
      notOk("…and is not gone", !!f.gone);
    }

    // A change above the row moves it without touching its text.
    {
      const rows = [row(10, 20)];
      const changes = ChangeSet.of([{ from: 2, to: 2, insert: "abc" }], 30);
      const [f] = list.followPrimary(rows, changes, text("ab" + "0".repeat(30)));
      check("an insertion above the row pushes the row down", f.range, { from: 13, to: 23 });
      check("…with no reset", f.text, undefined);
    }

    // A change that swallows the row says gone, never throws a length error.
    {
      const rows = [row(10, 20)];
      const changes = ChangeSet.of([{ from: 0, to: 30, insert: "z" }], 30);
      const [f] = list.followPrimary(rows, changes, text("z"));
      ok("a row deleted from outside is reported gone, not guessed", f.gone === true);
    }

    // Forwarding a row's change puts it in primary coordinates.
    {
      const row1 = { range: { from: 10, to: 20 } };
      const changes = ChangeSet.of([{ from: 1, to: 2, insert: "Q" }], 10);
      const specs = list.forwardRow(row1, changes);
      check("a row's edit is forwarded at the row's offset", [specs[0].from, specs[0].to, String(specs[0].insert)], [11, 12, "Q"]);
    }
  }

  // ---------------------------------------------------------- crossing rows

  {
    check("ArrowDown at the last row stays put", list.crossed(2, 1, 3), null);
    check("ArrowUp at the first row stays put", list.crossed(0, -1, 3), null);
    check("ArrowDown crosses to the next", list.crossed(1, 1, 3), 2);
    check("ArrowUp crosses to the previous", list.crossed(1, -1, 3), 0);
  }

  // ---------------------------------------------------------- the live list

  {
    const mk = (n) => ({
      id: "r" + n,
      range: { from: n * 10 + 1, to: n * 10 + 7 },
      marker: n * 10,
      label: String(n + 1),
      series: "הערה",
      depth: 0,
      text: "note" + n,
    });
    const rows = [mk(0), mk(1), mk(2), mk(3), mk(4)];
    const made = [];
    const editors = new Map();
    const make = (row, text) => {
      const ed = { row: row.id, text, destroyed: false, focused: null, setText(t) { this.text = t; }, focus(edge) { this.focused = edge; }, destroy() { this.destroyed = true; } };
      made.push(ed.row);
      editors.set(row.id, ed);
      return ed;
    };
    const live = new list.NoteList(rows, make, () => 10, 0);
    live.setViewport(0, 20);
    check("only the rows in the viewport have live editors", [...live.live.keys()], ["r0", "r1"]);
    live.setViewport(20, 20);
    check("scrolling brings the next rows in and drops the old ones", [...live.live.keys()], ["r2", "r3"]);
    ok("…and the dropped rows' editors are destroyed", editors.get("r0").destroyed && editors.get("r1").destroyed);
    live.setViewport(0, 20);
    check("scrolling back makes the earlier rows live again", [...live.live.keys()], ["r0", "r1"]);

    // A row's edit forwarded to the primary.
    const fwd = live.edit("r0", ChangeSet.of([{ from: 1, to: 2, insert: "X" }], 6));
    check("an edit in a live row is forwarded in primary coordinates", [fwd[0].from, fwd[0].to, String(fwd[0].insert)], [2, 3, "X"]);

    // The primary changes: a row inside the change is reset with new text.
    const before = Text.of("0123456789".repeat(5).split("\n"));
    const ch = ChangeSet.of([{ from: 1, to: 3, insert: "Z" }], 50);
    const after = ch.apply(before);
    const res = live.primaryChanged(ch, after);
    const r0 = live.rows.find((r) => r.id === "r0");
    check("a row whose body changed gets its new text", r0?.text, after.sliceString(r0.range.from, r0.range.to));
    check("…and no row is reported gone", res.gone, []);

    // The primary deletes a row's whole range: gone, editor destroyed.
    const ch2 = ChangeSet.of([{ from: 0, to: 12, insert: "" }], after.length);
    const after2 = ch2.apply(after);
    const res2 = live.primaryChanged(ch2, after2);
    ok("a row swallowed by a primary change is dropped", res2.gone.includes("r0"));
    notOk("…and no longer a row", live.rows.some((r) => r.id === "r0"));

    // Arrow crossing focuses the next row, bringing it live if needed.
    const target = live.rows[0].id;
    live.setViewport(0, 10);
    ok("ArrowDown at a row's edge crosses to the next row", live.cross(target, 1));
    check("…and moves the keyboard to its start", editors.get(live.rows[1].id)?.focused, "start");
    check("ArrowUp at the first row stays put", live.cross(live.rows[0].id, -1), false);

    live.destroy();
    check("destroying the list destroys every live editor", live.live.size, 0);
  }
}
