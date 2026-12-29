// The line between the window and everything that decides anything.
//
// Every function here reaches one command in the shell — a remaining
// `#[tauri::command]`, or a service on the registry reached through
// `girsa_call` and named by the generated `svc` table. None of them work
// anything out: where a pane lands, which seforim may sit beside which, and
// what the nikud toggle takes off are all answered in Rust, where they are
// tested. See `app/src-tauri/src/lib.rs` and `app/src-tauri/src/services.rs`.
//
// # Running in a plain browser
//
// With no Tauri around — `npm run dev` opened in Chrome — the same calls read
// static JSON out of `public/dev/`, written by
// `cargo run -p girsa-app --example dev-fixtures`. That is how the Hebrew and
// the nikud get looked at on a second rendering engine without building an
// installer, which trap W9 in BUILDER.md asks for and a screenshot from one OS
// does not answer.

import type { Glyph } from "./glyphs.ts";
import { type Language } from "./names.ts";
import { svc, type ServiceRequest } from "./services.gen.ts";

export type PaneId = number;

/** Which corpus a sefer's text came from — `girsa_corpus::work::Source`. */
export type Source = "sefaria" | "otzaria" | "mine";

export interface Card {
  slug: string;
  he_title: string;
  en_title: string;
  categories: string[];
  author: string | null;
  era: string | null;
  source: Source;
  /** Whether this sefer is a scan (W25) — which of the two reading modes it
   * opens into, and a thing a shelf row should say. */
  scan: boolean;
  /** The proof badge for a scan the reader has marked a page of (I1), null
   * for a text work or an unmarked scan. */
  proof: ProofBook | null;
  /** The sefer's status column (A8): indexed, OCR partial, corrected. */
  status: BookStatus | null;
  /** Other forms of this sefer (A3): a twin work in another shape. */
  representations: RepresentationRow[];
}

/** One other form of the same sefer (A3) — `form` is `text` or `scan`. */
export interface RepresentationRow {
  slug: string;
  form: "text" | "scan";
  title: string;
}

/** One volume in a suggested series (A7). */
export interface SuggestedMember {
  slug: string;
  title: string;
  /** The part of the title after the series prefix. */
  volume: string;
  /** Where the sefer stands now. */
  shelf: string;
}

/** A series the catalogue's own punctuation suggests (A7). */
export interface SuggestedSeries {
  key: string;
  title: string;
  members: SuggestedMember[];
}

/**
 * One sefer that is open, for the switcher.
 *
 * Both names and no `title`: `names.ts` is the one place allowed to choose
 * between them, and a row that arrived already named would be a second rule.
 * Empty names mean the shelf does not have the sefer; the window prints the slug.
 */
export interface OpenSefer {
  slug: string;
  he_title: string;
  en_title: string;
  /** Whether it is the one being read right now. */
  here: boolean;
}

/** One shelf, and everything under it — see `girsa_app::taxonomy`. */
export interface Branch {
  key: string;
  title: string;
  /** Seforim standing on this shelf itself. */
  here: number;
  /** On it and everything under it. */
  count: number;
  /** The reader made this shelf. */
  mine: boolean;
  /** It is not where, or not what, it shipped as. */
  edited: boolean;
  children: Branch[];
  /** Not a shelf: the seforim standing on its parent, gathered so a level is all
   * folders or all seforim (W42). Carries its parent's key, so it must not be
   * renamed, pinned or dragged. */
  loose?: boolean;
}

/** What came of dropping files on the window. Both halves are reported. */
export interface Dropped {
  added: Card[];
  refused: Refusal[];
  /** Added files that look like a sefer already on the shelf (G10/A8). */
  duplicates: Duplicate[];
}

/** One added file that looks like an existing sefer. A warning, never a refusal. */
export interface Duplicate {
  file: string;
  existing: Card;
}

/** A file the window would not take, and why. */
export interface Refusal {
  file: string;
  why: string;
}

/** A stretch of words and how it is set — see `girsa_app::display::runs`. */
export interface Run {
  text: string;
  /** Absent means `plain`, which nearly every run is — it is left off the wire.
   * See `girsa_app::display::Run::style`. */
  style?: "plain" | "opening" | "quiet" | "break";
  /** These are the words that answered the search (W39). Beside the style and
   * not one of its values, because a hit inside a dibur hamatchil is both. */
  hit?: boolean;
  /** The place these words cite, where they are a citation in your own
   * writing (W19). Absent on every run of the corpus, which has a link layer
   * of its own — see `girsa_app::display::Run::cite`. */
  cite?: string;
}

/** One correction on a line, as the page shows it (spec.md §7, W20). */
export interface FixMark {
  id: string;
  /** A repair or a claim: a scanning error, or somebody's emendation. */
  kind: "ocr" | "girsa";
  was: string;
  now: string;
  who: string;
  /** Whether it is in the words on the page, or noted beside them. */
  applied: boolean;
  source?: string;
  note?: string;
}

export interface Line {
  id: string;
  /** `משנה א'` — the deepest level of the address, and only that. What contains
   * it is in `above`, said once. */
  address: string;
  /** `פרק ד'` — what contains this line, on the first line it contains and
   * absent on every other. See `girsa_app::view::only_when_it_changes`. */
  above?: string;
  /** What kind of line this is. `note`, `item`, `row` and `quote` come from a
   * .ksav of your own (W29) and are drawn as themselves rather than as prose.
   * Absent means `text`, which nearly every line is. */
  kind?: "heading" | "text" | "note" | "item" | "row" | "quote" | "page";
  runs: Run[];
  /** How many runs at the head of this line are the **siman's own title**
   * rather than the first words of the se'if — see
   * `girsa_app::display::opens_a_siman`, which holds the whole argument.
   *
   * Absent on every line but the first of a siman. The runs are all still in
   * `runs`, with nothing removed: these ones are drawn as a heading above the
   * rest, so every character offset a mark or a link was anchored against still
   * lands where it was written for. */
  opens?: number;
  /** The corrections on this line. Absent on nearly every line there is. */
  fixed?: FixMark[];
  /** What the line says on disk, where a correction changed it. */
  printed?: string;
}

/**
 * One line of a sefer's table of contents (A3).
 *
 * Built in Rust from the segments' own addresses — see `girsa_app::contents`,
 * which says why that is exact where scanning for headings is a guess.
 */
export interface TocEntry {
  /** The segment to open — the first one under this heading. */
  at: string;
  /** The address as a citation prints it: `סימן א'`, `דף ב.`. */
  address: string;
  /** What the sefer calls it, where it says. Absent is *the sefer does not
   * say*, never a guess. */
  title?: string;
  /** `0` for the outermost level, `1` for what stands inside it. */
  depth: number;
  /** Where this place begins, counted in segments from the start — what says
   * which entry the reader is inside without asking anything. */
  from: number;
}

/** A correction, and the line it landed on — redrawn, so the window replaces
 * one line rather than rebuilding the sefer under the reader. */
export interface Fixed {
  line: Line;
  /** `was → now`, or absent when a correction was taken back and there is no
   * such pair. Two words and an arrow read the same in either language; the
   * sentence around them is the window's. */
  said?: string;
}

/** One of your corrections, as the list shows it. */
export interface PatchRow {
  id: string;
  segment: string;
  work: string;
  /** The sefer, in the window's language (W41). */
  title: string;
  address: string;
  kind: "ocr" | "girsa";
  was: string;
  now: string;
  who: string;
  when: number;
  note?: string;
  source?: string;
}

/** How much of the correction layer is applied to what you read. */
export type Showing = "as_printed" | "fixed" | "fixed_with_variants";

/** One link on a line, with your repairs over it (spec.md §8.3, W23).
 *
 * Everything a repair UI has to show its work with: which end, what the corpus
 * said, how it was found, how much to believe it, and which of that was you. */
/** One kind of link, and what a reader is shown for it. */
export interface LinkKind {
  key: string;
  title: string;
}

export interface LinkRow {
  /** What names this edge in your layer — handed back to repair it. */
  edge: string;
  kind: string;
  /** What the corpus shipped, where your layer changed it. */
  was: string | null;
  outgoing: boolean;
  at: string;
  work: string;
  /** What kind of book speaks at the other end, from the work's taxonomy:
   * `mefarshim`, `targum`, `tanakh`, … `other` (D2, E3). */
  class: string;
  /** The far work is not on this shelf (E6, E4): shown with a badge, never
   * filtered out, and opening it would open nothing. */
  outside: boolean;
  /** The sefer at the other end, in the window's language (W41). */
  title: string;
  /** The first words at the other end (W37). Absent unless that sefer is already
   * open — the panel does not read forty seforim to decorate a list. */
  preview?: string;
  /** Empty when `gone`. */
  address: string;
  said: string;
  /** The place at the other end is one the corpus has since deleted. `said`
   * names the sefer alone, and `at` is a name nothing answers to. */
  gone: boolean;
  /** You pinned this link on words of this line and they are not in it. */
  lost: boolean;
  method: string;
  confidence: number;
  /**
   * Whether the corpus said which way this points: `declared`, `undeclared`,
   * or null. Undeclared means the arrow is the order of two CSV columns —
   * priced into confidence and shown to nobody until the audit said so.
   */
  direction: string | null;
  /** The label the corpus used, verbatim — blank for 40% of them. */
  label: string;
  confirmed: boolean;
  rejected: boolean;
  mine: boolean;
  /** Which words of the line this link is about (spec.md §8.4). */
  span: [number, number] | null;
  /** `pinned` — you said; `dibur` — the commentary says. */
  span_from: string | null;
  changed: string[];
  who: string | null;
  /** Whether it may be shown as a statement about the texts. */
  curated: boolean;
}

/**
 * One saved filter over the link graph (spec.md §8.5) — and what it keeps.
 *
 * The four fields after the title are the lens's whole definition, sent so the
 * button can say what it does: *"I also can't tell what the filters are."*
 * Every one of them is editable by the reader, so a sentence built from these
 * stays true and a sentence written about `הלכה` would not.
 */
export interface LensRow {
  key: string;
  title: string;
  /** The kinds it lets through. Empty is *any*. */
  types: string[];
  /** The eras of the sefer at the far end, as the catalogue codes them. */
  eras: string[];
  /** How strong a claim it has to be, 0.0–1.0. */
  at_least: number;
  /** Only links you drew, confirmed, or otherwise touched. */
  mine: boolean;
}

/** One of your own documents that cites a place — `girsa_desk::Citing`. */
export interface Citing {
  /** What you called it — a buffer's name, or the document's. */
  name: string;
  /** The refs in it that answer the question asked. */
  refs: string[];
  /** Where it is on disk, for a document the registry holds. */
  path?: string | null;
  /**
   * The registry knows about it and the file is not there — a stick that is
   * not plugged in, a folder that has not synced. **The cached refs are still
   * answered from**, and this says they are cached.
   */
  away: boolean;
}

/**
 * What your own writing says about a place, and what of it could not be asked —
 * `girsa_desk::Cited`. With anything in `unread`, an empty `by` is not *none of
 * your documents cite this place*.
 */
export interface Cited {
  /** The documents that cite the place. */
  by: Citing[];
  /** What is there and would not read: a buffer's name or the drawer's path,
   * and the refusal in the words it was made in. */
  unread: { what: string; why: string }[];
}

/** A citation found in prose by linkify — certain enough to become a link. */
export interface LinkedRef {
  /** Where it sits in the text, in characters. */
  from: number;
  to: number;
  /** The citation as it was written. */
  text: string;
  /** The ref it resolves to, exactly. */
  reference: string;
}

/** One work that cites this place (#45), as the links panel draws it. */
export interface CitingRow {
  work: string;
  /** The work's name in Hebrew. Both names travel so the window chooses which
   * to print, through `names.ts` (W41). */
  he_title: string;
  /** The work's name in English. */
  en_title: string;
  /** The citing links from this work, in the panel's own order. */
  links: LinkRow[];
}

export interface Links {
  links: LinkRow[];
  /** The works whose units cite this place (#45) — the reverse index.
   * Commentaries on it and claimed parallels are not citations and are left
   * out, and so is a link the reader rejected. */
  cited_by: CitingRow[];
  /** No companions cache, so the incoming half is missing — said, never
   * swallowed. */
  incoming_unknown: boolean;
  /** The cache exists and could not be used, so every row was gated instead:
   * the links are right and the panel is slow. A different repair from the one
   * above, which is why it is a different flag. */
  incoming_damaged: boolean;
  /**
   * The kinds of link, **labelled**, in the order they are offered.
   *
   * From `girsa_app::links::kinds`. `linksview.ts` used to hold the Hebrew in a
   * lookup table with a `?? kind` fallback, so a tenth edge type printed an
   * English slug into a Hebrew interface and nothing said so.
   */
  types: LinkKind[];
  /** Your lenses (spec.md §8.5): saved filters, not hardcoded lists. */
  lenses: LensRow[];
  lens: string | null;
  /** The commentary pinned first for this base sefer, if any (D4). The
   * server has already ordered `links` with it first. */
  pinned: string | null;
}

/** The parallels lane on one place (#47). The same rows as a link, because a
 * parallel is a claim of the same kind; the two flags say whether the incoming
 * half could be read. */
export interface Parallels {
  parallels: LinkRow[];
  incoming_unknown: boolean;
  incoming_damaged: boolean;
}

/** One side of a comparison (#47), as it stands today. */
export interface ComparedSide {
  /** The ref that was asked for. */
  asked: string;
  /** Where its words are today. */
  at: string;
  /** Whether `asked` was an older name for the place at `at`. */
  moved: boolean;
  work: string;
  title: string;
  address: string;
  /** Title and address, for a heading. */
  said: string;
  text: string;
}

/** Two places the graph says are parallel, side by side (#47). */
export interface ComparedRow {
  left: ComparedSide;
  right: ComparedSide;
  /** `by-hand`, `machine-found`, … — how the claim was made. */
  method: string;
  confidence: number;
  confirmed: boolean;
  /** Whether it may be shown as a statement about the texts. */
  curated: boolean;
  mine: boolean;
  /** The corpus's own label for the claim, where it had one. */
  label: string;
}

/** A sefer written out with your corrections in it (spec.md §7.4, W22). */
export interface Written {
  path: string;
  segments: number;
  corrections: number;
  stale: number;
  noted: number;
  /** The file's own name. */
  file: string;
  /** Which text went out — a **name**, not a sentence: `as-printed`, `fixed`,
   * `fixed-with-variants`. The shell used to compose the whole line in Hebrew
   * and work out the Hebrew agreement of the count itself, which is `say`'s
   * job and nobody else's. */
  showing: "as-printed" | "fixed" | "fixed-with-variants";
}

/** One candidate from the OCR queue (spec.md §7.3, W21). A question, not a
 * correction: it says which word, which word it looks like, how often each was
 * seen, and where to go and look. */
export interface SuspectRow {
  id: string;
  rare: string;
  common: string;
  rare_count: number;
  common_count: number;
  /** `ד/ר`, where the letters are a pair that look alike in print. */
  confusion: string | null;
  how: "letter" | "added" | "dropped" | "swapped";
  at: string | null;
  work: string | null;
  /** The sefer, in the window's language (W41). Absent when the candidate names
   * a sefer that is not on this shelf. */
  title: string | null;
  address: string | null;
}

/** One queue candidate placed on a page of a scan (I2's data). */
export interface PageSuspect {
  id: string;
  rare: string;
  common: string;
  rare_count: number;
  common_count: number;
  confusion: string | null;
  how: "letter" | "added" | "dropped" | "swapped";
  /** The page's segment id. */
  at: string;
  /** The word's index in the page's reading; `null` when the word is gone. */
  word: number | null;
  /** What the correction box would open with. */
  suggestion: string | null;
  /** `null` while it waits; `fixed` or `dismissed` once the reader said. */
  decided: "fixed" | "dismissed" | null;
  /** Whether the words around it agree with the proposal; `null` when the
   * batch job did not look. */
  context: boolean | null;
}

/** Where a candidate's word sits on the page, and what to put in the box. */
export interface Standing {
  at: string;
  from_char: number;
  to_char: number;
  printed: string;
  /** `null` on a pointed word — rebuilding nikud for different letters would
   * be inventing text, so the reader types it. */
  suggestion: string | null;
  /** Which page of a scan the candidate is on, when the sefer is a
   * photograph. Absent on a sefer whose words are in a file, where the
   * character span above is the place instead. */
  page?: number;
  /** Which word of that page's reading — what `scanFix` corrects by, because
   * ink survives a re-read and an offset does not. */
  word?: number;
}

/** One place a walk reached, and the link it got there by — `girsa_app::chaining::Hop`. */
export interface Hop {
  /** Index into `Chain.hops` of the hop this was reached from. Absent for a
   * step straight off the start, so a view can draw the tree. */
  parent?: number;
  depth: number;
  at: string;
  anchor: string;
  work: string;
  title: string;
  address: string;
  written?: string;
  era?: string;
  /** What the link claims after your repairs — `quotes`, `explains`, down to
   * `references`, which says only that two places are connected somehow. */
  edge_type: string;
  /** What the corpus called it, verbatim. Blank for three quarters of them. */
  label: string;
  confidence: number;
  mine: boolean;
  /** Every hop from the start to here asserts something. */
  transmission: boolean;
  /** The weakest claim on the chain to here — what the whole chain is worth. */
  weakest?: string;
  end: boolean;
  /** The corpus deleted this place (#45). `address` is empty and `at` is the
   * name the place had, which opens nothing. Absent when it is still there. */
  gone?: boolean;
}

/** What a walk would not follow. Part of the answer, not diagnostics. */
export interface LeftOut {
  undated: number;
  wrong_way: number;
  contemporary: number;
  over_budget: number;
  rejected: number;
  incoming_unknown: number;
  nothing: boolean;
}

export interface Chain {
  start: string;
  title: string;
  address: string;
  direction: "forward" | "back";
  hops: Hop[];
  chains: number;
  transmissions: number;
  left_out: LeftOut;
  works_read: number;
}

/** One side of a fork, or one witness to it. */
export interface Side {
  at: string;
  work: string;
  title: string;
  address: string;
  written?: string;
  era?: string;
  /** The corpus deleted this place (#45): no address, and `at` opens nothing. */
  gone?: boolean;
}

/** A witness to a fork, and how far down it is. */
export interface Seen extends Side {
  /** Hops to whichever reading is further. `1` is a sefer that quotes both. */
  steps: number;
}

export interface Fork {
  a: Side;
  b: Side;
  /** Nearest first. *Argued out on one page* and *both somewhere above a sefer
   * six hops down* are different claims, so the distance travels with each. */
  witnesses: Seen[];
  /** A link joins the two sides directly, so one is answering the other. */
  joined: boolean;
}

export interface Forked {
  start: string;
  title: string;
  address: string;
  forks: Fork[];
  left_out: LeftOut;
  works_read: number;
}

/** One highlight on a page of a scan, drawn from its ink. */
export interface ScanMark {
  id: string;
  /** Rectangles in fractions of the page, one per line of the highlight. */
  ink: WordBox[];
  /** The words the mark was made on, as the engine read them then. */
  was: string;
  /** The words under that ink **now** — different from `was` after the page has
   * been read again, and a reader is entitled to see that it changed. */
  says: string;
  label?: string;
  colour?: string;
  tags: string[];
}

