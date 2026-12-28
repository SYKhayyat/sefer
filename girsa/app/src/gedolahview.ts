// The shelf's own list of commentary classes, and the shelves that keep one.
//
// Issue #44. The strip over the columns (`gedolah.ts`) keeps what is *open*,
// and that only works on a sefer where the reader can open the columns first.
// The other half is a list: the shelf's register of commentators on the sefer
// being read (`girsa_app::gedolah::available`), which a reader can tick before
// anything is open — and a list of every shelf that keeps a set, so one can be
// forgotten from anywhere.
//
// # It decides nothing
//
// Which classes the shelf offers here, what each is called, the shelves the
// sefer stands on and every kept profile arrive in `GedolahChoices`. What is
// left for the window is the tick box: which keys are ticked, that a tick on a
// class the shelf keeps already comes up ticked, and that *keep* sends the set
// back to `girsa_app::gedolah::choose`. Every refusal is Rust's.

import type { GedolahChoices, KeptClass, KeptProfile } from "./api.ts";
import { api } from "./api.ts";
import { about, button, choice, field, shut } from "./controls.ts";
import { undock } from "./dock.ts";
import { Latest } from "./latest.ts";
import { person } from "./names.ts";
import { fill, say } from "./say.ts";
import { sayTrouble } from "./trouble.ts";

/**
 * Which shelf the chooser should start on.
 *
 * The nearest shelf above this sefer that keeps something is the one whose set
 * applies here, so it is the one the reader came to change; where none does,
 * the sefer's own shelf. Only shelves this sefer stands on are candidates: a
 * set kept for Tanach is not a choice on a Gemara, and Rust would refuse it.
 * Where the sefer stands on no shelf, nothing is chosen.
 */
export function startShelf(view: GedolahChoices, profiles: KeptProfile[]): string | null {
  const kept = view.shelves.find((shelf) => keptKeys(profiles, shelf.key).length > 0);
  return kept?.key ?? view.shelves[0]?.key ?? null;
}

/**
 * The class keys a shelf keeps now, in the order its profile holds them.
 *
 * Empty for a shelf that keeps nothing — and that is a set of nothing to tick,
 * not a reason not to offer the list.
 */
export function keptKeys(profiles: KeptProfile[], shelf: string): string[] {
  const profile = profiles.find((one) => one.key === shelf);
  return profile ? profile.classes.map((one) => one.class) : [];
}

/** One box in the chooser's list. */
export interface Row {
  class: string;
  name: string;
  en_name: string | null;
  /** `false` for a class the shelf keeps that has no sefer on this one. */
  here: boolean;
  /** The heading he stands under; `absent` where `here` is false. */
  group: string;
}

/**
 * Every box the list draws for one shelf: the classes offered on this sefer,
 * then those the shelf keeps that have nothing on it.
 *
 * The second half is not decoration. A kept class is sent back on *keep*
 * whether or not it has a box, so one without a box could never be unticked
 * from here.
 */
export function rows(view: GedolahChoices, profiles: KeptProfile[], shelf: string): Row[] {
  const offered: Row[] = view.classes.map((one) => ({
    class: one.class,
    name: one.name,
    en_name: one.en_name,
    here: true,
    group: one.group,
  }));
  const absent = (profiles.find((one) => one.key === shelf)?.classes ?? [])
    .filter((kept) => !offered.some((row) => row.class === kept.class))
    .map((kept) => ({
      class: kept.class,
      name: kept.name,
      en_name: kept.en_name,
      here: false,
      group: "absent",
    }));
  return [...offered, ...absent];
}

/** The headings, in the order they are listed. */
const GROUPS = {
  targum: "gedolahGroupTargum",
  midrash: "gedolahGroupMidrash",
  mefarshim: "gedolahGroupMefarshim",
  halacha: "gedolahGroupHalacha",
  absent: "gedolahGroupAbsent",
} as const;

/** One heading and the boxes under it. */
export interface Group {
  group: keyof typeof GROUPS;
  rows: Row[];
}

/** The rows under their headings; a heading with nothing under it is left out.
 * The order within a heading is the order the rows came in. */
export function grouped(list: Row[]): Group[] {
  return (Object.keys(GROUPS) as (keyof typeof GROUPS)[])
    .map((group) => ({ group, rows: list.filter((row) => row.group === group) }))
    .filter((one) => one.rows.length > 0);
}

/** How a heading's own box stands over its rows: all ticked, none, or some. */
export function groupTick(ticked: Iterable<string>, keys: string[]): "all" | "none" | "some" {
  const on = new Set(ticked);
  const count = keys.filter((key) => on.has(key)).length;
  if (count === 0) return "none";
  return count === keys.length ? "all" : "some";
}

/** The names of one profile's classes, for the row that lists them. */
export function profileNames(classes: KeptClass[]): string[] {
  return classes.map((one) => person(one.name, one.en_name));
}

