// The three lanes a daf has beside its own words (#50).
//
// AlHaTorah keeps textual variants (`שינויי נוסח`) apart from content notes
// (`מקורות וביאורים`), puts manuscripts and printings in the commentary
// chooser, and treats translations as a language lane the reader chooses and
// hides. This panel draws exactly that separation:
//
//   - variants: candidate readings with their witnesses, never applied;
//   - notes: your own writing on this place, a different lane;
//   - witnesses: a manuscript or printing as a class over anchored units;
//   - translations: languages added side by side, hidden and brought back.
//
// Nothing here decides what a variant says or whether a translation speaks:
// every answer comes from `girsa_app::lanes`, and this file only draws it.

import {
  api,
  type ApparatusLanes,
  type ApparatusLoaded,
  type ApparatusProvenance,
  type LanguageChoice,
  type TranslationClass,
  type TranslationRow,
  type TranslationSettings,
  type VariantLane,
  type WitnessAnswer,
  type WitnessClass,
  type WitnessesSeen,
} from "./api.ts";
import { about, button, field, shut } from "./controls.ts";
import { dock, undock, wideAs } from "./dock.ts";
import { Latest } from "./latest.ts";
import { fill, say } from "./say.ts";
import { sayTrouble } from "./trouble.ts";

type Tab = "variants" | "notes" | "witnesses" | "translations";

/** The facts of a provenance line, in the order a reader reads them. */
export function provenanceFacts(provenance: ApparatusProvenance): string[] {
  return [provenance.source, provenance.edition, provenance.license].filter(
    (fact): fact is string => typeof fact === "string" && fact.length > 0,
  );
}

/** What a witness kind is called on the page. */
export function witnessKindSaid(kind: "manuscript" | "printing"): string {
  return say(
    kind === "manuscript" ? "apparatusWitnessKindManuscript" : "apparatusWitnessKindPrinting",
  );
}

/** Whether the witness names in a variant lane could be checked. */
export function witnessNamesChecked(seen: WitnessesSeen): boolean {
  return seen.state === "checked";
}

/** The edition a beside answer was read from, or nothing when it has none. */
export function besideEdition(answer: ApparatusLoaded<TranslationRow[]>): string {
  return answer.state === "read" ? answer.version : "";
}

export class ApparatusView {
  readonly element: HTMLElement;
  private readonly list: HTMLElement;
  private readonly note: HTMLElement;
  private readonly tabs: HTMLElement;
  private tab: Tab = "variants";
  private slug: string | null = null;
  private at: string | null = null;
  private chosenWitness: string | null = null;
  private readonly draws = new Latest();

  get isOpen(): boolean {
    return this.element.classList.contains("is-open");
  }

  constructor() {
    this.element = document.createElement("section");
    this.element.className = "apparatus";
    this.element.setAttribute("aria-label", say("apparatusTitle"));

    const head = document.createElement("header");
    head.className = "apparatus-head";
    const title = document.createElement("span");
    title.className = "apparatus-title";
    title.textContent = say("apparatusTitle");
    this.note = document.createElement("span");
    this.note.className = "apparatus-note";
    head.append(title, this.note, shut(() => this.close()));

    this.tabs = document.createElement("nav");
    this.tabs.className = "apparatus-tabs";
    this.list = document.createElement("div");
    this.list.className = "apparatus-list";

    this.element.append(head, about(say("apparatusWhy")), this.tabs, this.list);
    this.drawTabs();
  }

  async toggle(slug: string, at: string | null): Promise<void> {
    if (this.isOpen) {
      this.close();
      return;
    }
    await this.show(slug, at);
  }

  async show(slug: string, at: string | null): Promise<void> {
    if (!at) return;
    this.slug = slug;
    this.at = at;
    this.element.classList.add("is-open");
    dock("apparatus", wideAs("--apparatus-wide"));
    this.drawTabs();
    await this.draw();
  }

  /** Follow the reading pane while this panel is open. */
  follow(slug: string, at: string | null): void {
    if (!this.isOpen || !at) return;
    if (this.slug === slug && this.at === at) return;
    this.slug = slug;
    this.at = at;
    void this.draw();
  }

  close(): void {
    this.element.classList.remove("is-open");
    undock("apparatus");
  }