export interface Text {
  work: Card;
  /** A stretch of the sefer, beginning at `from`. */
  lines: Line[];
  /** Where that stretch begins, counted in segments from the start. */
  from: number;
  /** The segment to stand on — where the reader was, or the sefer's first line.
   * Deliberately not `from`, which is half a window earlier. */
  at: string;
  /** How many segments the sefer has altogether. */
  total: number;
  has_nikud: boolean;
}

/**
 * How the corpus places one sefer against another — `girsa_app::shelf::Related`.
 *
 * Three, not a bool. `declared: boolean` was one flag over three different
 * claims, and Onkelos declares Bereshis as its base text, so opening Onkelos put
 * Bereshis in the list under the word `פירוש`.
 */
export type Related = "on" | "base" | "alongside";

export interface Companion {
  slug: string;
  he_title: string;
  en_title: string;
  /** `null` where only the edge count joins them. */
  stands: Related | null;
  links: number;
}

/** One mefaresh in the tick-list (W43). */
export interface Mefaresh {
  slug: string;
  he_title: string;
  en_title: string;
  chosen: boolean;
  /** The folder it stands in (W44). Absent for one drawn loose. */
  shelf?: string;
}

/** The tick-list, and which lines carry a marker given what is ticked. */
export interface Mefarshim {
  works: Mefaresh[];
  /** The mefarshim printed **on the page** with this sefer — Rashi and Tosfos on
   * a daf, Onkelos beside a Chumash, the Bartenura under a Mishnah. Offered as
   * one gesture, because they are the ones nobody has ever had to look up.
   * Empty on a sefer that has none of them, and then nothing is offered. */
  usual: Mefaresh[];
  /** Seforim that keep this one's order without commenting on it — the Shulchan
   * Arukh under the Tur, the Arukh HaShulchan under the Shulchan Arukh. Its own
   * list, drawn as its own group, and never folded into `works`: *a mefaresh on
   * this* and *a sefer that follows this* are different claims and the reader is
   * the one who knows which they wanted. Ticked and marked exactly like a
   * mefaresh; only the heading differs. Empty for most seforim. */
  alongside: Mefaresh[];
  /** Rishonim, acharonim, and the authors with more than one sefer among them
   * (W44). Empty when there is nothing worth grouping. Over `works` only —
   * `alongside` is drawn flat. */
  folders: Branch[];
  marked: Record<string, number>;
  /** How many stored links touch each line, when the reader turned margin link
   * counts on (E2); empty otherwise. */
  link_counts?: Record<string, number>;
  /** How many lines of this sefer anybody comments on, so *you have ticked
   * nobody* never reads as *nobody wrote*. */
  touched: number;
  /**
   * The list behind the door, woven in Rust: headings and seforim, in reading
   * order, each sefer once (W44).
   *
   * The four arrays above are what it is woven **from**, and they stay because
   * the picker and the tick-list each want a different one. What used to be
   * here was the weave — `mefarshim.ts`'s `choices`, `following` and `listed`,
   * 277 lines deciding four sections, three Hebrew headings and an ordering
   * rule, beside a Rust module with twenty-five tests about this same list.
   */
  listed: Listed[];
  /** Slugs of rows that look like one sefer drawn twice — a label, not a merge. */
  twice: string[];
  /** Why the list is empty, when it is empty because the link graph has never
   * been walked here. `null` when there is a cache and it holds nothing —
   * which is a different statement, and used to be the same silence. */
  unbuilt: string | null;
}

/**
 * One row of the mefarshim list: a sefer you can open, tick, or both.
 *
 * Not `Choice` — that name was already taken by the chip-option interface
 * below, and TypeScript merges two interfaces with one name into a single
 * type with **every** field of both. Nothing errored; `tickable` and `sigil`
 * quietly became optional lies about two different wire shapes, and the wire
 * test, which keys by name and keeps the last declaration, could not see it.
 */
export interface MefarshimChoice {
  slug: string;
  he_title: string;
  en_title: string;
  /** Which corpus this sefer's text came from, so two copies of one sefer can
   * be told apart. See `sameSeferTwice` in `mefarshim.ts`. */
  source: Source;
  /**
   * How the corpus places this sefer against the one you are reading.
   *
   * A **name**, and what to call it is `say.ts`'s. There were `said` and `why`
   * fields beside this one carrying the words themselves — a Hebrew label and
   * an English hover sentence, composed in Rust — so an English window drew
   * `פירוש` on every declared commentary and a Hebrew window put *the corpus
   * declares this a commentary on what you are reading* behind its hover.
   */
  stands: Related | null;
  /** How many edges join the two, where that is all there is. */
  links: number;
  /**
   * Whether ticking it could mark a line — whether the graph has it commenting
   * somewhere in this sefer.
   *
   * **Not the same question as `declared`.** A tick-box that can never mark
   * anything is worse than no box.
   */
  tickable: boolean;
  chosen: boolean;
  /** The folder it stands in (W44). Absent for one drawn above the folders. */
  shelf: string | null;
}

/** A heading, or a sefer — one row of the list behind the door. */
export type Listed =
  | { kind: "folder"; title: string; depth: number; count: number }
  | { kind: "sefer"; choice: MefarshimChoice };

/** One mefaresh's words on one line. */
export interface Said {
  work: string;
  he_title: string;
  en_title: string;
  address: string;
  lines: Line[];
}

export interface Comments {
  said: Said[];
  /** Somebody commented here that you have not ticked. */
  others: boolean;
}

/** One shortcut, as the settings panel shows it (B13). */
export interface Shortcut {
  id: string;
  he: string;
  en: string;
  /** What it answers to now — the reader's binding, or the shipped default. */
  bound: string | null;
  /** What it shipped bound to, so *reset* has something to reset to. */
  shipped: string;
}

/**
 * How a mekor is printed when you copy one (spec.md §5).
 *
 * **Two spellings, and both are right.** `girsa_cite::CiteStyle` derives
 * `serde(rename_all = "snake_case")`, so what Rust *sends* is `hebrew_full`;
 * `CiteStyle::name()` returns `hebrew-full`, and that is what
 * `setCiteStyle` *takes*. The two live in a pinned sibling crate and this
 * declares both rather than pretending one of them away — the field was
 * `cite: string`, which is how the asymmetry went eleven months unremarked.
 */
/**
 * Which palette the window draws in — `girsa_app::session::Theme`.
 *
 * Named here rather than spelled out at each site, which it was: twice in this
 * file and again as a list of three in `settingsview.ts`. Three copies of a
 * closed set is two that can fall behind, and this one has a toolbar control and
 * a settings row that have to agree about what `בהיר` means.
 */
export type Theme = "system" | "light" | "dark";

/** The paper tint (C3) — `theme` follows the reader's theme. */
export type Paper = "theme" | "light" | "sepia" | "night";

/** How strong the palette is (K1). `normal` is the shipped look. */
export type Contrast = "normal" | "high";

export type CiteStyle = "hebrew_full" | "hebrew_short" | "english";

/** The spelling the setter takes. See [`CiteStyle`]. */
export type CiteStyleName = "hebrew-full" | "hebrew-short" | "english";

/** The whole settings surface, in one call (B13). */
export interface Settings {
  pointing: Pointing;
  shemos: Shemos;
  /** The hour the daf turns over, 0–23. An approximation, not a tzeis. */
  day_turns_at: number;
  text_size: number;
  /** The mefarshim, sized on their own. */
  mefarshim_size: number;
  /** Which language the **seforim** are named in. */
  language: Language;
  /** And which language the **window** speaks. Two settings, two commands. */
  interface: Language;
  cite: CiteStyle;
  showing: Showing;
  theme: Theme;
  paper: Paper;
  hebrew_font: string;
  latin_font: string;
  /** In hundredths of a line, so a session compares equal after a round trip. */
  line_height: number;
  /** In characters. Zero is *no limit*, which is a real answer. */
  column_ch: number;
  /** Whether the reading ruler is drawn (C8). */
  ruler: boolean;
  /** Whether the margin prints line addresses. Off by default. */
  show_addresses: boolean;
  /** Normal or high contrast (K1). */
  contrast: Contrast;
  /** Stop animations and smooth scrolling (K1). */
  still: boolean;
  /** Optional link-count glyphs in the margin (E2). */
  show_link_counts: boolean;
  /**
   * The narrowest and widest a pane may be, in tenths of a per cent.
   *
   * From `girsa_app::workspace`, which is where the rule is. `layout.ts` used
   * to hold its own — `Math.min(85, Math.max(15, share))` — and Rust held a
   * different one, so what a drag allowed and what a session file could hold
   * were two answers.
   */
  share_bounds: [number, number];
  shortcuts: Shortcut[];
  /** Families we can name. A webview cannot list what is installed, so the field
   * takes any text and this is a convenience. */
  fonts: string[];
}

export type Place =
  | { kind: "at"; ids: string[] }
  | { kind: "no_place" }
  | { kind: "unrelated" };

export type Relation =
  | { declared: { follower_is_commentary: boolean } }
  | "linked"
  | "unrelated";

export interface Move {
  pane: PaneId;
  place: Place;
  relation: Relation;
  /** For a pane holding a scan, the page to turn to (W25). Counted in Rust,
   * because a page number worked out here from a segment id would be the
   * window deriving an address from an ordinal. */
  page?: number;
}

export type Layout =
  | { kind: "leaf"; pane: PaneId }
  | {
      kind: "split";
      axis: "vertical" | "horizontal";
      ratio: number;
      first: Layout;
      second: Layout;
    };

export interface Pane {
  id: PaneId;
  slug: string;
  at?: string;
  follows?: PaneId;
}

export interface Tab {
  layout: Layout;
  panes: Pane[];
  focused: PaneId;
  /** What this tab was opened with, when it opened with the mefarshim kept
   * for a shelf (#44) — `girsa_app::workspace::Gedolah`. The window does not
   * read it: how each class stands is `AppState.gedolah`, worked out in Rust. */
  gedolah?: {
    base: PaneId;
    shelf: string;
    classes: { key: string; name: string; en_name?: string; works: string[] }[];
  };
}

export interface Workspace {
  tabs: Tab[];
  active: number;
}

/** What one Ctrl+C put down, and where it points (spec.md §10.2, W15). */
export interface Copied {
  /** The citation as printed, so the confirmation names the place. */
  display: string;
  /** The ref the document will store — not the printed string. */
  reference: string;
  lines: number;
  put: { plain: boolean; html: boolean; packet: boolean; trouble: string | null };
}

/** Whether Ksav is there (spec.md §10.6). Asked of it, not assumed.
 *
 *  Declared in `presence.ts`, beside the three sentences that describe the three
 *  states, and re-exported here so the bridge stays the one import for callers.
 *  Two declarations of one type is the shape of every bug this project's rules
 *  are written to prevent. */
import type { Presence } from "./presence.ts";
import { say } from "./say.ts";
export type { Presence };

/**
 * Where something asked Girsa to open — over the loopback, or a `girsa://`
 * link clicked in a document. The ref is turned into a segment id in Rust,
 * because which segments an address names is a question about the corpus.
 *
 * **Called `Asked` and not `Landing`** because `Landing` is also what a
 * citation search comes back as, 725 lines below, and TypeScript merges two
 * interfaces of one name rather than refusing them. So `Landing` was silently
 * the union of both — `ref`, `slug`, `id`, `said`, `places`, `near` — and
 * every use of it type-checked against fields the other one sends.
 */
/**
 * One passage on a source sheet (#63).
 *
 * `reference` is canonical and can be followed again; `words` is the passage as
 * printed, corrections and all, because the sheet is read and not cited.
 *
 * Named `SourceSheet` and not `Sheet` because `Sheet` is already the printable
 * run of one sefer above: paper and a parenthesised list are two different
 * things with the same English word, and two interfaces sharing one name would
 * have been a type error rather than a subtle bug, which is the good version.
 */
export interface SourceSheetEntry {
  reference: string;
  slug: string;
  title: string;
  words: string;
}

/** A reference that could not be put on the sheet, and the sentence saying why. */
export interface SourceSheetUnread {
  reference: string;
  why: string;
}

/**
 * What `sheet_open` answers: what could be assembled, and what could not.
 *
 * Both lists, always — a sheet that left out the references it could not find
 * would read as *these are the passages you asked for* and be one short.
 */
export interface SourceSheet {
  entries: SourceSheetEntry[];
  unread: SourceSheetUnread[];
}

export interface Asked {
  ref: string;
  slug: string;
  id: string;
  /** The characters a link's `m=` words are on the drawn page, when it named
   *  words the landed segment says. The pane's own offsets, the same coordinate
   *  `goToWords` takes. Absent is no mark. */
  mark?: { from: number; to: number };
  /** Which door a `girsa://open` link's `mode=` asked for. `beside` is a pane
   *  next to the focused one (`openFound`'s `here`), `fresh` its own tab.
   *  Absent is the default: the current tab. */
  mode?: "tab" | "beside" | "fresh";
}

/** A buffer: what you are writing, and the `.ksav` file it lives in. */
export interface Writing {
  name: string;
  text: string;
  path: string;
}

/**
 * How much of the pointing is drawn — `girsa_app::session::Pointing`.
 *
 * Three, and the middle one is what the reader asked for: *"there is no way to
 * have nikud and no trup."*
 */
export type Pointing = "full" | "nikud" | "plain";

/**
 * How the shemos are written — `girsa_app::shemos::Shemos`.
 *
 * > *"i would like if you could add a feature that every יהוה or אל or אלהים
 * > or anything like that could optionally not be written as a shem hashem."*
 *
 * A page with a shem on it may not be thrown away. `changed` writes each one
 * with a letter swapped — `יקוק`, `אלקים` — which is what every sefer does and
 * which, being one letter for one letter, leaves every mark, link and search
 * hit on the page exactly where it was drawn.
 */
export type Shemos = "as-written" | "changed";

/** A sefer's own look override (K2) — `girsa_app::book_looks::BookLook`.
 * Absent fields fall back to the window's global look. */
export interface BookLook {
  paper: "light" | "sepia" | "night" | null;
  column_ch: number | null;
}

/** A sefer's status in the library list (A8) — `girsa_app::view::BookStatus`. */
export interface BookStatus {
  /** The search index can see its words: a text work with an index built, or
   * a scan whose pages have all been read. */
  indexed: boolean;
  /** A scan with some pages read and some not. */
  ocr_partial: boolean;
  /** The reader has at least one correction on this work. */
  corrected: boolean;
}

/** How much of a scan the reader has proofed (I1) — `girsa_app::view::ProofBook`. */
export interface ProofBook {
  pages: number;
  checked: number;
  read: number;
  proofed: number;
  percent: number;
}

/** One page's proof level and the book's aggregate — `ProofPage`. */
export interface ProofPage {
  page: number;
  /** 0 unchecked, 1 checked, 2 read against the image. */
  level: number;
  book: ProofBook;
}

/** One date on both calendars (H3) — `girsa_app::dates::DateAnswer`. */
export interface DateAnswer {
  civil: { year: number; month: number; day: number };
  hebrew: { year: number; month: number; day: number };
  hebrew_said: string;
  civil_said: string;
  weekday: string;
}

/** One lifecycle date — `girsa_app::dates::LifeLine`. */
export interface LifeLine {
  key: string;
  answer: DateAnswer;
  note: string | null;
}

/** A lifecycle question and its answers — `girsa_app::dates::LifeAnswer`. */
export interface LifeAnswer {
  kind: string;
  input: DateAnswer;
  lines: LifeLine[];
}

/** What an update check found — `girsa_app::newer::Newer`. */
export interface Newer {
  /** What is running. */
  running: string;
  /** What the latest release is called, when one could be read. */
  latest: string | null;
  /** Where to get it. */
  at: string | null;
  newer: boolean;
}

/** One installed plugin, as `girsa_plugin::Installed` lists it. */
export interface InstalledPlugin {
  manifest: {
    schemaVersion: number;
    id: string;
    name: string;
    version: string;
    minAppVersion: string;
    description: string;
    author: string | null;
    permissions: {
      commands: string[];
      storage: boolean;
      network: string[];
    };
    contributes: {
      toolTab: { title: string; entry: string } | null;
      commands: {
        name: string;
        title: string;
        description: string;
        handler: string | null;
        module?: string | null;
      }[];
    };
  };
  enabled: boolean;
}

/** One release in the store catalogue (`girsa_plugin::store::Release`). */
export interface StoreRelease {
  version: string;
  minAppVersion: string;
  url: string;
  sha256?: string | null;
  published: string | null;
  downloads: number;
  rating: { average: number; count: number };
}

/** What one run of a plugin command returned (`girsa_plugin::RunOutcome`). */
export interface PluginRunOutcome {
  /** The handler's return value; 0 is success. */
  status: number;
  /** What the command emitted or logged. */
  output: string;
}

/** One plugin in the store catalogue. */
export interface StorePlugin {
  id: string;
  name: string;
  description: string;
  author: string | null;
  releases: StoreRelease[];
  /** The newest release this build can install, chosen in Rust by
   * `girsa_plugin::store::compatible_release`. `null` when none fits. */
  compatible: StoreRelease | null;
}

/** The whole catalogue, when the store button answered. */
export interface StoreIndex {
  schemaVersion: number;
  plugins: StorePlugin[];
}

/** One daf's pair of amudim in the contents, each pointing at its entry. */
export interface TocDaf {
  daf: string;
  a: TocEntry | null;
  b: TocEntry | null;
}

/** The contents and their amud grid, as one answer. */
export interface Contents {
  entries: TocEntry[];
  daf: TocDaf[];
}

/** What the store button returns: this Girsa's version and the plugins. */
export interface PluginStore {
  running: string;
  plugins: StorePlugin[];
}

/** One step marker the shelf build wrote (`girsa_app::library::Marker`). */
export interface LibraryMarker {
  at: string;
  /** Which library the step was done for, as the tool names it. */
  library: string | null;
  /** The logical content hash of that library, when the marker names one. */
  content: string | null;
}

/** One long step of the shelf build: what finished and what began. */
export interface LibraryStep {
  step: string;
  done: LibraryMarker | null;
  begun: LibraryMarker | null;
}

/** Where the shelf stands between two libraries (#21). */
export interface LibraryStanding {
  between: boolean;
  steps: LibraryStep[];
  /** The library that stands, when a record beside the shelf names it. */
  library?: { archive: string | null; content: string | null };
}

/** What a refresh did, as the window is told (`girsa_app::library::Refreshed`). */
export interface LibraryRefreshed {
  ok: boolean;
  code: number | null;
  /** The library was already the newest release; nothing was fetched. */
  current: boolean;
  /** The last lines the shelf tool printed, for the details hover. */
  said: string;
}

/** A saved report, and the version written at its head (G11, I4). */
export interface SavedReport {
  path: string;
  version: string;
}

/** A named arrangement — `girsa_app::session::Session::desks`. */
export interface DeskRow {
  name: string;
  /** How many tabs it holds, and how many distinct seforim across them. */
  tabs: number;
  seforim: number;
  /** Whether this is the one the reader is sitting at. */
  here: boolean;
}