/**
 * What a ticked set becomes with one box changed.
 *
 * A new list rather than a set mutated in place: the caller is a `Set` the
 * chooser redraws from, and inserting into it while it is being read is how a
 * checkbox list ends up one tick behind its own boxes.
 */
export function toggled(ticked: Iterable<string>, key: string, on: boolean): string[] {
  const before = [...ticked];
  if (on) {
    return before.includes(key) ? before : [...before, key];
  }
  return before.filter((one) => one !== key);
}

/** What the chooser does, handed in so that this module knows nothing of the
 * window: reload the strip, and announce. */
export interface Doing {
  /** Something changed a kept set; redraw what is on screen. */
  changed: () => void | Promise<void>;
  /** A sentence for the reader. */
  announce: (said: string, trouble: boolean) => void;
}

export class GedolahChooser {
  readonly element: HTMLElement;
  private readonly note: HTMLElement;
  private readonly shelfBox: HTMLSelectElement;
  private readonly classesBox: HTMLElement;
  private readonly keepButton: HTMLButtonElement;
  private readonly profilesBox: HTMLElement;
  private readonly draws = new Latest();
  private view: GedolahChoices | null = null;
  private profiles: KeptProfile[] = [];
  private chosen = "";
  private ticked = new Set<string>();
  private doing: Doing | null = null;

  get isOpen(): boolean {
    return this.element.classList.contains("is-open");
  }

  constructor() {
    this.element = document.createElement("section");
    this.element.className = "gedolahview";

    const head = document.createElement("header");
    head.className = "gedolahview-head";
    const title = document.createElement("span");
    title.className = "gedolahview-title";
    title.textContent = say("gedolahChooser");
    head.append(title, shut(() => this.close()));

    this.note = document.createElement("p");
    this.note.className = "gedolahview-note";

    this.shelfBox = choice(say("gedolahShelf"), "gedolahview-shelf");
    this.shelfBox.addEventListener("change", () => {
      this.chosen = this.shelfBox.value;
      this.tickFromView();
    });

    this.classesBox = document.createElement("div");
    this.classesBox.className = "gedolahview-classes";

    this.keepButton = button(say("gedolahChooserKeep"), say("gedolahChooserKeepWhy"), () =>
      this.keep(),
    );
    this.keepButton.classList.add("gedolahview-keep");

    this.profilesBox = document.createElement("div");
    this.profilesBox.className = "gedolahview-profiles";

    this.element.append(
      head,
      this.note,
      about(say("gedolahChooserAbout")),
      this.shelfBox,
      this.classesBox,
      this.keepButton,
      this.profilesBox,
    );
  }

  onChanged(doing: Doing): void {
    this.doing = doing;
  }

  async open(): Promise<void> {
    this.element.classList.add("is-open");
    undock("gedolahview");
    await this.draw();
    this.shelfBox.focus();
  }

  close(): void {
    this.element.classList.remove("is-open");
    undock("gedolahview");
  }

  async toggle(): Promise<void> {
    if (this.isOpen) {
      this.close();
      return;
    }
    await this.open();
  }

  private async draw(): Promise<void> {
    const mine = this.draws.take();
    let view: GedolahChoices | null;
    let profiles: KeptProfile[];
    try {
      [view, profiles] = await Promise.all([api.mefarshimChoices(), api.mefarshimProfiles()]);
    } catch (e) {
      if (!mine.current()) return;
      this.view = null;
      this.classesBox.replaceChildren();
      this.profilesBox.replaceChildren();
      this.keepButton.disabled = true;
      sayTrouble(this.note, e, "keep_mefarshim");
      return;
    }
    if (!mine.current()) return;
    this.profiles = profiles;
    this.show(view);
  }

  private show(view: GedolahChoices | null): void {
    this.view = view;
    if (!view) {
      this.note.textContent = say("gedolahChooserNoBase");
      this.shelfBox.hidden = true;
      this.classesBox.replaceChildren();
      this.keepButton.disabled = true;
      this.showProfiles();
      return;
    }
    // The standing sentence is `about()`'s, below; this line is for trouble.
    this.note.textContent = "";
    this.shelfBox.hidden = view.shelves.length === 0;
    this.shelfBox.replaceChildren(
      ...view.shelves.map((shelf) => {
        const option = document.createElement("option");
        option.value = shelf.key;
        option.textContent = shelf.kept
          ? fill("gedolahShelfKept", { shelf: shelf.title })
          : shelf.title;
        return option;
      }),
    );
    // The shelf the reader was on stays where they left it; rows added by a
    // redraw do not move the box under them.
    const start = view.shelves.some((shelf) => shelf.key === this.chosen)
      ? this.chosen
      : (startShelf(view, this.profiles) ?? "");
    this.chosen = start;
    this.shelfBox.value = start;
    this.tickFromView();
    this.showProfiles();
  }

