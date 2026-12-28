// The compare desk and the parallels lane (#47).
//
// A parallel is a claim about two refs: *this place and that place say the
// same thing*. The engine owns the claim (`girsa_app::parallels`): which places
// are offered on the lane, whether a pair may be shown side by side at all,
// and where each ref's words stand today. This file draws what it is handed
// and sends the clicks back.
//
// # Two things in one column
//
// The lane lists what the graph says is parallel to the place the reader is
// standing on. The desk beneath it puts a chosen pair side by side, with each
// side in its own column and its own scroll — a parallel does not make the
// line after it a parallel, so a column that followed its neighbour would show
// a correspondence nobody claimed.
//
// # A comparison is a pair of refs
//
// The two boxes hold refs, and nothing else is kept. Asking again after a
// sefer is re-segmented follows both places through the redirect table and
// says which of them moved; the engine's refusal arrives with a name on it and
// is said in the window's language.

import { api, type ComparedRow, type LinkRow, type Parallels } from "./api.ts";
import { about, button, field, shut } from "./controls.ts";
import { dock, undock, wideAs } from "./dock.ts";
import { Latest } from "./latest.ts";
import { say } from "./say.ts";
import { clearTrouble, trouble } from "./trouble.ts";

/** Open a place by its ref — the window decides which tab it lands in. */
type Opened = (work: string, at: string) => Promise<void>;

/** What the claim behind a comparison was, in one line. */
export function claimSaid(
  row: Pick<ComparedRow, "method" | "confidence" | "curated">,
): string {
  const percent = `${Math.round(row.confidence * 100)}%`;
  if (row.method === "machine-found") {
    const notCurated = row.curated ? "" : ` · ${say("compareNotCurated")}`;
    return `${say("compareMachineFound")} · ${percent}${notCurated}`;
  }
  if (row.method === "by-hand") {
    return `${say("compareHand")} · ${percent}`;
  }
  return `${say("compareSeed")} · ${row.method} · ${percent}`;
}

/** A lane row's label: the sefer, the place, and how the claim was made. */
export function laneRowSaid(row: LinkRow): string {
  const place = row.gone ? row.title : `${row.title} ${row.said}`;
  return `${place} · ${claimSaid(row)}`;
}

export class CompareView {
  readonly element: HTMLElement;
  private readonly left: HTMLInputElement;
  private readonly right: HTMLInputElement;
  private readonly note: HTMLElement;
  private readonly actions: HTMLElement;
  private readonly lane: HTMLElement;
  private readonly columns: HTMLElement;
  private opened: Opened | null = null;
  private readonly draws = new Latest();
  /** Which place the lane was asked about, so a stale answer is ignored. */
  private askedAt: string | null = null;

  get isOpen(): boolean {
    return this.element.classList.contains("is-open");
  }

  constructor() {
    this.element = document.createElement("section");
    this.element.className = "compare";
    this.element.setAttribute("aria-label", say("compareTitle"));

    const head = document.createElement("header");
    head.className = "compare-head";
    const title = document.createElement("span");
    title.className = "compare-title";
    title.textContent = say("compareTitle");
    head.append(title, shut(() => this.close()));

    const form = document.createElement("form");
    form.className = "compare-form";
    this.left = field(say("compareLeft"), {
      className: "compare-ref",
      placeholder: "girsa:…",
      dir: "ltr",
    });
    this.right = field(say("compareRight"), {
      className: "compare-ref",
      placeholder: "girsa:…",
      dir: "ltr",
    });
    const go = document.createElement("button");
    go.type = "submit";
    go.className = "compare-go";
    go.textContent = say("compareGo");
    go.title = say("compareGoWhy");
    form.append(this.left, this.right, go);
    form.addEventListener("submit", (event) => {
      event.preventDefault();
      void this.compare();
    });

    this.note = document.createElement("p");
    this.note.className = "compare-note";

    this.actions = document.createElement("div");
    this.actions.className = "compare-actions";

    const lane = document.createElement("section");
    lane.className = "compare-lane";
    const laneHead = document.createElement("h3");
    laneHead.className = "compare-lane-head";
    laneHead.textContent = say("compareLane");
    this.lane = document.createElement("div");
    this.lane.className = "compare-lane-list";
    lane.append(laneHead, this.lane);

    this.columns = document.createElement("div");
    this.columns.className = "compare-columns";

    this.element.append(
      head,
      about(say("compareAbout")),
      form,
      this.note,
      this.actions,
      lane,
      this.columns,
    );
  }

  onOpen(opened: Opened): void {
    this.opened = opened;
  }