/** One end of a link, quoted — `link_words`. */
export interface Words {
  at: string;
  /** The opening words, for the row as it stands. */
  opening: string;
  /** The whole line, for the row opened out. */
  said: string;
  address: string;
}

/** A printable run of a sefer, with what has to be on the page beside it. */
export interface Sheet {
  /** The sefer, the edition and the terms — spec.md §13, on paper. */
  title: string[];
  /** Where the sheet starts and where it ends, printed the reader's way. */
  address: string;
  to_address: string;
  lines: Line[];
}

/**
 * One place in a sefer that a find found — `girsa_app::inside::Found`.
 *
 * Not `Found` — the search results below had that name, and two interfaces
 * with one name merge silently in TypeScript.
 */
export interface FoundHere {
  id: string;
  /** Which line of the sefer, so the pane can go there without asking again. */
  at: number;
  address: string;
  /** Where the match is in the **drawn** text, in characters — the coordinate
   * the pane highlights in. */
  from: number;
  to: number;
}

/**
 * Where one word stands in one sefer (#48) — the page's half of a concordance.
 *
 * The same places a find hands back, found a different way: whole words, by
 * the index's own tokenizer, so `אמר` is not marked inside `ויאמר`.
 */
export interface SaidHere {
  /** The form that was looked for: pointing off, the final letter folded. */
  indexed: string;
  /** Every one of them: these are the marks on a page, and they are not cut. */
  places: FoundHere[];
  total: number;
}

/** One place a word is said, as a row of a concordance — `view::SaidRow`. */
export interface SaidPlace extends At {
  /** The line around the word, the word in a run of its own. */
  runs: Run[];
}

/**
 * A word, and every place the shelf says it (#48) — `view::ConcordanceRow`.
 *
 * `total` and `seforim` are about **every** place; `places` is one stretch of
 * them, in reading order. The engine bounds the stretch and never the count.
 */
export interface Concordance {
  /** The word as it was asked. */
  form: string;
  /** The word the index was asked about. */
  indexed: string;
  /** Whether those are one word — Rust's answer, not a comparison made here. */
  as_typed: boolean;
  total: number;
  seforim: number;
  /** How many places, in reading order, come before the first one here. */
  from: number;
  /** Where the stretch after this one starts; `null` at the end. Rust's
   * answer, so the window never works out an offset of its own. */
  next: number | null;
  places: SaidPlace[];
}

/** What a find inside one sefer found, with the row of options it ran under. */
export interface Inside {
  places: FoundHere[];
  /** How many there are, which is not `places.length` once the list was cut. */
  total: number;
  /** The chip row, so the bar draws what the engine will do rather than what it
   * last drew. The same chips the search panel has, on a set of their own. */
  chips: Chip[];
  /** A refusal, in the engine's own words. */
  refused: string | null;
}

/** One limud of one day — `girsa_app::luach::Limud`. */
export interface Limud {
  /** `daf-yomi`, and room for the others. */
  key: string;
  /** What the limud is called. */
  said: string;
  /** The place, said — `ברכות ב'`. */
  place: string;
  slug: string;
  /** The address inside the sefer, absent where this shelf does not address
   * that masechta by daf — Shekalim, Kinnim, Middos. */
  address: string | null;
  /** The ref to open, so the daf takes the same road a citation takes. */
  reference: string;
  cycle: number;
  day: number;
  of: number;
  /** Whether the sefer is on this shelf. */
  here: boolean;
}

/** One part of the coming Shabbat's reading — `girsa_app::parasha::WeeklyPart`. */
export interface WeeklyPart {
  /** `בראשית`, or the first of a joined pair. */
  said: string;
  en: string;
  /** The Chumash: `בראשית`, and the slug the corpus names it by. */
  sefer: string;
  sefer_en: string;
  sefer_slug: string;
  chapter: number;
  verse: number;
  /** `girsa:genesis/1:1`, filled in by the shell when the Chumash is here. */
  reference: string;
  here: boolean;
}

/** The coming Shabbat and what is read on it — `girsa_app::parasha::Weekly`. */
export interface Weekly {
  civil: { year: number; month: number; day: number };
  /** The Shabbat's Hebrew date, said — `כ״ז אב תשפ״ו`. */
  hebrew: string;
  weekday: string;
  parts: WeeklyPart[];
}

/**
 * What day it is, and what is being learned on it — `girsa_app::luach::Luach`.
 *
 * `tomorrow` is not padding: the daf turns over at nightfall and this turns it
 * over at midnight, so the daf a person is sitting down to *tonight* is the one
 * under `tomorrow` for a few hours every evening. Offering it is honest;
 * guessing at nightfall from a timezone is not.
 */
export interface Luach {
  civil: { year: number; month: number; day: number };
  /** The Hebrew date, said — `כ״ז אב תשפ״ו`. */
  hebrew: string;
  /** The day of the week, said — `יום שלישי`. */
  weekday: string;
  today: Limud[];
  tomorrow: Limud[];
  /** The coming Shabbat's parasha, when this shelf can name one (H4). */
  weekly: Weekly | null;
}

/** One entry in a shelf's dictionary — `girsa_corpus::dictionary::Entry`. */
export interface DictionaryEntry {
  /** The headword as the file writes it. */
  headword: string;
  /** The gloss under it for Aramaic, the expansion for rashei tevot. */
  meaning: string;
  /** Where these words came from. */
  source: string;
  /** The edition of the file they were read out of. */
  version: string;
}

/**
 * What a shelf's dictionary says of one word —
 * `girsa_corpus::dictionary::Answer`.
 *
 * Four states, because *no file*, *the file was refused*, *the file was read
 * and does not say this word* and *the file says this* are four different
 * things to tell a reader, and none of the nothings is an empty meaning.
 */
export type DictionaryAnswer =
  | { state: "no_file" }
  | { state: "unread"; why: string }
  | { state: "silent"; version: string; entries: number; headwords: number }
  | { state: "told"; version: string; entries: DictionaryEntry[] };

/** The two dictionaries the shelf answers from (#22 items 1–2, G8). */
export type DictionaryKind = "aramaic" | "acronyms";

/** A dictionary lookup as the window receives it. */
export interface DictionaryLookup {
  kind: DictionaryKind;
  word: string;
  /** The normalized key the lookup was joined by. */
  key: string;
  answer: DictionaryAnswer;
}

/** One measure the shiurim converter knows — `girsa_app::measure::Named` (G7). */
export interface MeasureUnit {
  key: string;
  /** The measure as a sefer prints it: `אמה`, `רביעית`. */
  hebrew: string;
  kind: "length" | "volume";
}

/** One converted amount, in one unit — `girsa_app::measure::Reading`. */
export interface MeasureReading {
  unit: string;
  hebrew: string;
  amount: number;
}

/** One quantity under one published reading — `girsa_app::measure::Conversion`. */
export interface MeasureConversion {
  value: number;
  from: string;
  from_hebrew: string;
  kind: "length" | "volume";
  opinion: "naeh" | "chazon-ish";
  /** The reader's name for the reading: `R. Chaim Naeh`, `Chazon Ish`. */
  called: string;
  /** The published source the anchors come from. */
  source: string;
  /** The one unit asked for, absent when the answer lists the whole kind. */
  to?: string;
  converted: MeasureReading[];
}

/** One conversion under both readings, with the limit said on the answer (G7). */
export interface MeasureAnswer {
  /** Published conversions, not a pesak — worded once in Rust. */
  caveat: string;
  /** Both readings, R. Chaim Naeh first. */
  readings: MeasureConversion[];
}

/** How one commentator stands in the tab being read —
 * `girsa_app::workspace::Standing`. `absent` is *he has nothing on this
 * sefer*, which is said and not left out. */
export type ColumnStanding = "open" | "shut" | "absent";

/** A shelf the sefer being read stands on — somewhere its mefarshim could be
 * kept for. */
export interface GedolahShelf {
  key: string;
  title: string;
  /** Whether any are kept for it now. */
  kept: boolean;
}

/** One commentator beside the sefer being read. */
export interface GedolahClass {
  class: string;
  name: string;
  en_name: string | null;
  /** His seforim on this sefer; none where he is `absent`. */
  works: string[];
  standing: ColumnStanding;
  /** Whether he is one of those the tab was opened with. */
  kept: boolean;
}

/** A base text and the mefarshim beside it, and where they could be kept
 * (#44). Everything in it is decided in `girsa_app::gedolah`; `gedolah.ts`
 * draws it. */
export interface GedolahView {
  base: PaneId;
  /** The shelf this tab was opened from; `null` for columns nobody has kept. */
  kept: GedolahShelf | null;
  classes: GedolahClass[];
  /** Mefarshim open here that the catalogue names no author for, by slug. */
  unnamed: string[];
  /** The shelves the base stands on, nearest first. */
  shelves: GedolahShelf[];
  /** How many commentators keeping would keep; nought is nothing to keep. */
  keeps: number;
}

/** One class the shelf's own list offers beside the sefer being read (#44) —
 * what the chooser draws as a tick. `girsa_app::view::GedolahChoice`. */
export interface GedolahChoice {
  class: string;
  name: string;
  en_name: string | null;
  /** His seforim on this base, by slug, in printed order. */
  works: string[];
  /** The group he is listed under — `girsa_app::gedolah::group_of`. */
  group: string;
}

/** One commentator kept for a shelf, as `girsa_app::gedolah::Kept` writes him. */
export interface KeptClass {
  class: string;
  name: string;
  en_name: string | null;
}

/** A shelf that keeps classes, with its title and what it keeps —
 * `girsa_app::gedolah::KeptProfile`. */
export interface KeptProfile {
  key: string;
  title: string;
  classes: KeptClass[];
}

/** What the chooser draws: the classes the shelf offers on the sefer being
 * read, and the shelves it stands on (#44). `girsa_app::view::GedolahChoices`. */
export interface GedolahChoices {
  base: string;
  /** The shelves the base stands on, nearest first. */
  shelves: GedolahShelf[];
  classes: GedolahChoice[];
}

/** A base sefer a commentator is printed on, with both names (`view::CommentatorOn`). */
export interface CommentatorOn {
  slug: string;
  he_title: string;
  en_title: string;
}

/** A work whose attribution the catalogue qualifies, as written (#46). */
export interface CommentatorDoubt {
  slug: string;
  he_title: string;
  en_title: string;
  /** The phrase the title carried — `מיוחס ל`, `attributed to`. */
  said: string;
  /** The name after the phrase, or null for `מיוחס לו`. */
  to: string | null;
}

/** What the shelf's `biographies.json` says of one person (#52) —
 * `girsa_corpus::biography::Answer`. Four states, and none of the three
 * nothings is an empty text. */
export type BiographyAnswer =
  | { state: "no_file" }
  | { state: "unread"; why: string }
  | { state: "silent"; version: string; people: number }
  | { state: "told"; name: string; text: string; source: string; version: string };

/** Where one person was, from `places.json` (#46) — `girsa_corpus::places::Answer`.
 * `coordinates` is absent unless the file gave both. */
export type PlaceAnswer =
  | { state: "no_file" }
  | { state: "unread"; why: string }
  | { state: "silent"; version: string; people: number }
  | {
      state: "told";
      name: string;
      place: string;
      coordinates?: { latitude: number; longitude: number };
      source: string;
      version: string;
    };

/** One commentator in the timeline (#46) — `view::CommentatorRow`. */
export interface CommentatorRow {
  key: string;
  name: string;
  also_called: string[];
  en_name: string | null;
  era: string | null;
  years: string | null;
  works: number;
  on: CommentatorOn[];
  doubted: CommentatorDoubt[];
  /** What is written of him, with the source and edition (#52). */
  biography: BiographyAnswer;
  /** Where the file places him, coordinates optional (#46). */
  place: PlaceAnswer;
}

/** The register, in chronological order, as the timeline panel draws it (#46) —
 * `view::CommentatorsView`. */
export interface CommentatorsView {
  people: CommentatorRow[];
  anonymous: number;
  unplaced: number;
}

export interface AppState {
  workspace: Workspace;
  pointing: Pointing;
  shemos: Shemos;
  text_size: number;
  /** The mefarshim, sized on their own. */
  mefarshim_size: number;
  /** Which language the seforim are named in (W41). */
  language: Language;
  /** Which language the window itself speaks. */
  interface: Language;
  /** The resolved shortcut table (B13): spelling → action id. Sent with the state
   * because a `keydown` handler cannot await a round trip before deciding whether
   * to swallow the key. */
  keys: Record<string, string>;
  look: {
    theme: Theme;
    paper: Paper;
    hebrew_font: string;
    latin_font: string;
    line_height: number;
    column_ch: number;
    ruler: boolean;
    show_addresses: boolean;
    contrast: Contrast;
    still: boolean;
    show_link_counts: boolean;
  };
  /** Per-sefer Hebrew fonts (C3), slug → family. */
  book_fonts: Record<string, string>;
  /** Per-sefer look overrides (K2), slug → paper/width; absent falls back. */
  book_looks: Record<string, BookLook>;
  /**
   * The narrowest and widest a pane may be, in tenths of a per cent.
   *
   * From `girsa_app::workspace::SMALLEST_SHARE`/`LARGEST_SHARE`, which is where
   * the rule is. `layout.ts` used to hold its own and Rust held a different one,
   * so what a drag allowed and what a session file could hold were two answers.
   */
  share_bounds: [number, number];
  works: number;
  trouble: string | null;
  /** How a mekor is printed when you copy one (spec.md §5). */
  cite: CiteStyle;
  /** Why the desk is not paired, or `null` when it is. Rust has sent this
   * since the desk existed and this interface did not declare it. */
  pairing: string | null;
  showing: Showing;
  /** How many corrections you have made. */
  fixes: number;
  /** How many OCR candidates are waiting to be looked at. */
  suspects: number;
  /** The sefer being read and the mefarshim beside it, where there are any. */
  gedolah: GedolahView | null;
}

/**
 * A scan opened into a pane (spec.md §6.3, W25).
 *
 * The window is given the file and the mapping and draws the page itself — the
 * scan *is* the daf, so there is nothing to typeset. Which daf a page is comes
 * one page at a time from `scanAt`, because that is arithmetic on a
 * declaration and it is not done here.
 */
export interface ScanOpen {
  work: Card;
  pages: number;
  /** The page to open on: where it was left last time, or its first. */
  at: number;
  /** The PDF on disk, for `assetUrl`. */
  file: string;
  /** Whether the once-per-sefer chore has been done. */
  paged: boolean;
  /** The sefer this is a scan of, where the reader has said. */
  of: string | null;
  scheme: Scheme;
  anchors: Anchor[];
  /** Why nothing here can be cited, where that is so. */
  trouble: string | null;
}

export type Scheme = "amud" | "daf" | "numbered";

export interface Anchor {
  page: number;
  /** Absent where the anchor says *these are not pages of the sefer*. */
  at?: string;
}

/** What one page of a scan is. */
export interface PageSaid {
  page: number;
  /** The whole mareh makom — `ברכות כג.`. Null for a page with nothing printed
   * on it that a mekor could name, where the window says *page 3 of the file*
   * rather than inventing a daf. */
  display: string | null;
  reference: string | null;
  /** The permanent id of the page — what a note anchors to, and what no
   * mapping ever moves. */
  id: string | null;
}

/** What the *go to daf* box asked for and what the scan can answer (H7).
 * `page` is exact or null; `nearest` names the closest mapped page so a miss
 * can say so without opening a page under the wrong header. */
export interface PageLookup {
  page: number | null;
  nearest: PageSaid | null;
}

/**
 * How far a scan has been read (spec.md §6.3, W26).
 *
 * A scan arrives on the shelf with pages and **no words** — the importer will
 * not invent Hebrew it cannot read — and this is what says how much of that has
 * been repaired and by what.
 */
export interface Reading {
  slug: string;
  pages: number;
  read: number;
  /** The next page to read, or null when there is none. */
  next: number | null;
  /** The readers that have been over it. More than one is normal: a PDF can
   * carry its own text for the pages that were typeset and none for the
   * plates. */
  by: string[];
  /** The OCR engine installed, if one is. Null means *there is nothing here to
   * read a picture with* — a state with a name, not a button that does
   * nothing. */
  engine: string | null;
  /** Corrections whose ink the current reading has no word under. */
  stranded: number;
}

/** One scan in the OCR queue (G9). */
export interface OcrScanRow {
  slug: string;
  title: string;
  pages: number;
  read: number;
  /** The next page to read, or null when the scan is finished. */
  next: number | null;
}

/** The OCR panel's answer (G9): the reader's steering, the engine, and every
 * scan with how far it has got. */
export interface OcrQueueView {
  paused: boolean;
  engine: string | null;
  rows: OcrScanRow[];
}

/** One generated credit line on a sefer's own page (A5). `of` is the label
 * key — `source`, `edition`, `provenance`, `license` — and `value` is the
 * catalogue record's own words. */
export interface CreditRow {
  of: string;
  value: string;
}

/**
 * A sefer's own page (A4–A5, I5): identity, edition, provenance, licence,
 * OCR/proof status, counts, where it came from, the reader's note, and the
 * credits generated from the catalogue record.
 *
 * The corpus fields are read-only; `note` is the one field the reader edits,
 * and it lives in the personal layer.
 */
export interface BookView {
  work: Card;
  path: string;
  shelves: string[];
  comp_date: string | null;
  /** The author's place and who says so, from `places.json`; null when unsaid. */
  place: { place: string; source: string; version: string } | null;
  sections: string[];
  edition: string | null;
  provenance: string | null;
  license: string | null;
  segments: number;
  pages: number;
  fixes: number;
  marks: number;
  paged: boolean;
  scan_of: string | null;
  reading: Reading | null;
  note: string;
  /** The Hebrew font chosen for this sefer (C3), or null for the window's. */
  font: string | null;
  /** The families offered for a per-sefer choice. */
  fonts: string[];
  /** The per-sefer paper/width override (K2), if any. */
  look: BookLook | null;
  /** The proof aggregate for a scan (I1), null for a text work. */
  proof: ProofBook | null;
  /** The sefer's status column (A8). */
  status: BookStatus | null;
  credits: CreditRow[];
  /** Other forms of this sefer (A3). */
  representations: RepresentationRow[];
}

/** One word on a page, and the rectangle of the page its ink is on — in
 * fractions, never pixels, because pixels are a fact about the zoom. */
export interface WordBox {
  text: string;
  /** The word in the index's normal form, for comparing with a search's marked
   * words — worked out in Rust so the window has no second copy of the rules. */
  normalized: string;
  left: number;
  top: number;
  right: number;
  bottom: number;
  confidence: number;
}

/** What is on one page of a scan. */
export interface PageWords {
  page: number;
  by: string | null;
  guessed: boolean;
  words: WordBox[];
}

/** One scan, and how much of it a search cannot see. */
export interface Scanned {
  slug: string;
  title: string;
  pages: number;
  read: number;
}