  /** Put ticks on the boxes from the profile of the shelf that is chosen. */
  private tickFromView(): void {
    const view = this.view;
    if (!view) {
      this.classesBox.replaceChildren();
      this.keepButton.disabled = true;
      return;
    }
    this.ticked = new Set(keptKeys(this.profiles, this.chosen));
    const list = rows(view, this.profiles, this.chosen);
    if (list.length === 0) {
      const none = document.createElement("p");
      none.className = "gedolahview-none";
      none.textContent = say("gedolahChooserNoClasses");
      this.classesBox.replaceChildren(none);
    } else {
      this.classesBox.replaceChildren(...grouped(list).map((group) => this.groupElement(group)));
    }
    this.settle();
  }

  /** One heading, its box for the whole group, and the boxes under it. */
  private groupElement(group: Group): HTMLElement {
    const out = document.createElement("div");
    out.className = "gedolahview-group";
    const keys = group.rows.map((one) => one.class);
    const said = say(GROUPS[group.group]);
    const whole = field(said);
    whole.type = "checkbox";
    const boxes: HTMLInputElement[] = [];
    const settleWhole = (): void => {
      const state = groupTick(this.ticked, keys);
      whole.checked = state === "all";
      whole.indeterminate = state === "some";
    };
    whole.addEventListener("change", () => {
      for (const box of boxes) {
        box.checked = whole.checked;
        this.ticked = new Set(toggled(this.ticked, box.value, whole.checked));
      }
      this.settle();
    });
    const head = document.createElement("label");
    head.className = "gedolahview-group-head";
    const title = document.createElement("span");
    title.textContent = said;
    head.append(whole, title);
    out.append(head);

    for (const one of group.rows) {
      const row = document.createElement("label");
      row.className = one.here ? "gedolahview-class" : "gedolahview-class is-absent";
      if (!one.here) row.title = say("gedolahAbsentWhy");
      const box = field(person(one.name, one.en_name));
      box.type = "checkbox";
      box.value = one.class;
      box.checked = this.ticked.has(one.class);
      box.addEventListener("change", () => {
        this.ticked = new Set(toggled(this.ticked, one.class, box.checked));
        settleWhole();
        this.settle();
      });
      boxes.push(box);
      const name = document.createElement("span");
      name.className = "gedolahview-class-name";
      name.textContent = person(one.name, one.en_name);
      row.append(box, name);
      out.append(row);
    }
    settleWhole();
    return out;
  }

  private settle(): void {
    this.keepButton.disabled = this.ticked.size === 0;
    this.keepButton.title =
      this.ticked.size === 0 ? say("gedolahChooserNothing") : say("gedolahChooserKeepWhy");
  }

  private showProfiles(): void {
    const profiles = this.profiles;
    const head = document.createElement("h3");
    head.className = "gedolahview-profiles-head";
    head.textContent = say("gedolahProfiles");
    if (profiles.length === 0) {
      const none = document.createElement("p");
      none.className = "gedolahview-none";
      none.textContent = say("gedolahProfilesNone");
      this.profilesBox.replaceChildren(head, none);
      return;
    }
    this.profilesBox.replaceChildren(
      head,
      ...profiles.map((profile) => {
        const row = document.createElement("div");
        row.className = "gedolahview-profile" + (profile.key === this.chosen ? " is-here" : "");
        const what = document.createElement("span");
        what.className = "gedolahview-profile-what";
        what.textContent = fill("gedolahProfileCount", { count: profile.classes.length });
        what.title = profileNames(profile.classes).join(" · ");
        const forget = button(say("gedolahForget"), say("gedolahForgetWhy"), () =>
          this.forget(profile.key, profile.title),
        );
        const name = document.createElement("span");
        name.className = "gedolahview-profile-name";
        name.textContent = profile.title;
        row.append(name, what, forget);
        return row;
      }),
    );
  }

  private say(said: string, trouble: boolean): void {
    this.doing?.announce(said, trouble);
  }

  private shelfTitle(key: string): string {
    return (
      this.view?.shelves.find((shelf) => shelf.key === key)?.title ??
      this.profiles.find((profile) => profile.key === key)?.title ??
      key
    );
  }

  private async keep(): Promise<void> {
    if (!this.chosen || this.ticked.size === 0) return;
    const keys = [...this.ticked];
    try {
      await api.chooseMefarshim(this.chosen, keys);
      this.say(fill("gedolahChooseChosen", { shelf: this.shelfTitle(this.chosen), count: keys.length }), false);
    } catch (e) {
      sayTrouble(this.note, e, "keep_mefarshim");
      return;
    }
    await this.doing?.changed();
    await this.draw();
  }

  private async forget(shelf: string, title: string): Promise<void> {
    try {
      await api.forgetMefarshim(shelf);
      this.say(fill("gedolahForgot", { shelf: title }), false);
    } catch (e) {
      sayTrouble(this.note, e, "keep_mefarshim");
      return;
    }
    this.chosen = "";
    await this.doing?.changed();
    await this.draw();
  }
}