  /**
   * Open the desk on one place and, when it is known, the place it is compared
   * with. With no second ref the lane's first parallel is chosen, because that
   * is what a reader pressing *compare* from a line is asking for.
   */
  async show(left?: string | null, right?: string | null): Promise<void> {
    this.element.classList.add("is-open");
    dock("compare", wideAs("--compare-wide"));
    this.note.textContent = "";
    this.actions.replaceChildren();
    this.columns.replaceChildren();
    this.lane.replaceChildren();
    // A new left place takes its own partner or none: the box must not keep
    // the other side of the comparison before this one.
    if (left) {
      this.left.value = left;
      this.right.value = right ?? "";
    } else if (right) {
      this.right.value = right;
    }
    const one = this.left.value.trim();
    if (!one) {
      this.note.textContent = say("compareRefsFirst");
      return;
    }
    this.askedAt = one;
    this.note.textContent = say("compareLaneReading");
    let found: Parallels | null = null;
    try {
      found = await api.parallels(one);
      if (this.askedAt !== one) return;
      this.drawLane(found);
      this.note.textContent = "";
    } catch (e) {
      if (this.askedAt !== one) return;
      this.note.textContent = trouble(e, "general").said;
    }
    if (this.right.value.trim()) {
      await this.compare();
      return;
    }
    const first = this.lane.querySelector<HTMLButtonElement>(
      ".compare-lane-compare:not(:disabled)",
    );
    if (first) {
      first.click();
      return;
    }
    // A lane that could not be read, or that may be missing half its claims,
    // is not a place with no parallels.
    if (found && found.parallels.length === 0 && !found.incoming_unknown) {
      this.note.textContent = say("compareLaneEmpty");
    }
  }

  close(): void {
    if (!this.isOpen) return;
    this.element.classList.remove("is-open");
    undock("compare");
    this.draws.take();
    this.askedAt = null;
  }

  private drawLane(found: Parallels): void {
    this.lane.replaceChildren();
    if (found.parallels.length === 0 && !found.incoming_unknown) {
      const empty = document.createElement("p");
      empty.className = "compare-lane-empty";
      empty.textContent = say("compareLaneEmpty");
      this.lane.append(empty);
      return;
    }
    for (const row of found.parallels) {
      this.lane.append(this.laneRow(row));
    }
    if (found.incoming_unknown) {
      const warn = document.createElement("p");
      warn.className = "compare-warn";
      warn.textContent = say("linksNoInbound");
      warn.title = say("linksNoInboundWhy");
      this.lane.append(warn);
    }
  }

  private laneRow(row: LinkRow): HTMLElement {
    const line = document.createElement("div");
    line.className = "compare-lane-row";
    const what = document.createElement("span");
    what.className = "compare-lane-said";
    what.textContent = laneRowSaid(row);
    what.title = row.gone ? say("concordanceNoneHere") : say("compareCompareOneWhy");
    const open = button(say("compareOpenOne"), say("compareOpenOneWhy"), () => {
      if (!row.gone) void this.opened?.(row.work, row.at);
    });
    open.disabled = row.gone;
    const compare = button(say("compareCompareOne"), say("compareCompareOneWhy"), () => {
      this.right.value = row.at;
      void this.compare();
    });
    compare.classList.add("compare-lane-compare");
    compare.disabled = row.gone;
    line.append(what, open, compare);
    return line;
  }

  private async compare(): Promise<void> {
    const left = this.left.value.trim();
    const right = this.right.value.trim();
    if (!left || !right) {
      this.note.textContent = say("compareRefsFirst");
      return;
    }
    const ticket = this.draws.take();
    clearTrouble(this.note);
    try {
      const row = await api.compare(left, right);
      if (!ticket.current()) return;
      this.draw(row);
    } catch (e) {
      if (!ticket.current()) return;
      this.columns.replaceChildren();
      this.actions.replaceChildren();
      this.note.textContent = say("compareError");
      const detail = trouble(e, "general");
      this.note.title = detail.detail ?? detail.said;
      const why = document.createElement("p");
      why.className = "compare-refused";
      why.textContent = detail.said;
      this.columns.append(why);
    }
  }

  private draw(row: ComparedRow): void {
    this.note.textContent = claimSaid(row);
    const copy = button(say("compareCopy"), say("compareCopyWhy"), () => {
      void this.copy(row);
    });
    this.actions.replaceChildren(copy);
    this.columns.replaceChildren(
      this.side(row.left, "left"),
      this.side(row.right, "right"),
    );
  }

  private async copy(row: ComparedRow): Promise<void> {
    clearTrouble(this.note);
    try {
      const copied = await api.compareCopy(row.left.at, row.right.at);
      if (copied.put.trouble) {
        const detail = trouble(copied.put.trouble, "copy_scan");
        this.note.textContent = detail.said;
        this.note.title = detail.detail ?? detail.said;
        return;
      }
      this.note.textContent = `${say("copied")} — ${copied.display}`;
    } catch (e) {
      const detail = trouble(e, "copy_scan");
      this.note.textContent = detail.said;
      this.note.title = detail.detail ?? detail.said;
    }
  }

  private side(
    side: ComparedRow["left"],
    which: "left" | "right",
  ): HTMLElement {
    const box = document.createElement("article");
    box.className = `compare-side compare-${which}`;
    box.dataset.at = side.at;
    const head = document.createElement("header");
    head.className = "compare-side-head";
    const name = document.createElement("h4");
    name.className = "compare-side-name";
    name.textContent = side.said;
    head.append(name);
    if (side.moved) {
      const moved = document.createElement("span");
      moved.className = "compare-moved";
      moved.textContent = say("compareMoved");
      moved.title = `${side.asked} → ${side.at}`;
      head.append(moved);
    }
    const text = document.createElement("p");
    text.className = "compare-text";
    text.textContent = side.text;
    text.dir = "rtl";
    box.append(head, text);
    return box;
  }
}