/**
 * What a search over this shelf cannot see — spec.md §9.7's results header.
 *
 * *"4 PDFs on this shelf aren't searchable yet — [OCR now]"*. Null is nothing
 * to say. The sentence is composed in Rust — by `girsa_app::Unseen`, which is
 * the one composer for all of it — so that the header, the CLI, the MCP
 * server's `did_not_search` and the test cannot drift apart.
 *
 * The three counts below are the clauses broken out, for a surface that wants
 * to draw a button beside one of them rather than the whole sentence. `null`
 * means *there is no index at all*, which is a different answer from `0` and
 * the larger gap of the two. They were serialized by Rust and **absent from
 * this interface**, which is the shape of drift a hand-mirrored wire format
 * makes: five fields on one side, three on the other, and nothing that fails.
 */
export interface Gap {
  said: string;
  pages: number;
  scans: Scanned[];
  /** Notes written since the index was built. */
  notes: number | null;
  /** Corrections made since then. */
  fixes: number | null;
  /** Scans carrying word corrections the index has not seen. */
  corrected_scans: number | null;
}

// --- the semantic lane (spec.md §9.9, W30) -----------------------------------

/**
 * What a lane with nothing in it says.
 *
 * The one string in this file that is also a Rust constant —
 * `girsa_lane::coverage::NOTHING_YET`. The browser build has no Rust to ask, so
 * it has to be typed out; typing it out **twice**, which is what the stub did,
 * is a fourth copy of a sentence whose whole point is that there is one of it.
 * `crates/girsa-app/tests/the_rules_this_repository_wrote_down.rs` compares
 * this line to the Rust and fails if they part company.
 */
export const NOTHING_YET = "nothing is in the semantic lane yet";

/** One sefer's standing in the lane. */
export interface LaneCovered {
  slug: string;
  title: string;
  wanted: number;
  embedded: number;
}

/** What `laneBring` would fetch, with its terms.
 *
 * Shown **before** the button does anything: the licence on a model that is
 * about to land on the reader's disk is not Girsa's to grant on their behalf. */
export interface ModelOffer {
  name: string;
  by: string;
  licence: string;
  about: string;
  what: string;
  bytes: number;
}

/** Where the lane stands. Three states, drawn as three states. */
export interface LaneState {
  state: "off" | "adrift" | "on";
  /** The reader turned the lane on. */
  enabled: boolean;
  /** A model is loaded and can answer right now. */
  available: boolean;
  /** Whether any vector for the selection is on disk for this model; null
   *  when the lane is not available and nothing was counted. */
  vectors_persisted: boolean | null;
  /** Seforim whose vectors were made by another model and need a full reindex. */
  needs_full_reindex: string[];
  /** The header line. Null when the lane is off — there is no lane to be
   * partial about, so there is nothing to say. */
  said: string | null;
  /** What it covers and what it does not. **Always a sentence.** */
  coverage: string;
  model: string | null;
  /** Whether Girsa may go and get a model. False in a fresh install. */
  may_fetch: boolean;
  everything: boolean;
  chosen: LaneCovered[];
  outside: number;
  other_model: string[];
  offer: ModelOffer;
}

/** One adjacent result. Deliberately not a `Hit`: nothing in this file can
 * turn one into the other, and nothing draws them in the same list. */
/**
 * Which place a row is about.
 *
 * The six fields `girsa_app::Naming` works out, flattened onto every row that
 * names a segment: a search hit, a lane result, a patch, a suspect. There used
 * to be no such shape — four Rust composers each worked out a title, an address
 * and a date for themselves and disagreed about all three, so the search column
 * honoured the window's language and the lane column beside it did not.
 */
export interface At {
  id: string;
  work: string;
  /** What to call the sefer, in the window's language (W41). One title, because
   * a row carries a name to print rather than a sefer — Rust chose which. Falls
   * back to the slug: a row with no name is a row a reader cannot act on. */
  title: string;
  /** `58:1`. **Not a citation** — a mekor is `girsa_cite::cite`, which knows
   * this work's section words, and everything leaving the window as one goes
   * through Rust's `sending`. */
  address: string;
  /** `1565`, or `1488–1575`. `null` where the corpus cannot date the work. */
  written: string | null;
  /** The era, in Hebrew, where the years are not known. */
  era: string | null;
}

export interface Near extends At {
  text: string;
  nearness: number;
}

/** What the lane answered. All six fields are drawn. */
export interface LaneAnswer {
  /** The label these must be drawn under, worded once in Rust. */
  label: string;
  /**
   * What the lane was measured to do, and at what size — worded once in Rust.
   *
   * It works on a half-remembered statement, poorly on a question, over 240
   * se'ifim rather than over the whole shelf, and it does not pasken. Every
   * word of that used to be in an MCP tool description, where an agent could
   * read it and the reader could not.
   */
  measured: string;
  near: Near[];
  coverage: string;
  /**
   * Set when what was typed reads as a question — the one thing this lane is
   * measured to be bad at, and by a wide margin: one in twelve reaches the top
   * ten, against ten in ten for a line half remembered. Worded once in Rust.
   *
   * It changes nothing about the ranking. The same rows in the same order, with
   * a sentence over them.
   */
  asking?: string;
  /** Why there is nothing. Never an empty list with no reason attached. */
  refused: string | null;
  /**
   * Set when the ranking came off a signature shortlist rather than from
   * reading every vector in every store asked — worded once in Rust, as
   * `girsa_lane::SHORTLISTED`.
   *
   * Null is the ordinary case for a small lane and means the answer is the
   * answer. It is not null for a lane over a large sefer, where reading every
   * vector per query was the fifteen gigabytes the 9 August report is about.
   */
  shortlisted: string | null;
  /**
   * Set when some of the lane's hits named a place the shelf could not open
   * and were dropped — how many, and what the list therefore is not. Worded
   * once in Rust, where the count is known. Null when nothing was dropped.
   */
  unresolved: string | null;
}

/** How far a background job has got — bringing a model, or embedding. */
export interface LaneProgress {
  doing: "bring" | "embed" | "done";
  what: string;
  done: number;
  of: number;
  trouble: string | null;
}

/** How far a drop has got (spec.md §5). One of these per file, then a `done`. */
export interface DropProgress {
  doing: "read" | "done";
  /** The file being read, by its name. */
  what: string;
  done: number;
  of: number;
}

// --- the three lanes beside the daf (#50) -----------------------------------
//
// The shapes come from `girsa_app::lanes` and the three corpus registries.
// Nothing here applies a textual variant to the text: a variant is a candidate
// reading with its witnesses, shown beside the base — never a correction.

/** Where a row came from, which edition of it and under what terms. */
export interface ApparatusProvenance {
  source: string;
  edition: string;
  license?: string;
}

/** A registry read off a shelf: absent, unreadable, or read in an edition. */
export type ApparatusLoaded<T> =
  | { state: "no_file" }
  | { state: "unread"; why: string }
  | { state: "read"; version: string; held: T };

/** One candidate reading, with the witnesses that read it that way. */
export interface ApparatusVariant {
  id: string;
  at: string;
  from_char: number;
  to_char: number;
  was: string;
  reads: string;
  witnesses: string[];
  provenance: ApparatusProvenance;
}

/** One variant as it lands on the words in front of the reader. */
export interface LandedVariant {
  variant: ApparatusVariant;
  from_char: number;
  to_char: number;
  /** The offsets had to be found again by the words alone. */
  moved: boolean;
}

export interface UnheldWitness {
  variant: string;
  witness: string;
}

export type WitnessesSeen =
  | { state: "no_file" }
  | { state: "unread"; why: string }
  | { state: "checked"; version: string };

/** The textual-variant lane at one place, kept apart from content notes. */
export type VariantLane =
  | { state: "no_file" }
  | { state: "unread"; why: string }
  | {
      state: "read";
      version: string;
      landed: LandedVariant[];
      stale: ApparatusVariant[];
      unheld: UnheldWitness[];
      checked_against: WitnessesSeen;
    };

/** One of your notes anchored at this place — the content-note lane. */
export interface ApparatusNoteRow {
  note: string;
  title: string;
  on: string[];
}

/** The two text lanes at one place of a daf, named separately. */
export interface ApparatusLanes {
  variants: VariantLane;
  notes: ApparatusNoteRow[];
}

/** A manuscript or printing: a class over anchored units, not a sefer. */
export interface WitnessClass {
  class: string;
  name: string;
  en_name?: string;
  kind: "manuscript" | "printing";
  shelfmark?: string;
  units: number;
}

export interface WitnessSeen {
  witness: string;
  name: string;
  kind: "manuscript" | "printing";
  at: string;
  anchor: string;
  text: string;
  provenance: ApparatusProvenance;
}

export type WitnessAnswer =
  | { state: "no_such_witness" }
  | { state: "silent"; witness: string; name: string }
  | {
      state: "told";
      witness: string;
      name: string;
      kind: "manuscript" | "printing";
      seen: WitnessSeen[];
    };

/** A translation as a companion class on one sefer. */
export interface TranslationClass {
  id: string;
  name: string;
  en_name?: string;
  language: string;
  language_name: string;
  translator?: string;
  units: number;
}

/** One translation's words at one place, with its provenance. */
export interface TranslationSaid {
  translation: string;
  title: string;
  language: string;
  language_name: string;
  translator?: string;
  at: string;
  anchor: string;
  text: string;
  provenance: ApparatusProvenance;
}

/** One language the translations register names, with the reader's choices. */
export interface LanguageChoice {
  code: string;
  name: string;
  chosen: boolean;
  hidden: boolean;
}

/** The reader's translation settings, in `personal/languages.json`. */
export interface TranslationSettings {
  side_by_side: boolean;
  chosen: string[];
  hidden: string[];
}

/** What one chosen language says, or why it says nothing, at this place. */
export type TranslationRow =
  | { state: "hidden"; language: string }
  | { state: "beside_off"; language: string }
  | { state: "unknown"; language: string }
  | { state: "silent"; language: string; language_name: string }
  | { state: "told"; language: string; language_name: string; said: TranslationSaid[] };

type Invoke = (cmd: string, args?: Record<string, unknown>) => Promise<unknown>;

let invoke: Invoke | null = null;
/** Turns a path on disk into a URL the webview may load. Only ever used on
 * `personal/files`, which is the one directory the shell opens to it. */
let asset: ((path: string) => string) | null = null;

// --- your own layer (spec.md §11, W27) --------------------------------------

/** One of your notes, as a row. */
export interface NoteRow {
  slug: string;
  /** What it is asked for by — the slug without the `note/`. */
  name: string;
  title: string;
  opening: string;
  tags: string[];
  paragraphs: number;
  edited: number;
  /** What it is about, as segment ids. */
  on: string[];
}

/** One paragraph of a note, and its permanent name. */
export interface ParaRow {
  id: string;
  text: string;
}

/** One highlight or bookmark, and where it lands in the line as it is drawn. */
export interface MarkRow {
  id: string;
  kind: "highlight" | "bookmark";
  at: string;
  label: string | null;
  colour: string | null;
  was: string;
  tags: string[];
  /** The characters it is on — absent for a bookmark, and absent when stale. */
  span: [number, number] | null;
  /** Its words had to be looked for: the line moved under it. */
  moved: boolean;
  /** Its words are gone, or are there twice. Reported, never quietly dropped. */
  stale: boolean;
}

/** What you have on one line, less the notes — those come back from `links`. */
export interface Yours {
  notes: NoteRow[];
  marks: MarkRow[];
  folders: string[];
}

export interface QueryRow {
  name: string;
  typed: string;
  said: string;
  tags: string[];
}

export interface FolderMember {
  key: string;
  said: string;
  work: string | null;
  at: string | null;
}

export interface FolderRow {
  name: string;
  title: string;
  members: FolderMember[];
  tags: string[];
  /** `folder:<name>`, spelled once in `girsa_search::scope::folder_key`. */
  key: string;
  /** How many distinct seforim the folder names. */
  seforim: number;
}

/** One kind of thing carrying one tag, and how many. */
export interface Carried {
  /** `note`, `mark`, `query`, `collection` — Rust's `Taggable`, spelled. */
  kind: string;
  count: number;
  /** What that kind is called, in Hebrew, in the plural. Sent rather than
   * typed out here: this file had four of them, so a fifth taggable noun was
   * an edit to a window that has never been told what a mark is. */
  said: string;
}

export interface TagRow {
  tag: string;
  total: number;
  /** What carries it, by kind — only the kinds that do. */
  carried: Carried[];
}

/** Whether the real shell is behind us, or the browser fixtures are. */
export function isShell(): boolean {
  return invoke !== null;
}

export async function connect(): Promise<void> {
  if ("__TAURI_INTERNALS__" in window) {
    const api = await import("@tauri-apps/api/core");
    invoke = api.invoke as Invoke;
    asset = api.convertFileSrc;
  }
}

/** The URL a scan is drawn from. Empty outside the shell, where there is no
 * asset protocol and a scan cannot be opened at all. */
export function assetUrl(path: string): string {
  return asset ? asset(path) : "";
}

function call<T>(request: ServiceRequest): Promise<T>;
function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T>;
async function call<T>(
  cmdOrRequest: string | ServiceRequest,
  args?: Record<string, unknown>,
): Promise<T> {
  if (invoke) {
    if (typeof cmdOrRequest === "string") return (await invoke(cmdOrRequest, args)) as T;
    const out = await invoke("girsa_call", {
      name: cmdOrRequest.name,
      input: JSON.stringify(cmdOrRequest.args),
    });
    return JSON.parse(out as string) as T;
  }
  if (typeof cmdOrRequest === "string") return fixture<T>(cmdOrRequest, args);
  return fixture<T>(cmdOrRequest.name, cmdOrRequest.args);
}

/**
 * One part of a typed list that could not be read (#74).
 *
 * Three kinds because they ask three different things of the reader: pick a
 * sefer, correct a name, or choose which seforim those words meant.
 */
export type Unread =
  | { kind: "whichSefer"; typed: string }
  | { kind: "nothing"; typed: string }
  | { kind: "choice"; typed: string; refs: string[] };