  private drawTabs(): void {
    // The buttons are rebuilt on every tab switch, so a reader on the keyboard
    // would lose the tab they just pressed Enter on. Remember it and put focus
    // back on the same tab — now the selected one — after the redraw.
    const focused = document.activeElement;
    const which =
      focused instanceof HTMLElement && this.tabs.contains(focused)
        ? focused.dataset.tab ?? null
        : null;
    this.tabs.replaceChildren();
    const tabs: [Tab, string, string][] = [
      ["variants", say("apparatusVariants"), say("apparatusVariantsWhy")],
      ["notes", say("apparatusNotes"), say("apparatusNotesWhy")],
      ["witnesses", say("apparatusWitnesses"), say("apparatusWitnessesWhy")],
      ["translations", say("apparatusTranslations"), say("apparatusTranslationsWhy")],
    ];
    for (const [tab, label, why] of tabs) {
      const control = button(label, why, () => {
        if (this.tab === tab) return;
        this.tab = tab;
        this.drawTabs();
        void this.draw();
      });
      control.classList.add("apparatus-tab");
      control.classList.toggle("is-on", this.tab === tab);
      control.dataset.tab = tab;
      this.tabs.append(control);
    }
    if (!which) return;
    this.tabs
      .querySelector<HTMLButtonElement>(`[data-tab="${which}"]`)
      ?.focus({ preventScroll: true });
  }

  private async draw(): Promise<void> {
    const slug = this.slug;
    const at = this.at;
    if (!slug || !at) return;
    const tab = this.tab;
    this.note.textContent = at;
    try {
      if (tab === "variants" || tab === "notes") {
        await this.draws.attempt(
          () => api.lanesAt(slug, at),
          (lanes) => {
            if (tab === "variants") this.drawVariants(lanes.variants);
            else this.drawNotes(lanes);
            if (lanes.variants.state === "read") {
              this.note.textContent = fill("apparatusReadIn", {
                edition: lanes.variants.version,
              });
            }
          },
          (e) => this.failed(e),
        );
      } else if (tab === "witnesses") {
        const chosen = this.chosenWitness;
        await this.draws.attempt(
          async () => ({
            classes: await api.witnessesOn(slug),
            reading: chosen ? await api.inWitness(slug, chosen, at) : null,
          }),
          (answer) => this.drawWitnesses(answer.classes, answer.reading),
          (e) => this.failed(e),
        );
      } else {
        await this.draws.attempt(
          async () => ({
            choices: await api.languageChoices(),
            settings: await api.translationLanguages(),
            rows: await api.beside(slug, at),
            classes: await api.translationsOn(slug),
          }),
          (answer) =>
            this.drawTranslations(
              answer.choices,
              answer.settings,
              answer.rows,
              answer.classes,
            ),
          (e) => this.failed(e),
        );
      }
    } catch (e) {
      this.failed(e);
    }
  }

  private failed(e: unknown): void {
    this.list.replaceChildren();
    sayTrouble(this.note, e, "general");
  }

  private line(text: string, className: string): HTMLElement {
    const out = document.createElement("p");
    out.className = className;
    out.textContent = text;
    return out;
  }

  private row(...children: HTMLElement[]): HTMLElement {
    const out = document.createElement("div");
    out.className = "apparatus-row";
    out.append(...children);
    return out;
  }

  private provenanceText(provenance: ApparatusProvenance): string {
    return provenanceFacts(provenance).join(" · ");
  }

  private drawVariants(lane: VariantLane): void {
    this.list.replaceChildren();
    if (lane.state === "no_file") {
      this.list.append(this.line(say("apparatusNoVariants"), "apparatus-empty"));
      return;
    }
    if (lane.state === "unread") {
      this.list.append(
        this.line(fill("apparatusUnread", { why: lane.why }), "apparatus-empty"),
      );
      return;
    }
    if (lane.landed.length === 0 && lane.stale.length === 0) {
      this.list.append(this.line(say("apparatusNoVariants"), "apparatus-empty"));
    }
    for (const landed of lane.landed) {
      const v = landed.variant;
      const head = this.line(
        `${v.was} → ${v.reads}`,
        "apparatus-reading" + (landed.moved ? " is-moved" : ""),
      );
      const witnesses = this.line(v.witnesses.join(", "), "apparatus-who");
      const source = this.line(this.provenanceText(v.provenance), "apparatus-source");
      const row = this.row(head, witnesses, source);
      if (landed.moved) {
        row.append(this.line(say("apparatusMoved"), "apparatus-hint"));
      }
      this.list.append(row);
    }
    for (const v of lane.stale) {
      const row = this.row(
        this.line(say("apparatusStale"), "apparatus-stale"),
        this.line(`${v.was} → ${v.reads}`, "apparatus-reading"),
        this.line(v.witnesses.join(", "), "apparatus-who"),
        this.line(this.provenanceText(v.provenance), "apparatus-source"),
      );
      row.classList.add("is-stale");
      this.list.append(row);
    }
    if (lane.unheld.length > 0) {
      const names = lane.unheld.map((u) => `${u.witness} (${u.variant})`).join(", ");
      this.list.append(
        this.line(`${say("apparatusWitnessesUnheld")}: ${names}`, "apparatus-hint"),
      );
    }
    if (!witnessNamesChecked(lane.checked_against)) {
      this.list.append(
        this.line(say("apparatusWitnessesNotChecked"), "apparatus-hint"),
      );
    }
  }

