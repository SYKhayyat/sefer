// The people behind the seforim, in the order time puts them (#46).
//
// The register itself is built and dated in Rust (`girsa_corpus::commentator`,
// wrapped for the window by `view::CommentatorsView`). This panel does no
// history and invents no dates: it draws the rows in the order Rust sorted
// them, with the undated people last and labelled as undated, and each base
// sefer opens through the same `openFound` the links and chain panels use.

import {
  api,
  type BiographyAnswer,
  type CommentatorRow,
  type CommentatorsView,
} from "./api.ts";
import { about, button, field, shut } from "./controls.ts";
import { dock, undock, wideAs } from "./dock.ts";
import { Latest } from "./latest.ts";
import { mapLine, mapPoints, mapSummary, mapX, mapY } from "./mapview.ts";
import { person, sefer } from "./names.ts";
import { fill, say } from "./say.ts";
import { clearTrouble, sayTrouble } from "./trouble.ts";

/** How long the filter box waits after the last key before asking Rust. */
const FILTER_SETTLED = 70;

/**
 * The person's own name in the language the seforim are named in.
 *
 * The other spelling in the register is kept beside it rather than replacing
 * the chosen name: two spellings in the catalogue are one man, and both are
 * worth seeing when the corpus is what wrote them.
 */
export function timelineName(personRow: CommentatorRow): string {
  return person(personRow.name, personRow.en_name);
}

/** What the row says about when the person lived — years, era, or *no date*. */
export function timelineWhen(personRow: CommentatorRow): string {
  if (personRow.years) return personRow.years;
  if (personRow.era) return personRow.era;
  return say("chainNoDate");
}

/**
 * Where the person comments, each base sefer once and named in the window's
 * language. The order is the register's, not sorted here: a reordering would
 * be the window deciding what order the corpus lists a man's places in.
 */
export function timelineOn(personRow: CommentatorRow): string[] {
  return personRow.on.map((base) => sefer(base));
}

/** Where the shelf's places file puts this person, or nothing when it does
 * not speak of him. Only a `told` answer is drawn: an absence is not a place. */
export function timelinePlace(personRow: CommentatorRow): string {
  return personRow.place.state === "told"
    ? `${personRow.place.place} · ${personRow.place.source}`
    : "";
}

/** What the foot of the panel says about the people the rows cannot place. */
export function timelineFoot(view: CommentatorsView): string {
  const parts: string[] = [];
  if (view.anonymous > 0) parts.push(fill("timelineAnonymous", { count: view.anonymous }));
  if (view.unplaced > 0) parts.push(fill("timelineUnplaced", { count: view.unplaced }));
  return parts.join(" · ");
}

/**
 * The doubt line on one row, as written: the work, the phrase, and the name if
 * the phrase carried one.
 */
export function doubtSaid(doubt: CommentatorRow["doubted"][number]): string {
  const sep = doubt.to ? " " : "";
  return `${sefer(doubt)} — ${doubt.said}${sep}${doubt.to ?? ""}`;
}

/** What the row says about the file's biography of this person, in each of
 * the answer's four states. The text is the file's words as written; a
 * `silent`, `unread` or `no_file` answer is a sentence too, never an empty
 * paragraph. `credit` carries the source and edition only when there is a
 * biography to credit. */
export interface TimelineBiography {
  kind: BiographyAnswer["state"];
  text: string;
  credit: string;
}

export function timelineBiography(answer: BiographyAnswer): TimelineBiography {
  switch (answer.state) {
    case "told":
      return {
        kind: "told",
        text: answer.text,
        credit: fill("timelineBiographyCredit", {
          source: answer.source,
          version: answer.version,
        }),
      };
    case "silent":
      return {
        kind: "silent",
        text: fill("timelineBiographySilent", {
          version: answer.version,
          people: answer.people,
        }),
        credit: "",
      };
    case "unread":
      return {
        kind: "unread",
        text: fill("timelineBiographyUnread", { why: answer.why }),
        credit: "",
      };
    case "no_file":
      return { kind: "no_file", text: say("timelineBiographyNoFile"), credit: "" };
  }
}

/** The file-wide state (`no_file` or `unread`) is said once above the rows,
 * not repeated on every person; `silent` and `told` belong to a person and
 * are drawn on that person's row. */
export function timelineBiographyNote(view: CommentatorsView): string {
  const first = view.people[0]?.biography;
  if (!first || (first.state !== "no_file" && first.state !== "unread")) return "";
  return timelineBiography(first).text;
}

export class TimelineView {
  readonly element: HTMLElement;
  private readonly list: HTMLElement;
  private readonly map: HTMLElement;
  private readonly note: HTMLElement;
  private readonly bioNote: HTMLElement;
  private readonly foot: HTMLElement;
  private readonly query: HTMLInputElement;
  private readonly listTab: HTMLButtonElement;
  private readonly mapTab: HTMLButtonElement;
  private mode: "list" | "map" = "list";
  private opened: ((slug: string) => void) | null = null;
  private readonly draws = new Latest();
  private view: CommentatorsView | null = null;
  private waiting: number | null = null;