export const api = {
  state: () => call<AppState>("state"),
  /**
   * Point the window at a folder of seforim (finding 19).
   *
   * Refuses with `not-a-corpus` if the folder holds no catalogue, and that is
   * the only way a reader finds out they picked the wrong one — so the caller
   * has to show what comes back rather than swallowing it. Remembered in the
   * session on success, so the next launch opens on the same shelf.
   */
  chooseCorpus: (path: string) => call<void>("choose_corpus", { path }),
  search: (query: string) => call<Card[]>("search", { query }),
  recent: () => call<Card[]>("recent"),
  companions: (slug: string) => call<Companion[]>("companions", { slug }),
  mefarshim: (slug: string) => call<Mefarshim>(svc.mefarshim({ slug })),
  /** Tick one, and get the **whole** list back as it stands now. It used to
   * answer with the marked lines only, and the window patched the rest of its
   * own copy — which is why ticking a sefer that was not in `works` left the
   * tick-count at zero and clicking a line did nothing. */
  /** Tick the mefarshim printed on the page with this sefer, in one call. */
  chooseTheUsual: (slug: string) => call<Mefarshim>(svc.choose_the_usual({ slug })),
  chooseMefaresh: (slug: string, work: string, on: boolean) =>
    call<Mefarshim>(svc.choose_mefaresh({ slug, work, on })),
  /** Say — or unsay — that two seforim keep the same order (A6). Answers with
   * the whole list, the same as a tick. */
  pairAlongside: (slug: string, work: string, on: boolean) =>
    call<Mefarshim>(svc.pair_alongside({ slug, work, on })),
  mefarshimAt: (slug: string, at: string) => call<Comments>(svc.mefarshim_at({ slug, at })),
  /** A **window** of a sefer, with how long the sefer is. Not the whole of it:
   * see `girsa_app::view::Text`, and `examples/measure-opening.rs` for the 7.7 MB
   * that made this necessary. */
  openSefer: (slug: string) => call<Text>(svc.open_sefer({ slug })),
  /** More of it, for a pane that has scrolled to the edge of what it holds. */
  seferLines: (slug: string, from: number, count: number) =>
    call<Line[]>(svc.sefer_lines({ slug, from, count })),
  /** Where a segment sits in its sefer. `null` is *this sefer does not have it*,
   * which a link can honestly be. */
  seferIndexOf: (slug: string, at: string) =>
    call<number | null>(svc.sefer_index_of({ slug, at })),
  /** The same question about many segments at once, answered in the order they
   * were asked. One round trip for *next highlight* instead of one per mark —
   * see `sefer_indices_of`, which holds the argument. */
  seferIndicesOf: (slug: string, ats: string[]) =>
    call<(number | null)[]>(svc.sefer_indices_of({ slug, ats })),
  /** The sefer's table of contents, built from its addresses (A3). One call per
   * sefer: the filter box filters the list it already has. */
  seferContents: (slug: string, typed?: string) =>
    call<Contents>(svc.sefer_contents({ slug, typed: typed ?? null })),
  /** Open a sefer — **or go to it**, where it is already open. */
  /** Open a sefer — going to it where it already is, unless `again`, which is
   * a second view of it in a tab of its own. See `Workspace::open_again`. */
  openTab: (slug: string, again = false) => call<PaneId>(svc.open_tab({ slug, again })),
  /** Every sefer that is open, most recently read first. Not the tab strip: a
   * tab holding a Gemara, its Rashi and its Tosafos is one entry in the strip
   * and three seforim that are open. */
  openSet: () => call<OpenSefer[]>(svc.open_set()),
  /** Move a pane into another tab (A12). `null` is a tab of its own; the answer
   * is whether anything moved. */
  movePane: (pane: PaneId, into: number | null) =>
    call<boolean>(svc.move_pane({ pane, into })),
  split: (pane: PaneId, axis: "vertical" | "horizontal", slug: string, follow: boolean) =>
    call<PaneId | null>(svc.split({ pane, axis, slug, follow })),
  closePane: (pane: PaneId) => call<void>(svc.close_pane({ pane })),
  closeTab: (index: number) => call<void>(svc.close_tab({ index })),
  focus: (pane: PaneId) => call<void>(svc.focus({ pane })),
  setFollows: (pane: PaneId, leader: PaneId | null) =>
    call<void>(svc.set_follows({ pane, leader })),
  /** **A divider is named by which divider it is**, not by a pane beside it:
   * the splits of the tab being read, in the order `layout.ts` draws them,
   * which is the order a pre-order walk meets them. See
   * `girsa_app::workspace::Layout::at_split` — addressed by a pane, a drag on
   * the outer divider of a nested split resized the inner one. */
  setRatio: (split: number, ratio: number) => call<void>(svc.set_ratio({ split, ratio })),
  /** Turn one split — side by side to stacked and back. The answer is whether
   * there was such a divider. */
  turnSplit: (split: number) => call<boolean>(svc.turn_split({ split })),
  /** Swap the two halves of one split. */
  swapSplit: (split: number) => call<boolean>(svc.swap_split({ split })),
  /** Move a tab along the strip. `to` is where it lands after being taken out. */
  moveTab: (from: number, to: number) => call<boolean>(svc.move_tab({ from, to })),
  setPointing: (pointing: Pointing) => call<void>(svc.set_pointing({ pointing })),
  /** Keep the mefarshim open beside the sefer being read, for one of the
   * shelves it stands on (#44). What is kept, and every refusal, is
   * `girsa_app::gedolah::keep`; the result is read off `state`. */
  keepMefarshim: (shelf: string) => call<void>(svc.keep_mefarshim({ shelf })),
  /** Stop keeping any for a shelf. Answers whether it had any; the columns
   * that are open stay open. */
  forgetMefarshim: (shelf: string) => call<boolean>(svc.forget_mefarshim({ shelf })),
  /** What the chooser can offer on the sefer being read: its commentary
   * classes, the shelves it stands on, and every shelf that keeps a set
   * (#44). `null` where no sefer is open with a base to choose beside. */
  mefarshimChoices: () => call<GedolahChoices | null>(svc.mefarshim_choices()),
  /** Every shelf that keeps classes, with its title and classes — askable
   * with no sefer open, so one can be forgotten from anywhere (#44). */
  mefarshimProfiles: () => call<KeptProfile[]>(svc.mefarshim_profiles()),
  /** Keep a chosen set of classes for a shelf, from the shelf's own list
   * (#44). Every refusal is `girsa_app::gedolah::choose`'s. */
  chooseMefarshim: (shelf: string, classes: string[]) =>
    call<unknown[]>(svc.choose_mefarshim({ shelf, classes })),
  setShemos: (shemos: Shemos) => call<void>(svc.set_shemos({ shemos })),
  /** **The window says which day, and what time it is.** `std::time` knows
   * seconds since 1970 and nothing about this machine's timezone; `new Date()`
   * knows both. The hour is sent because a daf turns over in the evening —
   * which hour counts as the evening is a setting, and `girsa_app::luach::at`
   * argues why it is a setting rather than a computed nightfall. */
  luach: (year: number, month: number, day: number, hour: number) =>
    call<Luach>(svc.luach({ year, month, day, hour })),
  /** Convert between the civil and Hebrew calendars (H3). */
  convertDate: (mode: "civil" | "hebrew", year: number, month: number, day: number) =>
    call<DateAnswer>(svc.convert_date({ mode, year, month, day })),
  /** Yahrzeit, bar/bat mitzvah and the days of aveilut from one date (H3). */
  lifeEvent: (
    kind: "yahrzeit" | "bar" | "bat" | "aveilut",
    mode: "civil" | "hebrew",
    year: number,
    month: number,
    day: number,
    today: { year: number; month: number; day: number },
  ) =>
    call<LifeAnswer>(
      svc.life_event({
        kind,
        mode,
        year,
        month,
        day,
        todayYear: today.year,
        todayMonth: today.month,
        todayDay: today.day,
      }),
    ),
  /** The hour the daf turns over, 0–23. */
  setDayTurnsAt: (hour: number) => call<void>(svc.set_day_turns_at({ hour })),
  /** What this shelf's Aramaic–Hebrew or rashei-tevot dictionary says of one
   * word (#22 items 1–2). The loader owns the four answers; nothing is decided
   * here. */
  dictionaryLookup: (kind: DictionaryKind, word: string) =>
    call<DictionaryLookup>(svc.dictionary_lookup({ kind, word })),
  /** Every measure the shiurim converter knows (G7). */
  measureUnits: () => call<MeasureUnit[]>(svc.measure_units()),
  /** One quantity under both published readings, each naming its source (G7). */
  measureConvert: (value: number, from: string, to?: string) =>
    call<MeasureAnswer>(
      svc.measure_convert({ value, from, to: to && to.trim() ? to : null }),
    ),
  /** Find a phrase inside one sefer — Ctrl+F. The whole sefer, not the lines
   * the pane happens to be holding. */
  seferFind: (slug: string, query: string) =>
    call<Inside>("sefer_find", { slug, query }),
  /** The word under a highlight, as the sefer has it and not as the page
   * draws it — pointing on, the shemos as written (#48). */
  seferWord: (at: string, fromChar: number, toChar: number) =>
    call<string>("sefer_word", { at, fromChar, toChar }),
  /** Every place in one sefer that says one word, whole. No index is asked. */
  seferSaid: (slug: string, form: string) =>
    call<SaidHere>("sefer_said", { slug, form }),
  /** A word, and every place the shelf says it — or, with `within`, every
   * place one sefer does. Not a search: unranked, unpaged, unwidened. */
  concordance: (form: string, within: string | null, from = 0) =>
    call<Concordance>("concordance", { form, within, from }),
  /** The commentator register, in the order time puts people (#46). The
   * typed filter is folded in Rust, by the same normalizer every other search
   * uses. */
  commentators: (typed?: string) =>
    call<CommentatorsView>(svc.commentators({ typed: typed ?? null })),
  /** Set one option on the find bar — its own chips, not the panel's. */
  findHereChip: (chip: string, key: string) =>
    call<void>("find_here_chip", { chip, key }),
  /** The section a line is in, ready to print. `whole: false` is the section;
   * `true` is the one line, which is what a highlight prints. */
  seferSheet: (at: string) => call<Sheet>("sefer_sheet", { at }),
  /** A printable range between two places in one sefer (G12). */
  seferSheetRange: (from: string, to: string) =>
    call<Sheet>("sefer_sheet_range", { from, to }),
  /** What each sefer says at each of its places, as `[sefer, places]` pairs in
   * one request (#14). The links panel sends a pair for each sefer it draws
   * open, and one pair for a sefer the reader opens; the chain panel sends one
   * for each sefer its walk reached. A sefer is read once however many of its
   * places are asked for. */
  linkWords: (asked: [string, string[]][]) => call<Words[]>("link_words", { asked }),
  /** **Asked, never volunteered.** The one request this application makes, and
   * it is made when a reader presses a button — see `girsa_app::newer`. */
  checkForUpdate: () => call<Newer>(svc.check_for_update()),
  /** Installed plugins, in id order. */
  plugins: () => call<InstalledPlugin[]>(svc.plugins()),
  /** Install a `.girsa-plugin` the reader chose, returning the new list. */
  pluginInstall: (path: string) => call<InstalledPlugin[]>(svc.plugin_install({ path })),
  pluginSetEnabled: (id: string, enabled: boolean) =>
    call<InstalledPlugin[]>(svc.plugin_set_enabled({ id, enabled })),
  pluginRemove: (id: string) => call<InstalledPlugin[]>(svc.plugin_remove({ id })),
  /** Run one contributed command in the sandboxed runner. */
  pluginRun: (id: string, command: string, args?: string) =>
    call<PluginRunOutcome>(svc.plugin_run({ id, command, args: args ?? null })),
  /** The store catalogue, fetched only when the store button is pressed. */
  pluginStore: () => call<PluginStore>(svc.plugin_store()),
  /** Download, verify and install one release shown in the store. */
  pluginStoreInstall: (id: string, version: string) =>
    call<InstalledPlugin[]>(svc.plugin_store_install({ id, version })),
  /** The releases page, on the machine's own browser. No argument: one address,
   * compiled into Rust — see `girsa_app::newer::open_releases`. */
  openReleases: () => call<void>(svc.open_releases()),
  /** Where the shelf stands between two libraries (#21). Local only: reads
   * the shelf-build markers; nothing is asked over the wire. */
  libraryUpdate: () => call<LibraryStanding>(svc.library_update()),
  /** The refresh-library button: runs the shelf tool with `--refresh-otzaria`
   * once, because a person pressed it — never on a timer or on start (§14). */
  refreshLibrary: () => call<LibraryRefreshed>(svc.refresh_library()),
  /** Save a reader's report under their personal folder (G11, I4). */
  saveReport: (content: string) => call<SavedReport>(svc.save_report({ content })),
  desks: () => call<DeskRow[]>(svc.desks()),
  /** `over` says the reader was asked before a desk of this name is replaced. */
  deskKeep: (name: string, over: boolean) => call<DeskRow[]>(svc.desk_keep({ name, over })),
  /** `discard` says the reader was asked before an unnamed arrangement is lost. */
  deskOpen: (name: string, discard: boolean) => call<DeskRow[]>(svc.desk_open({ name, discard })),
  deskForget: (name: string) => call<DeskRow[]>(svc.desk_forget({ name })),
  setLanguage: (language: Language) => call<void>("set_language", { language }),
  /** What the **window** says, as against what the seforim are called. */
  setInterface: (language: Language) => call<void>("set_interface", { language }),
  settings: () => call<Settings>("settings"),
  setLook: (look: {
    theme: string;
    paper: string;
    hebrew_font: string;
    latin_font: string;
    line_height: number;
    column_ch: number;
    ruler: boolean;
    show_addresses: boolean;
    contrast: Contrast;
    still: boolean;
    show_link_counts: boolean;
  }) => call<void>("set_look", { look }),
  bindKey: (action: string, to: string) => call<Shortcut[]>("bind_key", { action, to }),
  setTextSize: (percent: number) => call<void>("set_text_size", { percent }),
  /** The mefarshim, sized on their own — a second setting, not a second
   * argument: `A+` and Ctrl+= mean the sefer. */
  setMefarshimSize: (percent: number) => call<void>("set_mefarshim_size", { percent }),
  moved: (pane: PaneId, at: string) => call<Move[]>(svc.moved({ pane, at })),
  /** Jump every related pane in the tab to the corresponding line, without
   * changing which panes follow this one (#106). */
  pick: (pane: PaneId, at: string) => call<Move[]>(svc.pick({ pane, at })),

  // --- the shelf (W10) ----------------------------------------------------
  //
  // The tree carries counts and no seforim: 7,189 cards is not a browse, it is
  // a dump. The works of one shelf are asked for when that shelf is opened.
  shelfTree: (typed?: string) => call<Branch[]>("shelf_tree", { typed: typed ?? null }),
  /** Multi-volume series the catalogue's titles spell out (A7). */
  shelfSeries: () => call<SuggestedSeries[]>("shelf_series"),
  shelfWorks: (key: string) => call<Card[]>("shelf_works", { key }),
  /** What these seforim are called, off the catalogue — no sefer is opened.
   * What the tab strip asks at boot so it stops printing internal slugs. */
  titles: (slugs: string[]) => call<Card[]>("titles", { slugs }),
  /** A sefer's own page: identity, edition, credits, counts, OCR status and
   * the reader's note. */
  bookDetails: (slug: string) => call<BookView>("book_details", { slug }),
  /** Write the reader's own note about a sefer, and get the page back. */
  bookNote: (slug: string, note: string) => call<BookView>("book_note", { slug, note }),
  /** Choose a Hebrew font for one sefer, or clear it with null (C3). */
  setBookFont: (slug: string, font: string | null) =>
    call<BookView>("set_book_font", { slug, font }),
  /** Keep or clear one sefer's paper and width override (K2). */
  setBookLook: (slug: string, paper: string | null, columnCh: number | null) =>
    call<BookView>("set_book_look", { slug, paper, columnCh }),
  /** One scan page's proof level and the book aggregate (I1). */
  proofPage: (slug: string, page: number) => call<ProofPage>(svc.proof_page({ slug, page })),
  /** Set or clear one scan page's proof level (I1). */
  setProofLevel: (slug: string, page: number, level: number) =>
    call<ProofPage>(svc.set_proof_level({ slug, page, level })),
  /** The declared start page for a sefer, or null when it opens at the last
   * position (C12). */
  startPage: (slug: string) => call<string | null>(svc.start_page({ slug })),
  /** Set or clear the declared start page; null returns to the last position. */
  setStartPage: (slug: string, at: string | null) =>
    call<string | null>(svc.set_start_page({ slug, at })),
  shelfPutWork: (slug: string, shelf: string) => call<void>("shelf_put_work", { slug, shelf }),
  shelfPutShelf: (key: string, parent: string) => call<void>("shelf_put_shelf", { key, parent }),
  shelfRename: (key: string, title: string) => call<void>("shelf_rename", { key, title }),
  shelfPin: (parent: string, key: string) => call<void>("shelf_pin", { parent, key }),
  shelfMake: (parent: string, title: string) => call<string>("shelf_make", { parent, title }),
  shelfReset: () => call<void>("shelf_reset"),
  addMine: (paths: string[], title?: string) =>
    call<Dropped>("add_mine", { paths, title: title?.trim() || null }),

  // --- scans (W25) --------------------------------------------------------
  //
  // The page→daf mapping is a declaration, and everything asked of it —
  // what is on this page, which page is that daf, what does this page cite as
  // — is answered in `girsa-scan`. The window turns pages and draws them.
  scan: (slug: string) => call<ScanOpen>(svc.scan({ slug })),
  scanAt: (slug: string, page: number) => call<PageSaid>(svc.scan_at({ slug, page })),
  scanMap: (slug: string, scheme: Scheme, anchors: Anchor[], of: string | null) =>
    call<ScanOpen>(svc.scan_map({ slug, scheme, anchors, of })),
  scanForget: (slug: string) => call<ScanOpen>(svc.scan_forget({ slug })),
  /** The *go to daf* box. `page` is null where the scan does not carry it —
   * never the nearest page it does — and `nearest` names that page (H7). */
  scanPageOf: (slug: string, written: string) =>
    call<PageLookup>(svc.scan_page_of({ slug, written })),
  /** Ctrl+C on a page: the mareh makom, with no quote behind it. */
  scanCopy: (slug: string, page: number) => call<Copied>(svc.scan_copy({ slug, page })),

  // --- reading a scan (W26) -----------------------------------------------
  /** How far this scan has been read, and what with. */
  scanReading: (slug: string) => call<Reading>(svc.scan_reading({ slug })),
  /** G9: every scan, how far it has been read, the reader's priority order,
   * and whether the OCR job was paused. */
  scanQueue: () => call<OcrQueueView>(svc.scan_queue()),
  /** Put one scan at the front of the OCR queue. */
  scanQueuePrioritise: (slug: string) =>
    call<OcrQueueView>(svc.scan_queue_prioritise({ slug })),
  /** Stop or resume the OCR job; the choice survives a restart. */
  scanQueuePause: (paused: boolean) =>
    call<OcrQueueView>(svc.scan_queue_pause({ paused })),
  /** Hand over the glyphs of one page; the words are worked out in Rust. */
  scanReadPage: (
    slug: string,
    page: number,
    width: number,
    height: number,
    glyphs: Glyph[],
  ) => call<Reading>(svc.scan_read_page({ slug, page, width, height, glyphs })),
  /** Hand over a picture of one page, for a page that carries no text.
   * Base64, and not a number array: three million boxed values per
   * multi-megabyte render was the IPC cost landing on the one background job
   * that promises never to block reading. */
  scanOcrPage: (slug: string, page: number, width: number, height: number, png: string) =>
    call<Reading>(svc.scan_ocr_page({ slug, page, width, height, png })),
  /** What is on a page, for drawing a highlight over the photograph. */
  scanWords: (slug: string, page: number) =>
    call<PageWords | null>(svc.scan_words({ slug, page })),
  /** Correct a word by its ink, so the fix survives the page being read
   * again by something better. */
  /** Highlight a run of words on a page, by the ink they sit on (W24, W26).
   * `fromWord`/`toWord` are indices into the reading; what is stored is the
   * rectangles, so the mark survives the page being read again. */
  scanMark: (
    slug: string,
    page: number,
    fromWord: number,
    toWord: number,
    label?: string,
    colour?: string,
  ) =>
    call<ScanMark[]>(svc.scan_mark({
      slug,
      page,
      fromWord,
      toWord,
      label: label ?? null,
      colour: colour ?? null,
    })),
  scanMarks: (slug: string, page: number) => call<ScanMark[]>(svc.scan_marks({ slug, page })),
  scanFix: (slug: string, page: number, word: number, says: string) =>
    call<PageWords | null>(svc.scan_fix({ slug, page, word, says })),
  /** The results header's *not searchable yet* line. */
  scanGap: () => call<Gap | null>(svc.scan_gap()),

  // --- searching (W14) ----------------------------------------------------
  find: (query: string, page: number, pick?: "regular" | "semantic" | "hybrid") =>
    call<Found>("find", { query, page, pick }),
  findChip: (chip: string, key: string) => call<void>("find_chip", { chip, key }),
  /** Click an offer: apply one rung, and say in the header that it was applied
   * (spec.md §9.6). Nothing is applied until this is called. */
  findRung: (query: string, page: number, rung: string) =>
    call<Found>("find_rung", { query, page, rung }),
  findNarrow: (dimension: Dimension, row: FacetRow, exclude: boolean) =>
    call<void>("find_narrow", { dimension, row, exclude }),
  findWholeShelf: () => call<void>("find_whole_shelf"),

  // --- where the search looks (the scope panel) ---------------------------
  //
  // The scope exists before any search and outlives every one, which is the
  // whole point: the facet rail is computed from a result set, so it only
  // appeared after a search had already run and was cleared at the start of the
  // next — *"often the tree to pick from … is not even visible - it flashes,
  // then flashes off."*
  findScope: () => call<ScopeView>("find_scope"),
  findScopeDrop: (at: number) => call<ScopeView>("find_scope_drop", { at }),
  /** Tick or untick one row. `on` is what the box should read afterwards. */
  findScopeSet: (dimension: Dimension, key: string, label: string, on: boolean) =>
    call<ScopeView>("find_scope_set", { dimension, key, label, on }),
  /** Narrow to the seforim in one of your folders (F4). */
  findScopeFolder: (name: string, on: boolean) =>
    call<ScopeView>("find_scope_folder", { name, on }),

  // --- the semantic lane (spec.md §9.9, W30) ------------------------------
  //
  // A separate set of calls, on purpose. There is no argument to `find` that
  // turns on the lane and no field of `Found` that carries an adjacent result:
  // the one thing §9.9 asks for above everything else is that the two kinds of
  // answer never arrive in the same shape.
  laneState: () => call<LaneState>("lane_state"),
  laneAsk: (text: string, limit?: number) => call<LaneAnswer>("lane_ask", { text, limit }),
  laneSet: (on: boolean, model?: string) => call<LaneState>("lane_set", { on, model }),
  /** Let Girsa go and get a model — off in a fresh install, and its own
   * decision rather than a field on `laneSet`. */
  laneAllowFetch: (allow: boolean) => call<LaneState>("lane_allow_fetch", { allow }),
  laneBring: () => call<void>("lane_bring"),
  laneChoose: (slug: string | null, add: boolean, all = false) =>
    call<LaneState>("lane_choose", { slug, add, all }),
  laneEmbed: () => call<void>("lane_embed"),
  laneStop: () => call<void>("lane_stop"),

  // --- the Ksav loop (W15) ------------------------------------------------
  //
  // One call, three flavours. The offsets are characters of the text this
  // window was *given* — markup already off, nikud already applied — which is
  // the only way the two ends can agree where a highlight starts without the
  // webview knowing what a mark is.
  copy: (from: string, to: string, fromChar: number, toChar: number | null, note?: string) =>
    call<Copied>("copy", { from, to, fromChar, toChar, note: note ?? null }),
  setCiteStyle: (style: CiteStyleName) =>
    call<void>(svc.set_cite_style({ style })),

  // --- the loopback (W16) -------------------------------------------------
  ksavPresence: () => call<Presence>(svc.ksav_presence()),

  // --- the buffer (W17) ---------------------------------------------------
  //
  // The window holds the text while it is being typed and Rust holds the file.
  // What the window never does is *write markup*: `sourceMarkup` comes from
  // `girsa-ksav`, the writer Ksav itself compiles.
  buffers: () => call<string[]>(svc.buffers()),
  bufferOpen: (name: string) => call<Writing>(svc.buffer_open({ name })),
  bufferSave: (name: string, text: string) => call<string>(svc.buffer_save({ name, text })),
  /** Save under a new name. Refuses with `already-there` when something is
   * already at `to`, unless `over` says the reader has been asked. The check is
   * in Rust because the DOM is not the only caller. */
  bufferRename: (from: string, to: string, text: string, over: boolean) =>
    call<string>(svc.buffer_rename({ from, to, text, over })),
  /** Write a copy of the document into a folder the reader chose. The working
   * buffer stays where `buffers()` can find it. */
  bufferWriteTo: (name: string, text: string, into: string) =>
    call<string>(svc.buffer_write_to({ name, text, into })),
  sourceMarkup: (from: string, to: string, fromChar: number, toChar: number | null) =>
    call<string>(svc.source_markup({ from, to, fromChar, toChar })),
  bufferToKsav: (name: string, text: string) => call<void>(svc.buffer_to_ksav({ name, text })),
  /** Straight into the open document, no clipboard. Only offered when
   * presence says it would land. */
  sendToKsav: (from: string, to: string, fromChar: number, toChar: number | null, note?: string) =>
    call<Copied>(svc.send_to_ksav({ from, to, fromChar, toChar, note: note ?? null })),

  // --- corrections (W20) --------------------------------------------------
  //
  // The same offsets a copy uses, because it is the same highlight. Nothing
  // here writes into the corpus: a correction is a patch in your own layer,
  // and `unfix` takes it back (spec.md §7.1).
  fix: (
    at: string,
    fromChar: number,
    toChar: number,
    now: string,
    kind: "ocr" | "girsa",
    note?: string,
  ) => call<Fixed>(svc.fix({ at, fromChar, toChar, now, kind, note: note ?? null })),
  unfix: (at: string, patch: string) => call<Fixed>(svc.unfix({ at, patch })),
  setShowing: (showing: Showing) => call<void>(svc.set_showing({ showing })),
  fixes: (slug?: string) => call<PatchRow[]>(svc.fixes({ slug: slug ?? null })),

  // --- the OCR queue (W21) ------------------------------------------------
  //
  // Written by `girsa-suspects`, a batch job that runs outside the window.
  // Nothing here applies anything: `suspectAt` says where the word is, and the
  // correction goes through `fix` like any other.
  suspects: (limit: number) => call<SuspectRow[]>(svc.suspects({ limit })),
  // The candidates a proof pane would draw on one page of a scan (I2). The
  // wrapper is here so the client surface is whole; nothing calls it yet.
  pageSuspects: (slug: string, page: number) =>
    call<PageSuspect[]>(svc.page_suspects({ slug, page })),
  suspectAt: (id: string, at: string) => call<Standing>(svc.suspect_at({ id, at })),
  suspectDecide: (id: string, decision: "dismissed" | "fixed") =>
    call<void>(svc.suspect_decide({ id, decision })),

  // --- exporting a fixed sefer (W22) --------------------------------------
  //
  // Base text + your patches → a file. Nothing is applied here that is not
  // already applied on the page: the export writes the sefer as it is being
  // read.
  /** `into` is a folder the reader chose. Absent means *where the last one
   * went*, so the second export does not ask again. */
  exportSefer: (slug: string, format: "txt" | "docx", into?: string) =>
    call<Written>(svc.export_sefer({ slug, format, into: into ?? null })),

  // --- the transmission chain (spec.md §8, W28) ---------------------------
  //
  // The walk is `girsa-link`'s and is the same one `girsa-chain` prints on a
  // terminal. Nothing here decides which hops are real: a panel and a tool that
  // could disagree about that would be two answers to *how did this become
  // halacha*, and the shape of the answer is the whole claim.
  chainWalk: (at: string, direction: "forward" | "back", depth?: number) =>
    call<Chain>(svc.chain_walk({ at, direction, depth: depth ?? null })),
  chainForks: (at: string) => call<Forked>(svc.chain_forks({ at })),

  // --- links, and repairing them (W23) ------------------------------------
  //
  // Repairs are overrides in your own layer; nothing here writes into the
  // shipped graph. Which link may be shown as curated fact is answered in
  // Rust, because it is a rule about evidence.
  links: (at: string, lens?: string, span?: [number, number]) =>
    call<Links>("links", {
      at,
      lens: lens ?? null,
      fromChar: span ? span[0] : null,
      toChar: span ? span[1] : null,
    }),
  /** The parallels lane on one place (#47). */
  parallels: (at: string) => call<Parallels>("parallels", { at }),
  /** Two refs side by side, or the refusal in its own sentence (#47). */
  compare: (left: string, right: string) =>
    call<ComparedRow>("compare", { left, right }),
  /** Copy a comparison as one Source Packet: the left side quoted, the
   * right side in `related` (#47). */
  compareCopy: (left: string, right: string) =>
    call<Copied>("compare_copy", { left, right }),
  linkPin: (edge: string, at: string, fromChar: number, toChar: number) =>
    call<void>("link_pin", { edge, at, fromChar, toChar }),
  linkRepair: (edge: string, does: string, value?: string) =>
    call<void>("link_repair", { edge, does, value: value ?? null }),
  linkReanchor: (edge: string, end: "from" | "to", to: string) =>
    call<void>("link_reanchor", { edge, end, to }),
  linkDraw: (from: string, to: string, kind: string) =>
    call<void>("link_draw", { from, to, kind }),
  /** Pin a commentary first for the base sefer of `at`, or clear it with
   * `null`; returns what is now pinned (D4). */
  pinMefaresh: (at: string, work: string | null) =>
    call<string | null>("pin_mefaresh", { at, work }),
  /** Which of your own documents cite a place — the drawer and the registry,
   * the same answer Ksav's panel gives. */
  whoCites: (reference: string) => call<Cited>(svc.who_cites({ reference })),
  /** The citations in a piece of prose — only the certain ones, which is what
   * makes them safe to turn into links. */
  linkify: (text: string) => call<LinkedRef[]>(svc.linkify({ text })),
  /** What a press is bound to, by Rust's table — asked when a reader is about
   * to take keys another action holds, and nowhere else: the keydown path
   * resolves synchronously from the state's own copy of the bindings. */
  whatKey: (press: { key: string; ctrlKey?: boolean; shiftKey?: boolean; altKey?: boolean }) =>
    call<string | null>("what_key", {
      press: {
        key: press.key,
        ctrl: press.ctrlKey ?? false,
        shift: press.shiftKey ?? false,
        alt: press.altKey ?? false,
      },
    }),

  // --- the three lanes beside a daf (#50) ---------------------------------
  //
  // A textual variant is a candidate reading and is never applied. A witness
  // and a translation are classes over anchored units, and a language's
  // side-by-side and hidden state is the reader's own setting.
  lanesAt: (slug: string, at: string) =>
    call<ApparatusLanes>(svc.lanes_at({ slug, at })),
  witnessesOn: (slug: string) =>
    call<ApparatusLoaded<WitnessClass[]>>(svc.witnesses_on({ slug })),
  inWitness: (slug: string, witness: string, at: string) =>
    call<ApparatusLoaded<WitnessAnswer>>(svc.in_witness({ slug, witness, at })),
  translationsOn: (slug: string) =>
    call<ApparatusLoaded<TranslationClass[]>>(svc.translations_on({ slug })),
  languageChoices: () =>
    call<ApparatusLoaded<LanguageChoice[]>>(svc.language_choices()),
  translationLanguages: () =>
    call<TranslationSettings>(svc.translation_languages()),
  setSideBySide: (on: boolean) =>
    call<TranslationSettings>(svc.set_side_by_side({ on })),
  addLanguage: (code: string) =>
    call<TranslationSettings>(svc.add_language({ code })),
  removeLanguage: (code: string) =>
    call<TranslationSettings>(svc.remove_language({ code })),
  hideLanguage: (code: string) =>
    call<TranslationSettings>(svc.hide_language({ code })),
  unhideLanguage: (code: string) =>
    call<TranslationSettings>(svc.unhide_language({ code })),
  beside: (slug: string, at: string) =>
    call<ApparatusLoaded<TranslationRow[]>>(svc.beside({ slug, at })),

  // --- your own layer (spec.md §11, W27) ----------------------------------
  //
  // There is no call here for *my notes on this line*, and that is the point:
  // a note's connection to a sugya is a `girsa_link::Edge`, so it comes back
  // from `links()` above, in the same list as Rashi and sorted by the same
  // rule. What is left is the writing side, and the two kinds of thing that
  // are not edges — marks and folders.
  yours: (at: string) => call<Yours>(svc.yours({ at })),
  notes: () => call<NoteRow[]>(svc.notes()),
  noteWrite: (at: string, text: string, title?: string) =>
    call<NoteRow>(svc.note_write({ at, text, title: title ?? null })),
  /** Clip the words you highlighted — or the line you are standing on — into
   * the notebook (#107). The offsets are the line's drawn characters, the same
   * ones `markHere` takes; the note that was written comes back. */
  clipHere: (at: string, span?: [number, number]) =>
    call<NoteRow>(svc.clip_here({
      at,
      fromChar: span ? span[0] : null,
      toChar: span ? span[1] : null,
    })),
  noteRead: (note: string) => call<ParaRow[]>(svc.note_read({ note })),
  /** Where a citation in your own writing goes — the same landing a `girsa://`
   * link takes, resolved in Rust because which segments an address names is a
   * question about the corpus. */
  citeOpen: (reference: string) => call<Asked>(svc.cite_open({ reference })),
  /**
   * #63: the one box. Type a sefer and a place any way you like and either go
   * there or be shown the choice — the five shapes are why this is not
   * `Promise<Asked>`: "you meant two places", "these words name two seforim"
   * and "nothing matched" are three different things to say.
   */
  navAsk: (typed: string) =>
    call<
      | { kind: "go"; landing: Asked }
      | {
          kind: "several";
          refs: string[];
          /**
           * What in the list could not be read, and why — carried beside the
           * refs rather than instead of them (#74). Three kinds because they
           * ask three different things of the reader: pick a sefer, correct a
           * name, or choose which seforim those words meant.
           */
          unread: Unread[];
          sheet: boolean;
        }
      | { kind: "choose"; refs: string[] }
      | { kind: "ask"; about: string }
      | { kind: "nothing" }
      // #63: the lexicon does not hold that spelling and the shelf's names are
      // close. A question for the reader, never a landing.
      | { kind: "didYouMean"; typed: string; slug: string; title: string; corrected: string }
      | {
          kind: "which";
          typed: string;
          candidates: { slug: string; title: string; corrected: string }[];
        }
    >("nav_ask", { typed }),
  /**
   * #63: a parenthesised list assembled into one sheet. The refs are the
   * resolver's own strings (`girsa:bavli/berakhot/2a:1`), handed back unparsed —
   * reading a reference here would be a second answer to *where is that*.
   */
  sheetOpen: (refs: string[]) => call<SourceSheet>("sheet_open", { refs }),
  noteEdit: (note: string, does: string, value?: string, text?: string) =>
    call<ParaRow[]>(svc.note_edit({
      note,
      does,
      value: value ?? null,
      text: text ?? null,
    })),
  noteForget: (note: string) => call<boolean>(svc.note_forget({ note })),

  markHere: (at: string, span?: [number, number], label?: string, colour?: string) =>
    call<MarkRow>(svc.mark_here({
      at,
      fromChar: span ? span[0] : null,
      toChar: span ? span[1] : null,
      label: label ?? null,
      colour: colour ?? null,
    })),
  markForget: (mark: string) => call<boolean>(svc.mark_forget({ mark })),
  marksIn: (slug: string) => call<MarkRow[]>(svc.marks_in({ slug })),
  /** Every mark — highlights and bookmarks together, most recent first. */
  marks: () => call<MarkRow[]>(svc.marks()),

  queryKeep: (name: string, typed: string) => call<QueryRow>(svc.query_keep({ name, typed })),
  queries: () => call<QueryRow[]>(svc.queries()),
  queryRecall: (name: string) => call<string>(svc.query_recall({ name })),
  queryForget: (name: string) => call<boolean>(svc.query_forget({ name })),

  folders: () => call<FolderRow[]>(svc.folders()),
  folderEdit: (name: string, does: "put" | "take-out", member: string, title?: string) =>
    call<number>(svc.folder_edit({ name, does, member, title: title ?? null })),
  /** Save a result set as one folder, whole set, one write, its own title (F5, G5). */
  folderHold: (name: string, works: string[], title?: string) =>
    call<number>(svc.folder_hold({ name, works, title: title ?? null })),
  folderForget: (name: string) => call<boolean>(svc.folder_forget({ name })),

  tags: () => call<TagRow[]>(svc.tags()),
  exportLayer: (into?: string) => call<string>(svc.export_layer({ into: into ?? null })),
};