  private drawNotes(lanes: ApparatusLanes): void {
    this.list.replaceChildren();
    if (lanes.notes.length === 0) {
      this.list.append(this.line(say("apparatusNoNotes"), "apparatus-empty"));
      return;
    }
    for (const note of lanes.notes) {
      this.list.append(
        this.row(
          this.line(note.title, "apparatus-reading"),
          this.line(note.note, "apparatus-source"),
        ),
      );
    }
  }

  private drawWitnesses(
    classes: ApparatusLoaded<WitnessClass[]>,
    reading: ApparatusLoaded<WitnessAnswer> | null,
  ): void {
    this.list.replaceChildren();
    if (classes.state === "unread") {
      this.list.append(
        this.line(fill("apparatusUnread", { why: classes.why }), "apparatus-empty"),
      );
      return;
    }
    if (classes.state === "no_file") {
      this.list.append(this.line(say("apparatusNoWitnesses"), "apparatus-empty"));
      return;
    }
    if (classes.held.length === 0) {
      this.list.append(this.line(say("apparatusNoWitnesses"), "apparatus-empty"));
      return;
    }
    const chooser = document.createElement("div");
    chooser.className = "apparatus-witnesses";
    for (const cls of classes.held) {
      const meta = [
        witnessKindSaid(cls.kind),
        cls.shelfmark ?? "",
        fill("apparatusWitnessUnits", { count: cls.units }),
      ].filter(Boolean);
      const choice = button(cls.name, meta.join(" · "), () => {
        this.chosenWitness = this.chosenWitness === cls.class ? null : cls.class;
        void this.draw();
      });
      choice.classList.add("apparatus-witness");
      choice.classList.toggle("is-on", this.chosenWitness === cls.class);
      chooser.append(choice);
    }
    this.list.append(chooser);

    if (!this.chosenWitness || !reading) {
      this.list.append(this.line(say("apparatusWitnessesChoose"), "apparatus-hint"));
      return;
    }
    if (reading.state === "unread") {
      this.list.append(
        this.line(fill("apparatusUnread", { why: reading.why }), "apparatus-empty"),
      );
      return;
    }
    if (reading.state === "no_file") {
      this.list.append(this.line(say("apparatusNoWitnesses"), "apparatus-empty"));
      return;
    }
    const answer = reading.held;
    if (answer.state === "no_such_witness") {
      this.list.append(this.line(say("apparatusNoWitnesses"), "apparatus-empty"));
      return;
    }
    if (answer.state === "silent") {
      this.list.append(
        this.line(`${answer.name}: ${say("apparatusWitnessesSilent")}`, "apparatus-hint"),
      );
      return;
    }
    for (const seen of answer.seen) {
      this.list.append(
        this.row(
          this.line(seen.text, "apparatus-reading"),
          this.line(`${seen.name} · ${witnessKindSaid(seen.kind)}`, "apparatus-who"),
          this.line(this.provenanceText(seen.provenance), "apparatus-source"),
        ),
      );
    }
  }