  get isOpen(): boolean {
    return this.element.classList.contains("is-open");
  }

  constructor() {
    this.element = document.createElement("section");
    this.element.className = "timeline";
    this.element.setAttribute("aria-label", say("timelineTitle"));

    const head = document.createElement("header");
    head.className = "timeline-head";
    const title = document.createElement("span");
    title.className = "timeline-title";
    title.textContent = say("timelineTitle");
    this.note = document.createElement("span");
    this.note.className = "timeline-note";
    this.listTab = button(say("timelineList"), say("timelineTitle"), () =>
      this.setMode("list"),
    );
    this.listTab.classList.add("timeline-mode");
    this.mapTab = button(say("timelineMap"), say("timelineMapWhy"), () =>
      this.setMode("map"),
    );
    this.mapTab.classList.add("timeline-mode");
    this.listTab.setAttribute("aria-pressed", "true");
    this.mapTab.setAttribute("aria-pressed", "false");
    head.append(title, this.note, this.listTab, this.mapTab, shut(() => this.close()));

    this.query = field(say("timelineFilter"), {
      type: "search",
      className: "timeline-filter",
      placeholder: say("timelineFilter"),
    });
    this.query.addEventListener("input", () => {
      if (this.waiting !== null) window.clearTimeout(this.waiting);
      this.waiting = window.setTimeout(() => {
        this.waiting = null;
        void this.redraw();
      }, FILTER_SETTLED);
    });

    this.bioNote = document.createElement("p");
    this.bioNote.className = "timeline-bio-note";
    this.bioNote.hidden = true;

    this.list = document.createElement("div");
    this.list.className = "timeline-list";
    this.map = document.createElement("div");
    this.map.className = "timeline-map";
    this.map.hidden = true;
    this.foot = document.createElement("p");
    this.foot.className = "timeline-foot";
    this.element.append(
      head,
      about(say("timelineAbout")),
      this.query,
      this.bioNote,
      this.list,
      this.map,
      this.foot,
    );
  }

  onOpen(opened: (slug: string) => void): void {
    this.opened = opened;
  }

  async toggle(): Promise<void> {
    if (this.isOpen) {
      this.close();
      return;
    }
    await this.show();
  }

  async show(): Promise<void> {
    this.element.classList.add("is-open");
    dock("timeline", wideAs("--timeline-wide"));
    this.note.textContent = say("timelineReading");
    clearTrouble(this.note);
    await this.ask();
  }

  close(): void {
    if (!this.isOpen) return;
    if (this.waiting !== null) {
      window.clearTimeout(this.waiting);
      this.waiting = null;
    }
    this.element.classList.remove("is-open");
    undock("timeline");
    this.draws.take();
  }

  /** Ask Rust for the register, folded by the same normalizer every search
   * uses. The register's order stays Rust's; the window draws what it is sent. */
  private async ask(): Promise<void> {
    const typed = this.query.value;
    await this.draws.attempt(
      () => api.commentators(typed),
      (answer) => {
        this.view = answer;
        this.draw();
      },
      (e) => {
        this.list.replaceChildren();
        this.bioNote.textContent = "";
        this.bioNote.hidden = true;
        this.foot.textContent = "";
        sayTrouble(this.note, e, "general");
      },
    );
  }

  /** Switch between the chronological list and the coordinate map. */
  private setMode(mode: "list" | "map"): void {
    if (this.mode === mode) return;
    this.mode = mode;
    const onMap = mode === "map";
    this.list.hidden = onMap;
    this.map.hidden = !onMap;
    this.listTab.setAttribute("aria-pressed", String(!onMap));
    this.mapTab.setAttribute("aria-pressed", String(onMap));
    this.draw();
  }

  private async redraw(): Promise<void> {
    if (!this.isOpen) return;
    await this.ask();
  }

  private draw(): void {
    const view = this.view;
    if (!view) return;
    const query = this.query.value;
    const shown = view.people;
    if (this.mode === "map") this.drawMap(view);
    else this.drawList(shown, query);
    this.note.textContent = fill("timelineCount", { count: shown.length });
    this.bioNote.textContent = timelineBiographyNote(view);
    this.bioNote.hidden = this.bioNote.textContent === "";
    this.foot.textContent = timelineFoot(view);
    this.foot.hidden = this.foot.textContent === "";
  }

  private drawList(shown: CommentatorRow[], query: string): void {
    this.list.replaceChildren();
    if (shown.length === 0) {
      const empty = document.createElement("p");
      empty.className = "timeline-empty";
      empty.textContent = say(query.trim() ? "timelineNone" : "timelineEmpty");
      this.list.append(empty);
    } else {
      for (const personRow of shown) this.list.append(this.row(personRow));
    }
  }