// --- searching (W14) --------------------------------------------------------
//
// Every one of these is drawn, not decided. What the chips are, what they can
// be set to, which facet rows exist and what clicking one means are all worked
// out in `girsa-search` and sent here as they stand — see spec.md §9.5, which
// is about controls being objects rather than a syntax.

/** One option on a chip, and the sigil that sets it by typing. */
export interface Choice {
  key: string;
  label: string;
  sigil: string | null;
  chosen: boolean;
}

export interface Chip {
  /** **The protocol, not the label** — `find_chip` is called back with it. What
   * the reader sees is `chipName` in `search.ts`, out of `say.ts`. The two used
   * to be one field, which is why a Hebrew window opened on
   * `torat emet ▾ | whole shelf ▾ | the word ▾`. */
  key: string;
  choices: Choice[];
}

/** One row of a facet: a count, and what clicking it narrows by. */
export interface FacetRow {
  key: string;
  label: string;
  count: number;
  /** How far to indent it. Only shelves nest. */
  depth: number;
}

/** The link-type facet, which can be *not built* as well as empty — spec.md
 * §9.8. Two different statements, and a column of zeros says the wrong one. */
export type LinkFacet = { state: "counted"; rows: FacetRow[] } | { state: "not_built" };

export interface Facets {
  sefer: FacetRow[];
  shelf: FacetRow[];
  era: FacetRow[];
  author: FacetRow[];
  link: LinkFacet;
  /** Your own tags, counted over this result set (spec.md §11).
   *
   *  Empty on a corpus-only search, because the corpus has no tags. Tags used to
   *  be counted across the layer and shown with **no code path by which clicking
   *  one could narrow anything** — `Dimension` had no `Tag` variant — so this is
   *  the facet and `"tag"` below is the click. */
  tag: FacetRow[];
  /** Hits in seforim the catalogue does not have. Above zero, the three
   * derived facets are short by this many, and the panel says so. */
  uncatalogued: number;
  total: number;
}

export type Dimension = "sefer" | "shelf" | "era" | "author" | "link" | "tag";

/** One thing the reader added to, or subtracted from, where the search looks. */
export interface ScopeStep {
  label: string;
  exclude: boolean;
  seforim: number;
  /** The row it came from, so the tree can draw that row ticked. */
  key: string;
}

/** Where the search is looking, as a list the panel draws and edits. */
export interface ScopeView {
  /** The chip's own sentence, so the panel and the chip cannot word it twice. */
  said: string;
  steps: ScopeStep[];
  everything: boolean;
  /** How many seforim the search will look in, and how many there are. */
  seforim: number;
  shelf: number;
}

export interface Hit extends At {
  runs: Run[];
  /** Which page of a scan this is, where it is one — so the row opens the
   * viewer at it rather than a reading pane at a line with no words in it. */
  page: number | null;
  /** Who read the words (spec.md §9.7's badge, W26): `null` for the corpus,
   * which was not read off anything; `embedded` where the file said what its
   * own words are; the engine's name where a machine guessed. */
  by: string | null;
  /** Whether that reader was an OCR engine. **Badge them, don't demote
   * them** — the row is where the score put it and this is printed beside it,
   * because OCR text is dirtier and a reader should know which kind of result
   * is in front of them. */
  guessed: boolean;
  /** The words of this hit that answered the query, as the search itself
   * worked them out — what a scan's page is highlighted by. */
  marked: string[];
  /** The same words in the index's normal form, for comparing with what a
   * page's OCR words say (worked out in Rust). */
  marked_normalized: string[];
  /** The proof aggregate for the scan this row belongs to (I1), null for a
   * text work or an unmarked scan. */
  proof: ProofBook | null;
  /** The status of the sefer this row belongs to (A8). */
  status: BookStatus | null;
  /** Other forms of the sefer this row is in (A3). */
  representations: RepresentationRow[];
}

/** A rung of the relaxation ladder, priced before the click (spec.md §9.6). */
export interface Offer {
  label: string;
  count: number;
  rung: string;
}

/** A rung the ladder could not put a count on, and why — `ladder::Unpriced`.
 *
 * Named and not dropped: a chip that is missing reads as *nothing down that
 * road*, which is a different statement from *this could not be checked*. */
export interface Unpriced {
  /** `Rung::name`, or `mistyped` for the mode that is priced beside the rungs. */
  rung: string;
  /** The refusal, the way every refusal crosses: its name, a colon, and the
   * engine's sentence. `trouble()` reads it. */
  why: string;
}

export interface Landing {
  /** What was typed, for the sentence when it is not one place. */
  typed: string;
  /** How many places it could be: the ones here and the ones the shelf could
   * not rule out. More than `places` when a candidate's sefer is not here. */
  candidates: number;
  places: PlaceRow[];
  near: NearMiss[];
}

/** Something the reader may have meant, offered and never taken —
 * `citation::NearMiss`, as what it is and not as a sentence about it. */
export type NearMiss =
  /** The sefer is on the shelf and has no such address. */
  | { what: "address_not_there"; work: string; address: string }
  /** The sefer would answer it, and there is no text of it here. */
  | { what: "not_on_the_shelf"; work: string }
  /** A title close to what was typed. */
  | { what: "other_title"; spelling: string };

/** What an instrument was asked — `instruments::Instrument`. */
export type Instrument =
  /** Words that come to `value`; `of` is the word it was read off, if one was. */
  | { what: "gematria"; value: number; of: string | null }
  /** Words whose first (`start`) or last (`end`) letters spell `letters`. */
  | { what: "notarikon"; letters: string; at: "start" | "end" }
  /** `becomes` is `typed` under atbash, and is what was looked for. */
  | { what: "atbash"; typed: string; becomes: string }
  /** `letters`, at every skip in the range, through the text of a sefer. */
  | { what: "dilug"; letters: string; skips: { start: number; end: number } };

/** One place a citation landed on. */
export interface PlaceRow {
  /** The place as a **person** says it — `שבת דף לא.`. What the row shows. */
  said: string;
  /** The ref as the machine spells it — `girsa:bavli/shabbat/31a`. For the
   * hover, and never the label: the panel used to print this at a reader three
   * times over while Ctrl+C on the same line said it properly. */
  reference: string;
  id: string;
  work: string;
}