  private drawTranslations(
    choices: ApparatusLoaded<LanguageChoice[]>,
    settings: TranslationSettings,
    rows: ApparatusLoaded<TranslationRow[]>,
    classes: ApparatusLoaded<TranslationClass[]>,
  ): void {
    this.list.replaceChildren();

    const side = document.createElement("label");
    side.className = "apparatus-toggle";
    const sideBox = field(say("apparatusSideBySide"), { type: "checkbox" });
    sideBox.checked = settings.side_by_side;
    sideBox.addEventListener("change", () => {
      void this.change(() => api.setSideBySide(sideBox.checked));
    });
    side.append(sideBox, document.createTextNode(` ${say("apparatusSideBySide")}`));
    this.list.append(side);

    if (choices.state === "unread") {
      this.list.append(
        this.line(fill("apparatusUnread", { why: choices.why }), "apparatus-empty"),
      );
    } else if (choices.state === "no_file") {
      this.list.append(this.line(say("apparatusNoLanguage"), "apparatus-empty"));
    } else if (choices.held.length === 0) {
      this.list.append(this.line(say("apparatusNoLanguage"), "apparatus-empty"));
    } else {
      const languages = document.createElement("div");
      languages.className = "apparatus-languages";
      for (const choice of choices.held) {
        const row = document.createElement("div");
        row.className = "apparatus-language";
        const label = this.line(`${choice.name} (${choice.code})`, "apparatus-lang-name");
        row.append(label);
        const actions = document.createElement("div");
        actions.className = "apparatus-actions";
        if (!choice.chosen) {
          actions.append(
            button(say("apparatusAddLanguage"), choice.name, () => {
              void this.change(() => api.addLanguage(choice.code));
            }),
          );
        } else {
          actions.append(
            button(say("apparatusRemoveLanguage"), choice.name, () => {
              void this.change(() => api.removeLanguage(choice.code));
            }),
          );
          actions.append(
            choice.hidden
              ? button(say("apparatusUnhideLanguage"), choice.name, () => {
                  void this.change(() => api.unhideLanguage(choice.code));
                })
              : button(say("apparatusHideLanguage"), choice.name, () => {
                  void this.change(() => api.hideLanguage(choice.code));
                }),
          );
        }
        row.append(actions);
        languages.append(row);
      }
      this.list.append(languages);
    }

    if (classes.state === "read" && classes.held.length > 0) {
      this.list.append(this.line(say("apparatusTranslations"), "apparatus-heading"));
      for (const cls of classes.held) {
        const meta = [
          cls.language_name,
          fill("apparatusWitnessUnits", { count: cls.units }),
          cls.translator ? fill("apparatusTranslator", { who: cls.translator }) : "",
        ].filter(Boolean);
        this.list.append(
          this.row(
            this.line(cls.name, "apparatus-reading"),
            this.line(meta.join(" · "), "apparatus-source"),
          ),
        );
      }
    }

    if (rows.state === "unread") {
      this.list.append(
        this.line(fill("apparatusUnread", { why: rows.why }), "apparatus-empty"),
      );
      return;
    }
    if (rows.state === "no_file") {
      return;
    }
    if (rows.held.length === 0) {
      this.list.append(this.line(say("apparatusNoTranslations"), "apparatus-empty"));
      return;
    }
    for (const row of rows.held) {
      this.list.append(this.translationRow(row));
    }
  }

  private translationRow(row: TranslationRow): HTMLElement {
    if (row.state === "hidden") {
      return this.row(
        this.line(`${row.language}: ${say("apparatusHidden")}`, "apparatus-hint"),
      );
    }
    if (row.state === "beside_off") {
      return this.row(
        this.line(`${row.language}: ${say("apparatusBesideOff")}`, "apparatus-hint"),
      );
    }
    if (row.state === "unknown") {
      return this.row(
        this.line(`${row.language}: ${say("apparatusUnknownLanguage")}`, "apparatus-hint"),
      );
    }
    if (row.state === "silent") {
      return this.row(
        this.line(`${row.language_name}: ${say("apparatusSilent")}`, "apparatus-hint"),
      );
    }
    const holder = this.row(this.line(row.language_name, "apparatus-heading"));
    for (const said of row.said) {
      const meta = [
        said.title,
        said.translator ? fill("apparatusTranslator", { who: said.translator }) : "",
      ].filter(Boolean);
      holder.append(
        this.row(
          this.line(said.text, "apparatus-reading"),
          this.line(meta.join(" · "), "apparatus-who"),
          this.line(this.provenanceText(said.provenance), "apparatus-source"),
        ),
      );
    }
    return holder;
  }

  private async change(write: () => Promise<TranslationSettings>): Promise<void> {
    try {
      await write();
      await this.draw();
    } catch (e) {
      this.failed(e);
    }
  }
}
