// The `shell` settings (#233; `docs/ui-architecture.md` §7) — types only.
//
// There is one shell, the ribbon, and what the writer can change about it is
// small: whether it is collapsed to its tab row (Ctrl+F1), what they added to
// Quick Access beside the fixed save, undo and redo, and their own ribbon (§8).
// None of it changes what an action is or which key runs it.
//
// # Where the rules went
//
// The defaults (`SHELL_DEFAULTS`), the field-by-field reader (`readShell`) and
// the ribbon's id/name/item rules (`readRibbon`) were TypeScript copies of
// `ksav-settings`'s schema. They are in Rust now — `ShellSettings`,
// `RibbonLayout`, `Writer::read_ksav` and `read_ribbon_file` — and reach the
// window already made whole in the boot snapshot; an imported ribbon file asks
// the same Rust reader through the `settings` service. What remains here is the
// shape those answers have, which the type checker needs and nothing runs.

export interface ShellSettings {
  /** The ribbon shows only its tab row; a tab opens over the page and closes after one command. */
  collapsed: boolean;
  /** The actions the writer added to Quick Access, after the fixed save, undo and redo. */
  quick: string[];
  /** The writer's own ribbon (§8). Absent is the default ribbon of §5; reset deletes it. */
  ribbon?: RibbonLayout;
}

/** One button: which action, and whether it is on the face or behind `⋯`. */
export interface RibbonItem {
  action: string;
  face: boolean;
}

export interface RibbonGroup {
  /** A default group's id, or `user:<id>` for one the writer made. */
  id: string;
  /** Set when renamed or made by the writer; a default group's name otherwise follows `lang`. */
  name?: string;
  items: RibbonItem[];
}

export interface RibbonTab {
  /** A built-in tab id, or `user:<id>`. */
  id: string;
  /** The built-in tabs this one is, or merges — where a later version's new commands land. */
  from?: string[];
  name?: string;
  hidden?: boolean;
  groups: RibbonGroup[];
}

export interface RibbonLayout {
  version: 1;
  tabs: RibbonTab[];
  /** Every action id that existed when it was saved: what is *not* here is new. */
  known: string[];
}