/** What a search did beyond finding its hits — `girsa_search::bar::Note`.
 *
 * The kind, the numbers and the names, and **not a sentence**: it was one, in
 * English, and the panel gave it to `trouble()` — the only thing it had for a
 * string from the engine — which worded every Smart search as a failure. What
 * it says is `noteSaid` in `chips.ts`. */
export type Note =
  /** Smart looked for other forms: `total` found, `exact` of them the words
   * as typed, by these rungs (`Rung::name`). `tried` is what a zero tried. */
  | { what: "widened"; exact: number; total: number; rungs: string[]; tried: string[] }
  /** The Mistyped mode: `total` found, `exact` of them the words as typed.
   * `forgave` is false when no word was long enough to forgive anything in. */
  | { what: "mistyped"; exact: number; total: number; forgave: boolean }
  /** The words of the corpus an instrument reached; `named` is the first few. */
  | { what: "words"; count: number; named: string[] }
  /** Read off the text of this many seforim, not off the index. */
  | { what: "read_through"; seforim: number }
  /** One rung, applied by a click on its offer. */
  | { what: "rung"; rung: string };

/** One sefer's rows in a grouping, as indices into `Found.hits`. */
export interface HitGroup {
  work: string;
  title: string;
  /** How many hits this sefer has in the whole result set (F1), not only the
   * rows of it on the page in hand. Equal to `hits.length` when the answer
   * carried no per-sefer totals. */
  count: number;
  hits: number[];
}

/** One sefer in a result set, for saving the set as a folder (F5). */
export interface WorkRef {
  work: string;
  title: string;
}

/** The arrangements of one page of hits — `girsa_app::results::Arranged`.
 *
 * Worked out in Rust, once per answer; the window applies the order it is
 * given instead of re-answering *which surface is best* and *what groups
 * with what* in a second place. */
export interface FormRow {
  text: string;
  count: number;
}

export interface Arranged {
  best_form: number[];
  groups: HitGroup[];
  best_groups: HitGroup[];
  works: WorkRef[];
  /** The forms that actually answered, most frequent first (F7). */
  forms: FormRow[];
  /** Distinct forms beyond the named ones. */
  forms_more: number;
}

export interface Found {
  header: string;
  note: Note | null;
  hits: Hit[];
  /** How those hits are ordered and grouped. */
  arranged: Arranged;
  total: number;
  page: number;
  pages: number;
  facets: Facets | null;
  chips: Chip[];
  offers: Offer[];
  /** How many the Mistyped mode would find for these words, on a literal zero.
   * Beside the ladder and not a rung: taking it sets the mode chip. */
  mistyped: number | null;
  /** The rungs, and that mode, whose count could not be worked out. */
  unpriced: Unpriced[];
  /** What the instrument was, in the Instruments mode. The header is made of
   * it; `header` is the engine's English and is for a mode this window has not
   * been taught. */
  instrument: Instrument | null;
  /** A refusal is an answer and it says why — never a shorter list of results
   * with nothing attached. */
  refused: string | null;
  landing: Landing | null;
  /** Which search the reader picked. */
  picked: "regular" | "semantic" | "hybrid";
  /** The semantic lane's own group, on semantic and hybrid searches. */
  semantic: LaneAnswer | null;
  /** Why a hybrid answer is the regular group alone. */
  fell_back: string | null;
}

/** Files dropped on the window, as they arrive from the shell. */
/** Something asked Girsa to show a place: Ksav over the loopback, or a
 * `girsa://` citation clicked in a document or a compiled PDF. */
export async function whenAskedToOpen(handler: (landing: Asked) => void): Promise<void> {
  if (!invoke) return;
  const { listen } = await import("@tauri-apps/api/event");
  await listen<Asked>("girsa://open", (event) => handler(event.payload));
}

/** Something asked Girsa to put a phrase in the search — Ksav, when no
 *  candidate fitted what somebody highlighted (spec.md §10.4). */
export async function whenAskedToSearch(handler: (phrase: string) => void): Promise<void> {
  if (!invoke) return;
  const { listen } = await import("@tauri-apps/api/event");
  await listen<string>("girsa://search", (event) => handler(event.payload));
}

/** Run `mayClose` when the window is asked to close, and keep the window if it
 * answers no. Tauri waits for the answer before destroying the window. */
export async function whenWindowCloses(mayClose: () => Promise<boolean>): Promise<void> {
  if (!invoke) return;
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  await getCurrentWindow().onCloseRequested(async (event) => {
    if (!(await mayClose())) event.preventDefault();
  });
}

/** Progress from a lane job — bringing a model in, or embedding (W30).
 *
 * Both jobs run on their own thread in the shell and report here, because §9.9
 * says embedding never blocks reading and a panel that froze while it worked
 * would be a strange way to keep that promise. */
export async function whenLaneWorks(
  handler: (progress: LaneProgress) => void,
): Promise<void> {
  if (!invoke) return;
  const { listen } = await import("@tauri-apps/api/event");
  await listen<LaneProgress>("lane-bring", (event) => handler(event.payload));
  await listen<LaneProgress>("lane-embed", (event) => handler(event.payload));
}

/** *Choose the directory your model is in.* Null if the reader cancelled, and
 * null outside the shell, where there is no dialog to open. */
export async function pickFolder(title: string): Promise<string | null> {
  if (!invoke) return null;
  const { open } = await import("@tauri-apps/plugin-dialog");
  const picked = await open({ directory: true, multiple: false, title });
  return typeof picked === "string" ? picked : null;
}

/** *Choose a file to add to the shelf.* Empty outside the shell, where there is
 * no dialog to open — the caller says so rather than looking like a cancel. */
export async function pickFiles(title: string): Promise<string[]> {
  if (!invoke) return [];
  const { open } = await import("@tauri-apps/plugin-dialog");
  const picked = await open({ directory: false, multiple: true, title });
  if (typeof picked === "string") return [picked];
  if (Array.isArray(picked)) return picked.filter((path): path is string => typeof path === "string");
  return [];
}

/**
 * Which of the dropped files is being read, as it is read.
 *
 * `add_mine` copies each file in, parses it and writes its segments back out —
 * unbounded in the size of a file and in how many were dropped — and it does
 * that with the state lock down, so the window stays alive for the whole of it.
 * A window that stays alive and says nothing is a window that looks broken, so
 * this is the saying-something half.
 */
export async function whenFilesRead(
  handler: (progress: DropProgress) => void,
): Promise<void> {
  if (!invoke) return;
  const { listen } = await import("@tauri-apps/api/event");
  await listen<DropProgress>("add-mine", (event) => handler(event.payload));
}

export async function whenFilesDropped(handler: (paths: string[]) => void): Promise<void> {
  if (!invoke) return;
  const { getCurrentWebview } = await import("@tauri-apps/api/webview");
  await getCurrentWebview().onDragDropEvent((event) => {
    if (event.payload.type === "drop") handler(event.payload.paths);
  });
}

// ---------------------------------------------------------------------------
// The browser fallback
// ---------------------------------------------------------------------------
//
// Read-only, and it keeps its workspace in memory: it exists so the page can be
// looked at, not so the app can be used without its shell.

let fixtureState: AppState | null = null;
const texts = new Map<string, Text>();

const fixtures = new Map<string, Promise<unknown>>();

/**
 * Read one of the browser preview's static JSON files, once.
 *
 * These files never change under a running page (`state.json` is read into
 * `fixtureState`, the rest are fixed), and parsing is the expensive half: a
 * scroll asks for `moves.json` on every line, and re-fetching and re-parsing
 * 500 KB of moves per line made the browser preview's scrolling a slideshow.
 * A failed read is dropped so the next ask can try again.
 */
async function json<T>(path: string): Promise<T> {
  let one = fixtures.get(path);
  if (!one) {
    one = fetch(path).then(async (response) => {
      if (!response.ok) throw new Error(`${path}: ${response.status}`);
      return (await response.json()) as unknown;
    });
    one.catch(() => fixtures.delete(path));
    fixtures.set(path, one);
  }
  return (await one) as T;
}

/** Where the browser build keeps what the shell keeps in `session.json`.
 *
 * The shell's session is a file, so reloading the window restores every setting
 * — which is what lets a language switch simply reload (see
 * `SettingsView.onInterfaceChanged`). Out here the state was a module variable,
 * so a reload put it back to the fixture's defaults and the preview would have
 * shown the switch doing nothing. `sessionStorage` is the same promise in the
 * only terms a static-file build has. */
const KEPT = "girsa-dev-state";

function keep(): void {
  try {
    sessionStorage.setItem(KEPT, JSON.stringify(fixtureState));
  } catch {
    // A browser with storage disabled loses the setting on reload and nothing
    // else. Not worth a sentence on screen.
  }
}