  /** The plotted points over a latitude/longitude grid, and a line each under
   * it. A person the file cannot place is in the summary, never a guessed dot. */
  private drawMap(view: CommentatorsView): void {
    this.map.replaceChildren();
    const points = mapPoints(view);

    const summary = document.createElement("p");
    summary.className = "timeline-map-summary";
    summary.textContent = mapSummary(view);
    summary.hidden = summary.textContent === "";

    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    svg.setAttribute("viewBox", "0 0 360 180");
    svg.setAttribute("class", "timeline-map-grid");
    svg.setAttribute("role", "img");
    svg.setAttribute("aria-label", say("timelineMap"));
    for (let x = 0; x <= 360; x += 30) {
      const line = document.createElementNS("http://www.w3.org/2000/svg", "line");
      line.setAttribute("x1", String(x));
      line.setAttribute("y1", "0");
      line.setAttribute("x2", String(x));
      line.setAttribute("y2", "180");
      line.setAttribute("class", "timeline-map-line");
      svg.append(line);
    }
    for (let y = 0; y <= 180; y += 30) {
      const line = document.createElementNS("http://www.w3.org/2000/svg", "line");
      line.setAttribute("x1", "0");
      line.setAttribute("y1", String(y));
      line.setAttribute("x2", "360");
      line.setAttribute("y2", String(y));
      line.setAttribute("class", "timeline-map-line");
      svg.append(line);
    }
    for (const point of points) {
      const dot = document.createElementNS("http://www.w3.org/2000/svg", "circle");
      dot.setAttribute("cx", mapX(point.longitude).toFixed(2));
      dot.setAttribute("cy", mapY(point.latitude).toFixed(2));
      dot.setAttribute("r", "2.4");
      dot.setAttribute("class", "timeline-map-dot");
      const title = document.createElementNS("http://www.w3.org/2000/svg", "title");
      title.textContent = `${point.name} — ${point.place}`;
      dot.append(title);
      svg.append(dot);
    }

    const source = document.createElement("p");
    source.className = "timeline-map-source";
    source.textContent = say("mapAbout");

    this.map.append(summary, svg, source);
    if (points.length > 0) {
      const list = document.createElement("ol");
      list.className = "timeline-map-points";
      for (const point of points) {
        const item = document.createElement("li");
        item.textContent = mapLine(point);
        list.append(item);
      }
      this.map.append(list);
    }
  }

  private row(personRow: CommentatorRow): HTMLElement {
    const row = document.createElement("article");
    row.className = "timeline-person";

    const top = document.createElement("div");
    top.className = "timeline-person-top";
    const name = document.createElement("h3");
    name.className = "timeline-name";
    name.textContent = timelineName(personRow);
    const when = document.createElement("span");
    when.className = "timeline-when";
    when.textContent = timelineWhen(personRow);
    when.classList.toggle("is-empty", !personRow.years && !personRow.era);
    top.append(name, when);

    const detail = document.createElement("p");
    detail.className = "timeline-detail";
    const bits = [fill("timelineWorks", { count: personRow.works })];
    if (personRow.en_name && personRow.en_name !== personRow.name) bits.push(personRow.en_name);
    detail.textContent = bits.join(" · ");
    const spellings = personRow.also_called.filter((s) => s !== personRow.name);
    if (spellings.length > 0) {
      detail.title = `${say("timelineAlsoCalled")}: ${spellings.join(", ")}`;
      const also = document.createElement("span");
      also.className = "timeline-also";
      also.textContent = ` · ${say("timelineAlsoCalled")}: ${spellings.join(", ")}`;
      detail.append(also);
    }

    row.append(top, detail);

    const where = timelinePlace(personRow);
    if (where !== "") {
      const place = document.createElement("p");
      place.className = "timeline-where";
      place.textContent = where;
      row.append(place);
    }

    const on = document.createElement("div");
    on.className = "timeline-on";
    for (const base of personRow.on) {
      const open = button(sefer(base), say("timelineOpenWhy"), () => this.opened?.(base.slug));
      open.classList.add("timeline-place");
      on.append(open);
    }
    row.append(on);

    for (const doubt of personRow.doubted) {
      const note = document.createElement("p");
      note.className = "timeline-doubt";
      note.textContent = doubtSaid(doubt);
      row.append(note);
    }

    const biography = timelineBiography(personRow.biography);
    if (biography.kind === "told" || biography.kind === "silent") {
      const bio = document.createElement("div");
      bio.className = "timeline-bio";
      bio.classList.toggle("is-silent", biography.kind === "silent");
      const text = document.createElement("p");
      text.className = "timeline-bio-text";
      text.textContent = biography.text;
      bio.append(text);
      if (biography.credit) {
        const credit = document.createElement("p");
        credit.className = "timeline-bio-credit";
        credit.textContent = biography.credit;
        bio.append(credit);
      }
      row.append(bio);
    }
    return row;
  }
}