async function fixture<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!fixtureState) {
    const kept = (() => {
      try {
        const held = sessionStorage.getItem(KEPT);
        return held ? (JSON.parse(held) as AppState) : null;
      } catch {
        return null;
      }
    })();
    fixtureState = kept ?? (await json<AppState>("/dev/state.json").catch((): AppState => ({
      workspace: { tabs: [], active: 0 },
      pointing: "full",
      shemos: "as-written",
      text_size: 100,
      mefarshim_size: 100,
      // The same numbers `girsa_app::workspace` holds. This literal is the
      // browser's last resort when even the fixture will not load, so it is not
      // a second rule so much as a second copy of one — and the fixture that
      // normally answers here is generated from Rust.
      share_bounds: [150, 850],
      language: "hebrew",
      interface: "hebrew",
      keys: {},
      look: {
        theme: "system",
        paper: "theme",
        hebrew_font: "",
        latin_font: "",
        line_height: 195,
        column_ch: 0,
        ruler: false,
        show_addresses: false,
        contrast: "normal",
        still: false,
        show_link_counts: false,
      },
      book_fonts: {},
      book_looks: {},
      works: 0,
      cite: "hebrew_full",
      pairing: say("browserWriting"),
      showing: "fixed",
      fixes: 0,
      suspects: 0,
      gedolah: null,
      // Coded, like every refusal Rust sends, so the window says it in Hebrew
      // and keeps this sentence on the hover — a browser with no fixtures is a
      // window with no shelf, and the developer's instruction is the detail.
      trouble:
        "no-shelf: running in a browser with no fixtures — build them with " +
        "`cargo run -p girsa-app --example dev-fixtures`",
    })));
  }
  const slug = args?.slug as string | undefined;
  switch (cmd) {
    case "state":
      return fixtureState as T;
    // Derived from the fixture's own workspace rather than hardcoded, so the
    // preview's switcher lists exactly the seforim the preview has open. The
    // shell keeps the order in the session (most recently read first); out here
    // the order is the panes, which is the same thing on a window nobody has
    // switched around yet.
    case "open_set": {
      const named = await json<Card[]>("/dev/recent.json").catch(() => [] as Card[]);
      const active = fixtureState.workspace.tabs[fixtureState.workspace.active];
      const open: OpenSefer[] = [];
      for (const tab of fixtureState.workspace.tabs) {
        for (const pane of tab.panes) {
          if (open.some((o) => o.slug === pane.slug)) continue;
          const card = named.find((c) => c.slug === pane.slug);
          open.push({
            slug: pane.slug,
            he_title: card?.he_title ?? "",
            en_title: card?.en_title ?? "",
            here: tab === active && pane.id === tab.focused,
          });
        }
      }
      return open as T;
    }
    case "recent":
      return json<Card[]>("/dev/recent.json").catch(() => [] as Card[]) as Promise<T>;
    // The catalogue's names for a set of slugs, so a restored tab or a pane's
    // sibling is called by its name in the preview too — the shell answers
    // this out of the shelf, and the fixtures know every card they wrote.
    case "titles": {
      const slugs = (args?.slugs as string[]) ?? [];
      const recent = await json<Card[]>("/dev/recent.json").catch(() => [] as Card[]);
      const shelves = await json<Record<string, Card[]>>("/dev/shelf.json").catch(
        () => ({}) as Record<string, Card[]>,
      );
      const all = [...recent, ...Object.values(shelves).flat()];
      const out: Card[] = [];
      for (const slug of slugs) {
        const card = all.find((row) => row.slug === slug);
        if (card) out.push(card);
      }
      return out as T;
    }
    case "search": {
      const all = await json<Card[]>("/dev/recent.json").catch(() => [] as Card[]);
      const q = String(args?.query ?? "");
      return all.filter(
        (c) => c.he_title.includes(q) || c.en_title.toLowerCase().includes(q.toLowerCase()),
      ) as T;
    }
    case "companions":
      return json<Companion[]>(`/dev/companions-${flatten(slug!)}.json`).catch(
        () => [] as Companion[],
      ) as Promise<T>;
    // The mefarshim tick-list in a browser with no link graph. Empty, and empty
    // is the truth here — there are no edges in a fixture — so the door says
    // *nobody comments on this* rather than pretending six people do.
    // The real tick-list, written by `dev-fixtures` through the same
    // `Mefarshim::of` the shell answers with. It used to be a hardcoded empty
    // one, so the door said `מפרשים · 34` — off the companions fixture, which
    // *was* real — over a list with nothing in it.
    //
    // Ticking is the shell's: what is ticked lives in the session, and there is
    // none out here. So a tick comes back as the list unchanged rather than as a
    // tick that looks like it landed.
    case "mefarshim":
    case "choose_mefaresh":
    case "pair_alongside":
      return json<Mefarshim>(`/dev/mefarshim-${flatten(slug!)}.json`).catch(() => ({
        works: [], alongside: [], folders: [], listed: [], twice: [], marked: {},
        link_counts: {}, touched: 0, unbuilt: null,
      })) as Promise<T>;
    case "mefarshim_at":
      return { said: [], others: false } as T;
    // The fixtures are whole seforim on disk, so out here the window is sliced
    // from what was already fetched rather than asked for. Same shape on the
    // wire, and `sefer_lines` below serves the rest of it.
    case "sefer_lines": {
      const whole = await loadFixtureText(flatten(slug!));
      const from = Number(args?.from ?? 0);
      const count = Number(args?.count ?? 0);
      return pointed(whole).lines.slice(from, from + count) as T;
    }
    case "sefer_index_of": {
      const whole = await loadFixtureText(flatten(slug!));
      const at = whole.lines.findIndex((l) => l.id === String(args?.at));
      return (at < 0 ? null : at) as T;
    }
    // Out here the contents are derived from the fixture the same way Rust
    // derives them from the corpus: the address with its last level off. Not
    // the same code, and it does not have to be — what this build is for is
    // looking at the panel, and a preview that answered `[]` would show an
    // empty one.
    case "sefer_contents": {
      const whole = await loadFixtureText(flatten(slug!));
      const typed = String(args?.typed ?? "").trim();
      const out: TocEntry[] = [];
      let open: string[] = [];
      whole.lines.forEach((line, index) => {
        const path = (line.id.split("#")[0] ?? "").split("/").pop()?.split(":") ?? [];
        if (path.length < 2) return;
        const container = path.slice(0, -1);
        let same = 0;
        while (same < open.length && same < container.length && open[same] === container[same]) {
          same += 1;
        }
        open = open.slice(0, same);
        for (let level = same; level < container.length; level += 1) {
          out.push({ at: line.id, address: line.address, depth: level, from: index });
          open.push(container[level]!);
        }
        const last = out[out.length - 1];
        if (last && line.opens && !last.title) {
          last.title = line.runs.slice(0, line.opens).map((r) => r.text).join("").trim();
        }
      });
      // A preview only: the shell folds the typed filter through the real
      // normalizer. Here a plain substring is enough to look at the panel.
      return {
        entries: typed
          ? out.filter(
              (entry) => entry.address.includes(typed) || (entry.title ?? "").includes(typed),
            )
          : out,
        daf: [],
      } as T;
    }
    case "open_sefer": {
      const whole = pointed(await loadFixtureText(flatten(slug!)));
      // The same window the shell sends, so the pane is exercised the way it
      // will be exercised — a preview that hands over the whole sefer would not
      // be testing the thing that actually runs.
      return {
        ...whole,
        lines: whole.lines.slice(0, A_WINDOW),
        from: 0,
        // The browser build remembers nothing, so the first line is the answer
        // — which is what the shell would say for a sefer nobody has opened.
        at: whole.lines[0]?.id ?? "",
        total: whole.lines.length,
      } as T;
    }
    case "shelf_tree": {
      const tree = await json<Branch[]>("/dev/tree.json").catch(() => [] as Branch[]);
      const typed = String(args?.typed ?? "").trim();
      const keep = (branch: Branch): Branch | null => {
        const children = branch.children
          .filter((child) => !child.loose)
          .map(keep)
          .filter((child): child is Branch => child !== null);
        const self = typed === "" || branch.title.includes(typed);
        if (!self && children.length === 0) return null;
        return { ...branch, children };
      };
      return tree
        .map(keep)
        .filter((branch): branch is Branch => branch !== null) as T;
    }
    case "shelf_works": {
      const shelves = await json<Record<string, Card[]>>("/dev/shelf.json").catch(
        () => ({}) as Record<string, Card[]>,
      );
      return (shelves[String(args?.key)] ?? []) as T;
    }
    case "shelf_series": {
      return [] as T;
    }
    // A sefer's own page in the browser is only as rich as the sample card
    // files can make it: identity and source are real, the personal-path
    // credit fields are absent, and the reader's own note is not kept here.
    case "book_details": {
      const shelves = await json<Record<string, Card[]>>("/dev/shelf.json").catch(
        () => ({}) as Record<string, Card[]>,
      );
      const card = Object.values(shelves)
        .flat()
        .find((row) => row.slug === slug);
      if (!card) throw new Error(say("codeNoSefer"));
      return {
        work: card,
        path: "",
        shelves: [],
        comp_date: null,
        place: null,
        sections: [],
        edition: null,
        representations: [],
        provenance: null,
        license: null,
        segments: 0,
        pages: 0,
        fixes: 0,
        marks: 0,
        paged: false,
        scan_of: null,
        reading: null,
        note: "",
        font: fixtureState.book_fonts[card.slug] ?? null,
        fonts: [],
        look: fixtureState.book_looks?.[card.slug] ?? null,
        proof: null,
        status: null,
        credits: [{ of: "source", value: card.source }],
      } as T;
    }
    case "book_note":
      throw new Error(say("browserLayer"));
    case "set_book_font":
      throw new Error(say("browserLayer"));
    case "set_book_look":
      throw new Error(say("browserLayer"));
    case "proof_page":
      throw new Error(say("browserLayer"));
    case "set_proof_level":
      throw new Error(say("browserLayer"));
    case "start_page":
      return null as T;
    case "set_start_page":
      throw new Error(say("browserLayer"));
    case "pin_mefaresh":
      throw new Error(say("browserLayer"));
    case "moved": {
      const places = await json<Record<string, Move[]>>("/dev/moves.json").catch(
        () => ({}) as Record<string, Move[]>,
      );
      return (places[String(args?.at)] ?? []) as T;
    }
    case "pick": {
      const places = await json<Record<string, Move[]>>("/dev/moves.json").catch(
        () => ({}) as Record<string, Move[]>,
      );
      return (places[String(args?.at)] ?? []) as T;
    }
    // The clipboard is the shell's: a browser can put text down, and it
    // cannot register `application/x-girsa-source+json` as a format a native
    // Ksav would find. Saying so beats a copy that looks like it worked.
    case "copy":
    case "compare_copy":
      return {
        display: "",
        reference: "",
        lines: 0,
        put: {
          plain: false,
          html: false,
          packet: false,
          trouble: say("browserCopy"),
        },
      } as T;
    case "buffers":
      return [] as T;
    // A scan is a file on the reader's own disk, reached through the shell's
    // asset protocol. A browser has neither the file nor the protocol, and
    // saying so beats an empty viewer that reads as a corrupt PDF.
    case "scan":
    case "scan_map":
    case "scan_forget":
    case "scan_copy":
      throw new Error(say("browserScans"));
    case "scan_at":
      return { page: Number(args?.page ?? 1), display: null, reference: null, id: null } as T;
    // The OCR queue is the shell's: a browser has no shelf of added scans to
    // read, and no words log to count progress from. An empty queue is true
    // there, and the panel draws its own empty state rather than a promise.
    case "scan_queue":
    case "scan_queue_prioritise":
    case "scan_queue_pause":
      return { paused: false, engine: null, rows: [] } as T;
    case "scan_page_of":
      return { page: null, nearest: null } as T;
    // Corrections are the shell's: they are written into your own layer, and
    // a browser has none. Saying so beats a fix that looks like it landed.
    case "fix":
    case "unfix":
    case "export_sefer":
      throw new Error(say("browserFixes"));
    case "fixes":
    case "suspects":
      return [] as T;
    case "links":
      return {
        links: [],
        cited_by: [],
        incoming_unknown: false,
        incoming_damaged: false,
        types: [],
        lenses: [],
        lens: null,
      } as T;
    // A browser holds neither the link graph nor the redirect table, so it has
    // no claim to show and no comparison to open. The empty lane is the true
    // answer; the comparison refuses in the same words the engine uses.
    case "parallels":
      return { parallels: [], incoming_unknown: false, incoming_damaged: false } as T;
    case "compare":
      throw new Error("not-parallel: nothing in the graph joins the two places");
    // The chain needs the link graph and the catalogue, both of which are the
    // shell's roots. An empty walk rather than a thrown error: the panel then
    // draws its own *nothing this walk could follow*, which is a true sentence
    // in a browser and a true one on a shelf with no inbound cache.
    case "chain_walk":
      return {
        start: "",
        title: "",
        address: "",
        direction: "forward",
        hops: [],
        chains: 0,
        transmissions: 0,
        left_out: {
          undated: 0,
          wrong_way: 0,
          contemporary: 0,
          over_budget: 0,
          rejected: 0,
          incoming_unknown: 0,
          nothing: true,
        },
        works_read: 0,
      } as T;
    case "scan_marks":
    case "scan_mark":
      // Your own layer is the shell's — it is written into `personal/`, and a
      // browser has none.
      return [] as T;
    case "chain_forks":
      return {
        start: "",
        title: "",
        address: "",
        forks: [],
        left_out: {
          undated: 0,
          wrong_way: 0,
          contemporary: 0,
          over_budget: 0,
          rejected: 0,
          incoming_unknown: 0,
          nothing: true,
        },
        works_read: 0,
      } as T;
    // Your own layer is the shell's, for the reason corrections are: it is
    // written into `personal/`, and a browser has none. Reading it comes back
    // empty; writing to it says so rather than looking as though it landed.
    case "yours":
      return { notes: [], marks: [], folders: [] } as T;
    case "notes":
    case "note_read":
    case "marks_in":
    case "marks":
    case "queries":
    case "folders":
    case "tags":
      return [] as T;
    case "note_write":
    case "clip_here":
    case "note_edit":
    case "note_forget":
    case "mark_here":
    case "mark_forget":
    case "query_keep":
    case "query_recall":
    case "query_forget":
    case "folder_edit":
    case "folder_hold":
    case "folder_forget":
    case "export_layer":
      throw new Error(say("browserLayer"));
    // A citation in your own writing (W19). Out here nothing ever draws one:
    // the fixtures are built with no lexicon, and linkify runs over your own
    // layer alone, which a browser has none of. The case is here so that if one
    // ever does appear the click says why it went nowhere instead of falling
    // through to `default: undefined` and looking like a link that is broken.
    case "cite_open":
    // The box has the lexicon's argument but not its refusal: a browser
    // fixture has no lexicon, so nothing matches, and `goToCitation` falls
    // through to `cite_open` — which is what it did before #63 existed.
    case "nav_ask":
      return { kind: "nothing" } as T;
    // The same argument covers the two commands that read the personal layer
    // and the lexicon: a browser fixture has neither, so empty is the truth —
    // said as an error for who_cites (a refusal, not a lie about your
    // documents) and as an empty list for linkify.
    case "who_cites":
      throw new Error(say("browserLayer"));
    case "linkify":
      return [] as T;
    case "what_key":
      return null as T;
    case "buffer_open":
      return {
        name: String(args?.name ?? ""),
        text: "",
        path: say("browserBuffer"),
      } as T;
    case "ksav_presence":
      return { state: "not_running" } as T;
    case "set_language":
      fixtureState.language = (args?.language as Language) ?? "hebrew";
      keep();
      return undefined as T;
    case "set_interface":
      fixtureState.interface = (args?.language as Language) ?? "hebrew";
      keep();
      return undefined as T;
    case "set_look":
      fixtureState.look = { ...fixtureState.look, ...(args?.look as AppState["look"]) };
      keep();
      return undefined as T;
    case "bind_key":
      return [] as unknown as T;
    // Read off the same state the setters write, so the panel shows what it did
    // rather than redrawing itself back to the defaults on every change.
    case "settings":
      return {
        pointing: fixtureState.pointing,
        shemos: fixtureState.shemos,
        text_size: fixtureState.text_size,
        mefarshim_size: fixtureState.mefarshim_size,
        language: fixtureState.language,
        interface: fixtureState.interface,
        cite: fixtureState.cite,
        showing: fixtureState.showing,
        theme: fixtureState.look.theme,
        paper: fixtureState.look.paper,
        hebrew_font: fixtureState.look.hebrew_font,
        latin_font: fixtureState.look.latin_font,
        line_height: fixtureState.look.line_height,
        column_ch: fixtureState.look.column_ch,
        ruler: fixtureState.look.ruler,
        show_addresses: fixtureState.look.show_addresses ?? false,
        contrast: fixtureState.look.contrast ?? "normal",
        still: fixtureState.look.still ?? false,
        show_link_counts: fixtureState.look.show_link_counts ?? false,
        shortcuts: [],
        fonts: [],
        share_bounds: fixtureState.share_bounds,
      } as T;
    // **How the panes are arranged**, kept in memory for the same reason the
    // look settings below are: out here there is no session to write to, and a
    // control that quietly does nothing is worse than one that refuses. These
    // three change nothing but the shape of `fixtureState.workspace`, which is
    // a tree this file is already holding.
    //
    // `girsa_app::workspace` is the authority and this is a second reading of
    // it, the same way `open_set` above re-derives the open set — so the rules
    // that matter are restated rather than referred to: pre-order for which
    // divider, and the ratio inverts when the halves change places because it
    // is the **first** child's share.
    case "set_ratio":
    case "turn_split":
    case "swap_split": {
      const tab = fixtureState.workspace.tabs[fixtureState.workspace.active];
      const split = tab ? atSplit(tab.layout, Number(args?.split ?? 0)) : null;
      if (!split) return false as T;
      if (cmd === "set_ratio") {
        const [low, high] = fixtureState.share_bounds;
        split.ratio = Math.min(high, Math.max(low, Number(args?.ratio ?? split.ratio)));
      } else if (cmd === "turn_split") {
        split.axis = split.axis === "vertical" ? "horizontal" : "vertical";
      } else {
        const held = split.first;
        split.first = split.second;
        split.second = held;
        split.ratio = 1000 - split.ratio;
      }
      keep();
      return true as T;
    }
    case "move_tab": {
      const tabs = fixtureState.workspace.tabs;
      const from = Number(args?.from ?? -1);
      const to = Number(args?.to ?? -1);
      if (from < 0 || to < 0 || from >= tabs.length || to >= tabs.length || from === to) {
        return false as T;
      }
      const watching = tabs[fixtureState.workspace.active]?.focused;
      const [carried] = tabs.splice(from, 1);
      if (carried) tabs.splice(to, 0, carried);
      const now = tabs.findIndex((t) => t.focused === watching);
      if (now >= 0) fixtureState.workspace.active = now;
      keep();
      return true as T;
    }
    // The settings that are purely about **how the page looks**, kept in memory
    // so the browser build can be looked at with them changed.
    //
    // They used to fall through to `default: undefined`, so every one of them
    // did exactly nothing out here — the size buttons, the pointing, both
    // languages, the theme, the fonts. That is the same defect as the one the
    // reader met in the shell (`calc` throwing the size away), in the build
    // whose entire purpose is *looking at the window*: a control that does
    // nothing teaches whoever is looking that the control does nothing.
    //
    // Only these. Anything that writes to a layer, an index or a document still
    // refuses out loud, because out here there is nothing to write to.
    case "set_pointing":
      fixtureState.pointing = (args?.pointing as Pointing) ?? "full";
      keep();
      return undefined as T;
    case "set_text_size":
      fixtureState.text_size = Math.min(250, Math.max(60, Number(args?.percent ?? 100)));
      keep();
      return undefined as T;
    case "set_mefarshim_size":
      fixtureState.mefarshim_size = Math.min(250, Math.max(60, Number(args?.percent ?? 100)));
      keep();
      return undefined as T;
    case "set_showing":
      fixtureState.showing = (args?.showing as Showing) ?? "fixed";
      keep();
      return undefined as T;
    case "set_shemos":
      fixtureState.shemos = (args?.shemos as Shemos) ?? "as-written";
      keep();
      return undefined as T;
    // The luach is arithmetic over a fixed epoch and needs no corpus at all,
    // which is exactly why the browser build cannot do it: the arithmetic is in
    // Rust and there is no Rust out here. Refused rather than faked — a daf
    // this file invented would be a wrong daf on a screen somebody is looking
    // at to decide whether the feature works.
    case "luach":
      throw new Error("the luach is the shell's");
    case "convert_date":
    case "life_event":
      throw new Error("the date converter is the shell's");
    // The dictionaries are files at the corpus root and there is no corpus out
    // here. *No file* is the honest answer and is exactly what a shelf without
    // one says; nothing is invented.
    case "dictionary_lookup":
      return {
        kind: args?.kind,
        word: args?.word,
        key: args?.word,
        answer: { state: "no_file" },
      } as T;
    // The shiurim converter is arithmetic in Rust, as the date converter is.
    // There is no Rust out here and a table written in the browser shim would
    // be a second answer to what an amah is.
    case "measure_units":
    case "measure_convert":
      throw new Error("the shiurim converter is the shell's");
    // Same: the fold that makes `שהחיינו` match `שֶׁהֶחֱיָנוּ` is in Rust, and a
    // second one written here would be a second answer to *what matches*.
    case "sefer_find":
      return { places: [], total: 0, chips: [], refused: null } as T;
    case "find_here_chip":
      return undefined as T;
    // What is one word, and where a highlight came from in the sefer as it is
    // written, are both answered by the tokenizer and by `Shown`, in Rust. A
    // word lit by a rule written out here would be lit by a second rule.
    // Refused out loud rather than answered with nothing: *this word is said
    // in no place* is a claim about the shelf, and out here there is no shelf.
    case "sefer_word":
    case "sefer_said":
      throw new Error("one word and its places are the shell's");
    case "commentators": {
      const view = await json<CommentatorsView>("/dev/commentators.json").catch(
        (): CommentatorsView => ({ people: [], anonymous: 0, unplaced: 0 }),
      );
      const typed = String(args?.typed ?? "").trim();
      if (!typed) return view as T;
      return {
        ...view,
        people: view.people.filter((row) =>
          [row.name, row.en_name ?? "", ...row.also_called].some((s) => s.includes(typed)),
        ),
      } as T;
    }
    case "concordance":
      throw new Error("the concordance is the shell's");
    // Printing needs the run of the section, and which lines those are is a
    // question about the whole sefer — the fixtures are a few hundred lines of
    // it. Refused, like the search.
    case "sefer_sheet":
    case "sefer_sheet_range":
      throw new Error("printing is the shell's");
    case "save_report":
      throw new Error("saving a report is the shell's");
    // The fixtures hold a few hundred lines of two seforim and the links panel
    // out here draws whatever `dev-fixtures` wrote. No words to quote: the rows
    // keep the sefer and the place, which is what they had before.
    case "link_words":
      return [] as T;
    // What is kept for a shelf is a file in your own layer, and there is no
    // layer out here. Refused out loud: a button that appeared to keep them
    // would be the browser build teaching whoever is looking that it works.
    case "keep_mefarshim":
    case "forget_mefarshim":
    case "mefarshim_choices":
    case "mefarshim_profiles":
    case "choose_mefarshim":
      throw new Error("keeping mefarshim for a shelf is the shell's");
    // An arrangement is a thing the session holds and there is no session out
    // here — the browser build's workspace is a fixture. An empty list is the
    // honest answer: no desks have been named, because none can be.
    case "desks":
      return [] as T;
    // The browser build is a page served off a disk; there is no version of it
    // to be behind.
    case "check_for_update":
    case "open_releases":
      throw new Error("checking for a newer Girsa is the shell's");
    // Plugins are a folder under the reader's personal layer and a package on
    // their disk; the browser preview has neither.
    case "plugins":
      return [] as T;
    case "plugin_install":
    case "plugin_set_enabled":
    case "plugin_remove":
      throw new Error("installing plugins is the shell's");
    case "plugin_store":
      throw new Error("the plugin store is the shell's");
    // The browser build has no shelf build to read markers from, and no tool
    // to run: no markers is the honest standing, and a refresh is refused.
    case "library_update":
      return { between: false, steps: [] } as T;
    case "refresh_library":
      throw new Error("refreshing the library is the shell's");
    case "plugin_store_install":
      throw new Error("installing plugins is the shell's");
    case "plugin_run":
      throw new Error("running plugins is the shell's");
    // The scope is the shell's: it lives beside the index, and there is no
    // index out here. An empty one is the honest answer — the whole shelf —
    // rather than a panel that looks editable and forgets every click.
    case "find_scope":
    case "find_scope_set":
    case "find_scope_folder":
    case "find_scope_drop":
      return { said: "", steps: [], everything: true, seforim: 0, shelf: 0 } as T;
    // Search is the shell's. The fixtures are static JSON written by
    // `dev-fixtures`, and a search index is neither static nor small — so the
    // browser says which of the two it is looking at rather than showing an
    // empty result list that reads as a corpus with nothing in it.
    case "find":
      return {
        header: "",
        note: null,
        hits: [],
        arranged: { best_form: [], groups: [], best_groups: [], works: [], forms: [], forms_more: 0 },
        total: 0,
        page: 1,
        pages: 0,
        facets: null,
        chips: [],
        offers: [],
        mistyped: null,
        refused:
          say("browserSearch"),
        landing: null,
        picked: "regular",
        semantic: null,
        fell_back: null,
      } as T;
    // The semantic lane in a browser build: **off, and saying so.** It cannot
    // be anything else — there is no model and no personal layer out here — and
    // the one wrong answer that would matter is a lane that looked available.
    //
    // The sentence is `girsa_lane::coverage::NOTHING_YET`, which is Rust and
    // cannot be imported here. It was typed out twice below, a fourth copy of a
    // string whose entire purpose is that there is one of it; it is now one
    // constant, and `the_rules_this_repository_wrote_down.rs` compares it to
    // the Rust.
    case "lane_state":
      return {
        state: "off",
        enabled: false,
        available: false,
        vectors_persisted: null,
        needs_full_reindex: [],
        said: null,
        coverage: NOTHING_YET,
        model: null,
        may_fetch: false,
        everything: false,
        chosen: [],
        outside: 0,
        other_model: [],
        offer: {
          name: "BEREL 3.0",
          by: "dicta-il",
          licence: "Apache-2.0",
          about: "https://huggingface.co/dicta-il/BEREL_2.0",
          what: "BERT Embeddings for Rabbinic-Encoded Language",
          bytes: 742_923_190,
        },
      } as T;
    case "lane_ask":
      // Every field the interface declares, because `as T` hides an omission
      // from tsc and the browser preview then drew *undefined* paragraphs
      // where the measured and shortlisted sentences belong.
      return {
        label: "adjacent — found by meaning rather than by these words",
        measured:
          "works on a line you half remember, poorly on a question, and it does not pasken",
        near: [],
        coverage: NOTHING_YET,
        shortlisted: null,
        refused: say("browserLane"),
      } as T;
    default:
      return undefined as T;
  }
}

/**
 * The `which`th split of a layout, counting the way a pre-order walk meets
 * them — `girsa_app::workspace::Layout::at_split`, and `layout.ts` draws the
 * dividers in the same order.
 */
function atSplit(
  layout: Layout,
  which: number,
  counting = { next: 0 },
): Extract<Layout, { kind: "split" }> | null {
  if (layout.kind !== "split") return null;
  if (counting.next === which) return layout;
  counting.next += 1;
  return atSplit(layout.first, which, counting) ?? atSplit(layout.second, which, counting);
}

/** The window `open_sefer` sends — `A_WINDOW` in the shell. */
const A_WINDOW = 600;

/** One fixture text, read once and held. */
async function loadFixtureText(key: string): Promise<Text> {
  if (!texts.has(key)) texts.set(key, await json<Text>(`/dev/text-${key}.json`));
  const held = texts.get(key);
  if (!held) throw new Error(`no fixture text for ${key}`);
  return held;
}

/** A fixture text with as much of its pointing as the reader has on. */
function pointed(text: Text): Text {
  const pointing = fixtureState?.pointing ?? "full";
  if (pointing === "full") return text;
  return {
    ...text,
    lines: text.lines.map((l) => ({
      ...l,
      runs: l.runs.map((r) => ({ ...r, text: withoutMarks(r.text, pointing) })),
    })),
  };
}

function flatten(slug: string): string {
  return slug.replace(/\//g, "_");
}

// Only ever used by the browser fixtures, and only because a static file cannot
// call into Rust. The shell strips marks in `girsa-app::display`, which is the
// one implementation the app itself uses.
function withoutMarks(text: string, pointing: Pointing): string {
  // The mark block, less the four code points inside it that separate words —
  // maqaf, paseq, sof pasuq and nun hafukha. Deleting a maqaf would join two
  // words into one on the page.
  //
  // Two ranges now, because there are three settings: `nikud` takes off the
  // te'amim alone (U+0591-U+05AF, plus meteg and the two dots), and `plain`
  // takes off everything. The Rust is `girsa_app::session::Pointing::draws`,
  // and this is the browser's copy of it for a build with no Rust to ask.
  if (pointing === "nikud") {
    return text.replace(/[֑-ֽׅ֯ׄ]/gu, "");
  }
  return text.replace(/[֑-ׇֽֿׁׂׅׄ]/g, "");
}
