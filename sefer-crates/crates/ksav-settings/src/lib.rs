//! The writer's preferences — Ksav's settings fields — in the one session
//! schema.
//!
//! # Why its own crate
//!
//! The schema is read by both applications and by the browser build. Girsa's
//! `Session` lives in `girsa-app`, which depends on the corpus, the search
//! index, the lanes and the link graph; the Ksav-only build and the wasm build
//! may link none of those. So the writer's half lives here, with serde and
//! serde_json as its only dependencies, and `girsa-app` borrows it for its
//! `writer` block. A change to a default, a bound or a migration is one edit in
//! one crate, and every shell — the desktop one that injects a boot snapshot,
//! the browser one that asks wasm — reads the same answer.
//!
//! Everything in this crate is that one statement:
//!
//! - [`Writer`] holds every field of Ksav's `Settings` interface, typed, with
//!   Ksav's own `DEFAULTS` as its [`Default`];
//! - [`Writer::sane`] is the one clamp for every number Ksav let a reader change
//!   — the bounds the features used to apply at the point of use
//!   (`zoom.clamp`, `docs.historyLimits`, `docs.autoInterval`, …);
//! - [`Writer::read_ksav`] reads an existing `ksav.settings` blob field by field
//!   with the migrations Ksav's `loadSettings` ran (`layout: "page"` →
//!   `pageView`, top-level page fields rescued into `newDocument`, the retired
//!   `previewSide`/`previewFrac` dropped, `shell` made whole), so an existing
//!   writer's blob loads with the same effective values;
//! - [`Snapshot`] is that same reader as the flat object Ksav's TypeScript
//!   view expects, with `lang`, `theme` and `keybindings` included;
//! - [`read_ksav_blob`] turns a stored `ksav.settings` string into a snapshot
//!   or the reason it could not, and [`ReaderSession`] reads and patches the
//!   `writer`, `interface`, `look.theme` and `keys` parts of the one
//!   `session.json` while keeping every other field Girsa wrote.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

// ------------------------------------------------------------------ the words
//
// Spelled once, here, because this crate may not depend on `girsa-corpus`
// (see the crate header). Same shape as `girsa_corpus::spelled`.
macro_rules! spelled {
    ($t:ident { $($variant:ident => $word:literal),+ $(,)? }) => {
        impl $t {
            /// Every variant and the word it is written as, in declared order.
            pub const SPELLINGS: &'static [(Self, &'static str)] =
                &[$((Self::$variant, $word)),+];

            /// What this is called — in a file, on a button, and in a test.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $word),+
                }
            }

            /// Read back what [`Self::as_str`] wrote.
            #[must_use]
            pub fn named(word: &str) -> Option<Self> {
                match word {
                    $($word => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }

        impl ::serde::Serialize for $t {
            fn serialize<S: ::serde::Serializer>(&self, into: S) -> Result<S::Ok, S::Error> {
                into.serialize_str(self.as_str())
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $t {
            fn deserialize<D: ::serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
                let word = <::std::string::String as ::serde::Deserialize>::deserialize(from)?;
                Self::named(&word)
                    .ok_or_else(|| <D::Error as ::serde::de::Error>::unknown_variant(
                        &word,
                        &[$($word),+],
                    ))
            }
        }
    };
}

// ------------------------------------------------------------------ the words
//
// Every closed set of words Ksav wrote into its blob, spelled once with
// `spelled!` so the file and the code cannot disagree.

/// Where the outline, notes and marks panels sit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PanelPlacement {
    #[default]
    Float,
    Pane,
}
spelled!(PanelPlacement {
    Float => "float",
    Pane => "pane",
});

/// What a plain click on a tag's opening `[` selects.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ClickSelectsTag {
    Body,
    #[default]
    Whole,
}
spelled!(ClickSelectsTag {
    Body => "body",
    Whole => "whole",
});

/// When the tab strip is on screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TabStrip {
    #[default]
    Always,
    Auto,
    Never,
}
spelled!(TabStrip {
    Always => "always",
    Auto => "auto",
    Never => "never",
});

/// Whether the context strip reserves its band above the page or floats over it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ContextStrip {
    #[default]
    Reserved,
    Floating,
}
spelled!(ContextStrip {
    Reserved => "reserved",
    Floating => "floating",
});

/// Where a revealed spot lands in the pane it is revealed in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ClickTarget {
    #[default]
    Match,
    Keep,
}
spelled!(ClickTarget {
    Match => "match",
    Keep => "keep",
});

/// Which panes a panel row takes you to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum OutlineJump {
    #[default]
    Source,
    Preview,
    Both,
}
spelled!(OutlineJump {
    Source => "source",
    Preview => "preview",
    Both => "both",
});

/// What happens to the arrangement you are standing in when you open a document.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum OpenIn {
    Reuse,
    NewTab,
    #[default]
    Current,
}
spelled!(OpenIn {
    Reuse => "reuse",
    NewTab => "newTab",
    Current => "current",
});

/// What Backspace/Delete onto a note marker does.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NoteDelete {
    #[default]
    TwoStep,
    Immediate,
}
spelled!(NoteDelete {
    TwoStep => "twoStep",
    Immediate => "immediate",
});

/// What the caret steps over in the source (#126).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SourceMotions {
    #[default]
    Raw,
    Semantic,
}
spelled!(SourceMotions {
    Raw => "raw",
    Semantic => "semantic",
});

/// Where two linked panes line up.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SyncMatch {
    #[default]
    Direction,
    Top,
    Middle,
    Bottom,
}
spelled!(SyncMatch {
    Direction => "direction",
    Top => "top",
    Middle => "middle",
    Bottom => "bottom",
});

/// How the preview keeps up with the writing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PreviewDelay {
    #[default]
    Live,
    Relaxed,
    Manual,
}
spelled!(PreviewDelay {
    Live => "live",
    Relaxed => "relaxed",
    Manual => "manual",
});

/// Which document a search reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SearchScope {
    #[default]
    Source,
    Preview,
    Both,
}
spelled!(SearchScope {
    Source => "source",
    Preview => "preview",
    Both => "both",
});

/// Where a note's prose sits in the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteBodyHome {
    Inline,
    File,
    Section,
    Companion,
}
spelled!(NoteBodyHome {
    Inline => "inline",
    File => "file",
    Section => "section",
    Companion => "companion",
});

/// Modal editing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EditingMode {
    #[default]
    Default,
    Vim,
    Emacs,
}
spelled!(EditingMode {
    Default => "default",
    Vim => "vim",
    Emacs => "emacs",
});

/// What a tab that is not on screen does about its page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TabCompile {
    #[default]
    Keep,
    Idle,
    OnSwitch,
}
spelled!(TabCompile {
    Keep => "keep",
    Idle => "idle",
    OnSwitch => "onSwitch",
});

/// Where typewriter scrolling parks the caret line.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TypewriterAnchor {
    Upper,
    #[default]
    Center,
    Lower,
}
spelled!(TypewriterAnchor {
    Upper => "upper",
    Center => "center",
    Lower => "lower",
});

/// A document's direction, as a page setup states it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Direction {
    #[default]
    Rtl,
    Ltr,
}
spelled!(Direction {
    Rtl => "rtl",
    Ltr => "ltr",
});

/// Which engine prints a document (BACKENDS.md Q1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Engine {
    #[default]
    Typst,
    Latex,
    Context,
}
spelled!(Engine {
    Typst => "typst",
    Latex => "latex",
    Context => "context",
});

/// What an export does with a construct its engine cannot print.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Unprintable {
    #[default]
    Stop,
    Omit,
}
spelled!(Unprintable {
    Stop => "stop",
    Omit => "omit",
});

// -------------------------------------------------------------- the page setup

/// The page setup a **new** document starts with (Ksav's `newDocument`).
///
/// Ksav's `PageSetup` is a `Partial<Pick<DocConfig, PAGE_FIELDS>>`: every field
/// is optional, and absent means *the writer has not said* — which is why
/// everything here is an [`Option`] and why the names are snake_case: these are
/// the document's own field names, exactly as `DOC_DEFAULTS` spells them.
///
/// It is the *page setup* subset only. Ksav's `Settings` no longer extends
/// `DocConfig`, and the fields about the person (theme, zoom, spell-check) live
/// on [`Writer`] rather than here.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PageSetup {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_pt: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin_cm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dir: Option<Direction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub numbering: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub justify: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_align: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_spacing_em: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub para_spacing_em: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_line_indent_em: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_numbers: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paper: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_width_cm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_height_cm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hebrew_numbering: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin_top_cm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin_bottom_cm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin_inner_cm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin_outer_cm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gutter_cm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub two_sided: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header_even: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header_odd: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer_even: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer_odd: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_align: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reserve_overflow: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes_region_cm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_lines_warn: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_lines_refuse: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keywords: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pdf_standard: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pdf_tagged: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub engine: Option<Engine>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unprintable: Option<Unprintable>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prevent_orphans: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub continuous: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub separate_volume: Option<bool>,
}

// ----------------------------------------------------------------- the shell

/// The ribbon's state (#233): collapsed to its tab row, what the reader added
/// to Quick Access, and their own ribbon.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShellSettings {
    pub collapsed: bool,
    pub quick: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ribbon: Option<RibbonLayout>,
}

/// One button in a ribbon: which action, and whether it is on the face or
/// behind `⋯`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RibbonItem {
    pub action: String,
    pub face: bool,
}

/// One group in a ribbon.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RibbonGroup {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub items: Vec<RibbonItem>,
}

/// One tab in the reader's own ribbon.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RibbonTab {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    pub groups: Vec<RibbonGroup>,
}

/// The writer's own ribbon: the tabs, and every action that existed when it was
/// saved. There is no field naming a menu, and there must never be one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RibbonLayout {
    pub version: u8,
    pub tabs: Vec<RibbonTab>,
    pub known: Vec<String>,
}

/// A remembered place on screen, in pixels from the viewport's top-left.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

// ---------------------------------------------------------------- the numbers

/// The smallest zoom — half size (`zoom.ts`'s `MIN`).
pub const SMALLEST_ZOOM: f64 = 0.5;
/// The largest — double (`zoom.ts`'s `MAX`).
pub const LARGEST_ZOOM: f64 = 2.0;
/// What a zoom this file cannot read falls back to (`zoom.ts`'s `DEFAULT`).
pub const DEFAULT_ZOOM: f64 = 1.0;
/// The fewest restore points a document keeps (`docs.ts`'s `historyLimits`).
pub const SMALLEST_SNAPSHOTS: i32 = 1;
/// The most.
pub const LARGEST_SNAPSHOTS: i32 = 500;
/// How many snapshots a document keeps when the reader has not said.
pub const DEFAULT_SNAPSHOTS: i32 = 50;
/// The smallest history ceiling, in MB (`docs.ts`'s `historyLimits`).
pub const SMALLEST_HISTORY_MB: f64 = 0.25;
/// The largest.
pub const LARGEST_HISTORY_MB: f64 = 200.0;
/// The history ceiling when the reader has not said: two megabytes.
pub const DEFAULT_HISTORY_MB: f64 = 2.0;
/// The shortest gap between automatic snapshots, in minutes.
pub const SMALLEST_SNAPSHOT_MINUTES: i32 = 1;
/// The longest.
pub const LARGEST_SNAPSHOT_MINUTES: i32 = 60;
/// How many snapshots a document keeps when the reader has not said.
pub const DEFAULT_SNAPSHOT_MINUTES: i32 = 3;
/// One step of a zoom, in tenths. The drawer's spinner and Ctrl+= share it.
pub const ZOOM_STEP: f64 = 0.1;
/// The slowest and fastest floating-surface wheel multiplier the drawer offers.
///
/// Not a clamp on what is stored: `wheelDistance` used any positive number and
/// clamping a stored 9 would change an effective value. These are the row's
/// bounds, and the same numbers the settings snapshot carries to the view.
pub const SLOWEST_SCROLL_SPEED: f64 = 0.25;
pub const FASTEST_SCROLL_SPEED: f64 = 4.0;
pub const SCROLL_SPEED_STEP: f64 = 0.05;

const QUICK_MAX: usize = 16;
const NAME_MAX: usize = 80;

// ------------------------------------------------------------------ the writer

/// The writer's preferences: every field of Ksav's `Settings`, typed.
///
/// [`Default`] is written out rather than derived, one line per field, so that
/// each default is a decision somebody made and can be read in one place —
/// exactly the rule the session states for its own. The values
/// are Ksav's `DEFAULTS`, and the optional fields Ksav's blob simply omitted are
/// given the value the feature that reads them treated *absent* as: absence and
/// the default mean the same thing to the writer, so the schema says the default.
///
/// The three fields that answer a question `Session`
/// already has a field for are **not** here: Ksav's `lang`, `theme` and
/// `keybindings` are the session's `interface`, `look.theme` and `keys`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Writer {
    /// The page setup a **new** document starts with.
    ///
    /// Only what differs from the shipped defaults: a writer who has never
    /// pressed *set as default* stores nothing at all.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_document: Option<PageSetup>,
    /// The window's arrangement, until merge step 2 moves the tree into the
    /// session. An opaque value here on purpose: the pane tree owns its shape.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub panes: Option<serde_json::Value>,
    /// The tab strip: every arrangement and which one is showing. Opaque for the
    /// same reason `panes` is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tabs: Option<serde_json::Value>,
    /// The writer's named layouts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub named_layouts: Option<serde_json::Value>,
    /// Whether the outline, notes and marks panels float over the document or
    /// take a pane of their own.
    pub panel_placement: PanelPlacement,
    /// Whether the source pane is dressed as a sheet of paper.
    pub page_view: bool,
    /// The **preview's** zoom (the name is Ksav's: settings are stored by key).
    pub zoom: f64,
    /// The **source's** zoom.
    pub source_zoom: f64,
    /// Fit the page to the preview pane.
    pub fit_width: bool,
    /// The outline panel.
    pub outline: bool,
    /// The notes pane.
    pub notes_pane: bool,
    /// The marks pane.
    pub marks_pane: bool,
    /// The on-screen nikud bar (Ksav's toolbar, not Girsa's corpus pointing).
    pub nikud: bool,
    /// Bracket/word autocomplete in the editor.
    pub autocomplete: bool,
    /// Close a bracket when one is opened.
    pub auto_pair_brackets: bool,
    /// Close a quote when one is opened.
    pub auto_pair_quotes: bool,
    /// Draw the whitespace that is not prose.
    pub show_whitespace: bool,
    /// What a plain click on a tag's opening `[` selects.
    pub click_selects_tag: ClickSelectsTag,
    /// The indent view.
    pub indent_view: bool,
    /// How far to dim every line outside the caret's tag, 0–100.
    pub dim_outside_tag: i32,
    /// The minimap.
    pub minimap: bool,
    /// Paint problems and spellings in the minimap.
    pub minimap_colors: bool,
    /// Where the writer put the minimap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimap_at: Option<Point>,
    /// Spaces of indent per level.
    pub indent_amount: i32,
    /// Bodies below this many words are left alone.
    pub indent_min_words: i32,
    /// Share of the pane width the indent may use, 0–100.
    pub indent_percent: i32,
    /// Reopen a menubar menu scrolled where it was left.
    pub keep_menu_position: bool,
    /// The ribbon: which shell is drawn and how.
    pub shell: ShellSettings,
    /// Let the context strip appear in plain prose.
    pub prose_strip: bool,
    /// Whether the context strip reserves its band above the page or floats over it.
    pub context_strip: ContextStrip,
    /// The spell-checker.
    pub spellcheck: bool,
    /// Check the words inside comments and folds as well.
    pub spellcheck_comments: bool,
    /// Which halves of the bundled Hebrew dictionary to check against.
    pub spell_modern_hebrew: bool,
    /// The Torah half of the dictionary.
    pub spell_talmudic_hebrew: bool,
    /// When the tab strip is on screen.
    pub tab_strip: TabStrip,
    /// Whether two linked panes scroll together.
    pub sync_scroll: bool,
    /// Whether moving the caret scrolls the preview to the caret's line.
    pub follow_caret: bool,
    /// How long one compile may take, in seconds. `None` is *ask this build*.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compile_budget_s: Option<f64>,
    /// Whether clicking in the source reveals that spot in the preview.
    pub click_to_preview: bool,
    /// Whether clicking the preview puts the caret on the word clicked.
    pub click_to_source: bool,
    /// Where a revealed spot lands in the pane it is revealed in.
    pub click_target: ClickTarget,
    /// Which panes a panel row takes you to.
    pub outline_jump: OutlineJump,
    /// What happens to the arrangement when a document is opened.
    pub open_in: OpenIn,
    /// What Backspace/Delete onto a note marker does.
    pub note_delete: NoteDelete,
    /// What the caret steps over in the source: every character or just prose.
    pub source_motions: SourceMotions,
    /// Where two linked panes line up.
    pub sync_match: SyncMatch,
    /// How far a pane must move before its partner follows, in pixels.
    pub sync_dead_zone: i32,
    /// How long after the last movement the follow settles, in milliseconds.
    pub sync_settle_ms: i32,
    /// Whether the settle happens at all.
    pub sync_exact: bool,
    /// How the preview keeps up: as you type, once you stop, or when you say.
    pub preview_delay: PreviewDelay,
    /// Which document a search reads.
    pub search_scope: SearchScope,
    /// Whether a search tells `A` from `a`.
    pub search_case_sensitive: bool,
    /// Whether a siman or se'if series renumbers itself when out of order.
    pub renumber_auto: bool,
    /// Whether an automatic renumber says that it happened.
    pub renumber_report: bool,
    /// Keep the deferred bodies in one block per apparatus.
    pub defer_grouped: bool,
    /// How many restore points one document keeps.
    pub max_snapshots: i32,
    /// How much room they may take, in MB. The name is Ksav's, capitals and all.
    #[serde(rename = "maxHistoryMB")]
    pub max_history_mb: f64,
    /// Write back to the bound file on a timer, not only on Ctrl+S.
    pub autosave_file: bool,
    /// Take a snapshot on a timer, or leave the history to the writer's hand.
    pub auto_snapshot: bool,
    /// Minutes between automatic snapshots.
    pub auto_snapshot_minutes: i32,
    /// The writer's `#let` definitions, prepended at compile.
    pub custom_commands: String,
    /// `abbrev = expansion` per line, expanded on Tab.
    pub snippets: String,
    /// The name that goes on this person's review comments.
    pub reviewer: String,
    /// Where a note's prose sits in the file. `None` falls back to
    /// [`Writer::defer_note_bodies`], which is the older two-answer spelling of
    /// the same question and still read ([`Writer::body_home`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note_body_home: Option<NoteBodyHome>,
    /// How a sorted commentary's own notes are numbered: `reserve` or `append`.
    /// This and the three below are what the sort dialog was last answered with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_interweave: Option<String>,
    /// Whether a sort also copies the base text's headings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_headings: Option<bool>,
    /// Which heading levels that copy takes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_heading_levels: Option<String>,
    /// How far down the copied headings are demoted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_heading_shift: Option<i64>,
    /// The two-answer spelling of `note_body_home`, still written and still read.
    pub defer_note_bodies: bool,
    /// Per destination, where that kind of note's prose is written.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub note_body_placement: BTreeMap<String, NoteBodyHome>,
    /// Per-operation hydra key overrides.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub hydra_keys: BTreeMap<String, String>,
    /// Recorded macros. Opaque: the macro recorder owns its shape.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub macros: Option<serde_json::Value>,
    /// Modal editing, for the people who cannot type without it.
    pub editing_mode: EditingMode,
    /// What a tab that is not on screen does about its page.
    pub tab_compile: TabCompile,
    /// How fast the floating surfaces follow a wheel, as a multiple of native.
    pub scroll_speed: f64,
    /// Dim everything but the paragraph being written.
    pub focus_mode: bool,
    /// Keep the caret line vertically centred.
    pub typewriter: bool,
    /// Where typewriter scrolling parks the caret line.
    pub typewriter_anchor: TypewriterAnchor,
    /// Ask GitHub once a day whether there is a newer release.
    pub check_updates: bool,
}

impl Default for Writer {
    fn default() -> Self {
        Self {
            new_document: None,
            panes: None,
            tabs: None,
            named_layouts: None,
            panel_placement: PanelPlacement::Float,
            page_view: false,
            zoom: DEFAULT_ZOOM,
            source_zoom: DEFAULT_ZOOM,
            fit_width: true,
            outline: false,
            notes_pane: false,
            marks_pane: false,
            nikud: false,
            autocomplete: true,
            auto_pair_brackets: true,
            auto_pair_quotes: false,
            show_whitespace: false,
            click_selects_tag: ClickSelectsTag::Whole,
            indent_view: false,
            dim_outside_tag: 55,
            minimap: false,
            minimap_colors: false,
            minimap_at: None,
            indent_amount: 2,
            indent_min_words: 4,
            indent_percent: 50,
            keep_menu_position: false,
            shell: ShellSettings::default(),
            prose_strip: false,
            context_strip: ContextStrip::Reserved,
            spellcheck: true,
            spellcheck_comments: false,
            spell_modern_hebrew: true,
            spell_talmudic_hebrew: true,
            tab_strip: TabStrip::Always,
            sync_scroll: true,
            follow_caret: true,
            compile_budget_s: None,
            click_to_preview: true,
            click_to_source: true,
            click_target: ClickTarget::Match,
            outline_jump: OutlineJump::Source,
            open_in: OpenIn::Current,
            note_delete: NoteDelete::TwoStep,
            source_motions: SourceMotions::Raw,
            sync_match: SyncMatch::Direction,
            sync_dead_zone: 6,
            sync_settle_ms: 150,
            sync_exact: true,
            preview_delay: PreviewDelay::Live,
            search_scope: SearchScope::Source,
            search_case_sensitive: false,
            renumber_auto: true,
            renumber_report: true,
            defer_grouped: false,
            max_snapshots: DEFAULT_SNAPSHOTS,
            max_history_mb: DEFAULT_HISTORY_MB,
            autosave_file: true,
            auto_snapshot: true,
            auto_snapshot_minutes: 3,
            custom_commands: String::new(),
            snippets: String::new(),
            reviewer: String::new(),
            note_body_home: None,
            linked_interweave: None,
            linked_headings: None,
            linked_heading_levels: None,
            linked_heading_shift: None,
            defer_note_bodies: false,
            note_body_placement: BTreeMap::new(),
            hydra_keys: BTreeMap::new(),
            macros: None,
            editing_mode: EditingMode::Default,
            tab_compile: TabCompile::Keep,
            scroll_speed: 1.0,
            focus_mode: false,
            typewriter: false,
            typewriter_anchor: TypewriterAnchor::Center,
            check_updates: true,
        }
    }
}

impl Writer {
    /// Where a note's prose sits, the two spellings answered once.
    ///
    /// `note_body_home` is the three-answer (and four, with `companion`) form
    /// and wins; `defer_note_bodies` is the two-answer form a writer who set it
    /// before the third answer existed still has. This is `bodyHome()` in
    /// Ksav's `noteschooser.ts`.
    #[must_use]
    pub fn body_home(&self) -> NoteBodyHome {
        self.note_body_home.unwrap_or(if self.defer_note_bodies {
            NoteBodyHome::File
        } else {
            NoteBodyHome::Inline
        })
    }

    /// Keep every number inside what the feature that reads it can mean.
    ///
    /// The one place, run by the session's `sane` on load and on
    /// write. Each bound is the one the feature itself applied before this
    /// module existed — `zoom.clamp` in `zoom.ts`, `historyLimits` and
    /// `autoInterval` in `docs.ts`, `Math.max(0, …)` in `panescroll.ts` — moved
    /// here so a hand-edited file is clamped where it is read rather than in
    /// every feature that reads it.
    ///
    /// `scroll_speed` is deliberately only checked for *usable*, not clamped to
    /// the panel's row bounds: `wheelDistance` treats a non-finite or
    /// non-positive speed as native (1) and uses any positive number as given,
    /// so a stored 6 was 6 and clamping it here would change an effective value.
    #[must_use]
    pub fn sane(mut self) -> Self {
        self.zoom = sane_zoom(self.zoom);
        self.source_zoom = sane_zoom(self.source_zoom);
        self.dim_outside_tag = self.dim_outside_tag.clamp(0, 100);
        self.indent_amount = self.indent_amount.clamp(1, 8);
        self.indent_min_words = self.indent_min_words.clamp(0, 40);
        self.indent_percent = self.indent_percent.clamp(10, 90);
        self.sync_dead_zone = self.sync_dead_zone.clamp(0, 60);
        self.sync_settle_ms = self.sync_settle_ms.clamp(0, 2_000);
        self.auto_snapshot_minutes = self
            .auto_snapshot_minutes
            .clamp(SMALLEST_SNAPSHOT_MINUTES, LARGEST_SNAPSHOT_MINUTES);
        self.max_snapshots = self
            .max_snapshots
            .clamp(SMALLEST_SNAPSHOTS, LARGEST_SNAPSHOTS);
        self.max_history_mb = sane_history_mb(self.max_history_mb);
        self.scroll_speed = sane_scroll_speed(self.scroll_speed);
        self.compile_budget_s = self.compile_budget_s.filter(|s| s.is_finite() && *s > 0.0);
        self
    }
}

/// A zoom inside half-size..double, rounded to a hundredth as `zoom.clamp` did.
fn sane_zoom(z: f64) -> f64 {
    if !z.is_finite() {
        return DEFAULT_ZOOM;
    }
    let bounded = z.clamp(SMALLEST_ZOOM, LARGEST_ZOOM);
    (bounded * 100.0).round() / 100.0
}

/// A history ceiling inside a quarter megabyte..200 MB.
fn sane_history_mb(mb: f64) -> f64 {
    if !mb.is_finite() {
        return DEFAULT_HISTORY_MB;
    }
    mb.clamp(SMALLEST_HISTORY_MB, LARGEST_HISTORY_MB)
}

/// A scroll speed a wheel event can use: positive and finite, or native.
fn sane_scroll_speed(speed: f64) -> f64 {
    if speed.is_finite() && speed > 0.0 {
        speed
    } else {
        1.0
    }
}

// ---------------------------------------------------------- reading the blob

/// A JSON object, field by field, as Ksav's `loadSettings` read it.
type Raw = serde_json::Map<String, serde_json::Value>;

/// One value as an object, if it is one.
fn object(value: Option<&serde_json::Value>) -> Option<&Raw> {
    value.and_then(serde_json::Value::as_object)
}

/// A stored boolean, or `None` for absent or another type.
///
/// Every reader below is field by field and type-checked: one hand-edited or
/// out-of-date field costs that field and not the rest of the file. That is the
/// rule `readShell` already stated in Ksav, and it is what keeps a wrong-typed
/// field from turning an existing writer's whole blob into the defaults.
fn boolean(raw: &Raw, key: &str) -> Option<bool> {
    raw.get(key).and_then(serde_json::Value::as_bool)
}

/// A stored string, or `None` for absent or another type.
pub fn text<'a>(raw: &'a Raw, key: &str) -> Option<&'a str> {
    raw.get(key).and_then(serde_json::Value::as_str)
}

/// A stored number, or `None` for absent or another type.
fn numeric(raw: &Raw, key: &str) -> Option<f64> {
    raw.get(key).and_then(serde_json::Value::as_f64)
}

/// A stored number rounded to a whole one, kept wide so [`Writer::sane`] can
/// clamp it rather than serde refusing the file.
fn integral(raw: &Raw, key: &str) -> Option<i32> {
    numeric(raw, key).map(|n| n.round().clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32)
}

/// A stored number as a `u32`, for the page setup's `columns` and
/// `line_numbers`.
fn whole_u32(raw: &Raw, key: &str) -> Option<u32> {
    numeric(raw, key).map(|n| n.round().clamp(0.0, f64::from(u32::MAX)) as u32)
}

/// An array of strings, or `None` when the value is not one.
fn string_list(value: Option<&serde_json::Value>) -> Option<Vec<String>> {
    let list = value?.as_array()?;
    let mut out = Vec::new();
    for item in list {
        out.push(item.as_str()?.to_string());
    }
    Some(out)
}

/// A point in the shape Ksav stores `minimapAt` in.
fn point(raw: &Raw, key: &str) -> Option<Point> {
    let p = object(raw.get(key))?;
    Some(Point {
        x: numeric(p, "x")?,
        y: numeric(p, "y")?,
    })
}

/// The compile budget: a stored number, positive and finite.
///
/// `loadSettings` type-checked `compileBudgetS` against its number shape and
/// dropped anything else, so a string — even one holding a number — never
/// reached `compiletime.ts`. `usable`'s own string coercion was for the meta
/// tag and the desktop shell, not for the stored preference. The positivity
/// check is [`Writer::sane`].
fn budget(raw: &Raw) -> Option<f64> {
    numeric(raw, "compileBudgetS")
}

/// The per-destination note body map.
fn placement_map(value: Option<&serde_json::Value>) -> BTreeMap<String, NoteBodyHome> {
    let mut out = BTreeMap::new();
    if let Some(map) = object(value) {
        for (dest, home) in map {
            if let Some(home) = home.as_str().and_then(NoteBodyHome::named) {
                out.insert(dest.clone(), home);
            }
        }
    }
    out
}

/// A table of strings keyed by name (`hydraKeys`).
fn key_map(value: Option<&serde_json::Value>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if let Some(map) = object(value) {
        for (name, chord) in map {
            if let Some(chord) = chord.as_str() {
                out.insert(name.clone(), chord.to_string());
            }
        }
    }
    out
}

/// Ksav's `keybindings`: action id → the combination that replaces the default.
///
/// This is the session's own `keys`, which is the same table under the name
/// Girsa gave it: *only the ones the reader changed*.
pub fn read_keybindings(raw: &Raw) -> BTreeMap<String, String> {
    key_map(raw.get("keybindings"))
}

/// Whether `pageView` is on, including the one-time migration of the retired
/// `layout`.
///
/// `layout: "page"` was the one value of the old three-way `layout` that still
/// meant something — `pageView` — so a blob that said it and has no `pageView`
/// of its own keeps that answer once. `layout: "one"` meant nothing by then.
/// `layout`, `previewSide` and `previewFrac` are dropped rather than carried
/// forever.
fn page_view(raw: &Raw) -> bool {
    match raw.get("pageView") {
        Some(serde_json::Value::Bool(on)) => *on,
        // `loadSettings` dropped a wrong-typed `pageView` before the migration
        // looked at it, so it counts as absent here as well: a blob with
        // `pageView: "yes"` and `layout: "page"` still migrates to on.
        _ => text(raw, "layout") == Some("page"),
    }
}

/// The page setup a new document starts with: the stored `newDocument`, or the
/// old top-level page fields rescued into it.
///
/// A settings blob written before page setup stopped living in the app settings
/// has the page fields at its top level. They meant *what a new document starts
/// like*, so that is where they go, and the top-level copies are dropped (this
/// struct has no such fields).
fn new_document(raw: &Raw) -> Option<PageSetup> {
    match raw.get("newDocument") {
        // Ksav rescued the old top-level page fields only when `newDocument`
        // was absent or `null`. Any other falsy value (`false`, `""`, `0`)
        // was still something the writer had stored, and it suppressed the
        // rescue, so it must not fall through to the top-level fields here.
        None | Some(serde_json::Value::Null) => read_page_setup(raw),
        Some(value) => object(Some(value)).and_then(read_page_setup),
    }
}

/// A page setup read out of somebody's JSON, field by field and type-checked.
///
/// This is Ksav's `readPageSetup`: a field that fails its type check is dropped
/// rather than the whole setup, and no keys at all is `None`. The difference is
/// that a field is checked against the type this schema holds for it rather
/// than against the shipped default's JavaScript `typeof`.
fn read_page_setup(src: &Raw) -> Option<PageSetup> {
    let setup = PageSetup {
        font: text(src, "font").map(str::to_string),
        size_pt: numeric(src, "size_pt"),
        margin_cm: numeric(src, "margin_cm"),
        dir: text(src, "dir").and_then(Direction::named),
        numbering: boolean(src, "numbering"),
        justify: boolean(src, "justify"),
        text_align: text(src, "text_align").map(str::to_string),
        line_spacing_em: numeric(src, "line_spacing_em"),
        para_spacing_em: numeric(src, "para_spacing_em"),
        first_line_indent_em: numeric(src, "first_line_indent_em"),
        columns: whole_u32(src, "columns"),
        line_numbers: whole_u32(src, "line_numbers"),
        paper: text(src, "paper").map(str::to_string),
        page_width_cm: numeric(src, "page_width_cm"),
        page_height_cm: numeric(src, "page_height_cm"),
        hebrew_numbering: boolean(src, "hebrew_numbering"),
        header: text(src, "header").map(str::to_string),
        footer: text(src, "footer").map(str::to_string),
        margin_top_cm: numeric(src, "margin_top_cm"),
        margin_bottom_cm: numeric(src, "margin_bottom_cm"),
        margin_inner_cm: numeric(src, "margin_inner_cm"),
        margin_outer_cm: numeric(src, "margin_outer_cm"),
        gutter_cm: numeric(src, "gutter_cm"),
        two_sided: boolean(src, "two_sided"),
        header_even: text(src, "header_even").map(str::to_string),
        header_odd: text(src, "header_odd").map(str::to_string),
        footer_even: text(src, "footer_even").map(str::to_string),
        footer_odd: text(src, "footer_odd").map(str::to_string),
        head_align: text(src, "head_align").map(str::to_string),
        reserve_overflow: text(src, "reserve_overflow").map(str::to_string),
        notes_region_cm: numeric(src, "notes_region_cm"),
        max_lines_warn: numeric(src, "max_lines_warn"),
        max_lines_refuse: numeric(src, "max_lines_refuse"),
        title: text(src, "title").map(str::to_string),
        author: text(src, "author").map(str::to_string),
        keywords: string_list(src.get("keywords")),
        pdf_standard: text(src, "pdf_standard").map(str::to_string),
        pdf_tagged: boolean(src, "pdf_tagged"),
        engine: text(src, "engine").and_then(Engine::named),
        unprintable: text(src, "unprintable").and_then(Unprintable::named),
        prevent_orphans: boolean(src, "prevent_orphans"),
        continuous: boolean(src, "continuous"),
        separate_volume: boolean(src, "separate_volume"),
    };
    if setup == PageSetup::default() {
        None
    } else {
        Some(setup)
    }
}

/// The stored `shell` value, made whole — Ksav's `readShell`.
///
/// Field by field, so one hand-edited or out-of-date field costs that field and
/// not the rest. Anything that is not an object is the defaults.
fn read_shell(value: Option<&serde_json::Value>) -> ShellSettings {
    let Some(raw) = object(value) else {
        return ShellSettings::default();
    };
    let ribbon = read_ribbon(raw.get("ribbon"));
    let mut quick: Vec<String> = Vec::new();
    if let Some(serde_json::Value::Array(items)) = raw.get("quick") {
        for item in items {
            let Some(q) = item.as_str() else { continue };
            if q.is_empty() || q.encode_utf16().count() > 200 {
                continue;
            }
            if quick.iter().any(|have| have == q) {
                continue;
            }
            quick.push(q.to_string());
            if quick.len() == QUICK_MAX {
                break;
            }
        }
    }
    ShellSettings {
        collapsed: boolean(raw, "collapsed").unwrap_or(false),
        quick,
        ribbon,
    }
}

/// A stored ribbon, made whole — Ksav's `readRibbon`.
///
/// A bad part costs that part: a tab with a broken group keeps its other
/// groups, a group with a junk item keeps its other items, a duplicate id or
/// action is dropped, and anything that is not a version-1 layout is no ribbon
/// at all. Whether an action *exists* is version migration's question, not
/// this reader's.
fn read_ribbon(value: Option<&serde_json::Value>) -> Option<RibbonLayout> {
    let raw = object(value)?;
    if raw.get("version").and_then(serde_json::Value::as_f64) != Some(1.0) {
        return None;
    }
    let list = raw.get("tabs")?.as_array()?;
    let mut tabs: Vec<RibbonTab> = Vec::new();
    for entry in list {
        let Some(tab) = object(Some(entry)) else {
            continue;
        };
        let Some(id) = text(tab, "id").filter(|id| ribbon_id(id)) else {
            continue;
        };
        if tabs.iter().any(|have| have.id == id) {
            continue;
        }
        let from = match tab.get("from") {
            Some(serde_json::Value::Array(names)) => Some(
                names
                    .iter()
                    .filter_map(serde_json::Value::as_str)
                    .filter(|name| !name.is_empty() && name.bytes().all(|b| b.is_ascii_lowercase()))
                    .map(str::to_string)
                    .collect::<Vec<_>>(),
            ),
            _ => None,
        };
        let name = text(tab, "name")
            .map(short_name)
            .filter(|name| !name.is_empty());
        let hidden = boolean(tab, "hidden").filter(|on| *on);
        let groups = match tab.get("groups") {
            Some(serde_json::Value::Array(groups)) => read_groups(groups),
            _ => Vec::new(),
        };
        tabs.push(RibbonTab {
            id: id.to_string(),
            from,
            name,
            hidden,
            groups,
        });
    }
    let mut known: Vec<String> = Vec::new();
    if let Some(serde_json::Value::Array(names)) = raw.get("known") {
        for entry in names {
            let Some(name) = entry.as_str() else { continue };
            if !known.iter().any(|have| have == name) {
                known.push(name.to_string());
            }
        }
    }
    Some(RibbonLayout {
        version: 1,
        tabs,
        known,
    })
}

fn read_groups(list: &[serde_json::Value]) -> Vec<RibbonGroup> {
    let mut groups: Vec<RibbonGroup> = Vec::new();
    for entry in list {
        let Some(group) = object(Some(entry)) else {
            continue;
        };
        let Some(id) = text(group, "id").filter(|id| ribbon_id(id)) else {
            continue;
        };
        if groups.iter().any(|have| have.id == id) {
            continue;
        }
        let name = text(group, "name")
            .map(short_name)
            .filter(|name| !name.is_empty());
        let items = read_items(group.get("items"));
        groups.push(RibbonGroup {
            id: id.to_string(),
            name,
            items,
        });
    }
    groups
}

fn read_items(value: Option<&serde_json::Value>) -> Vec<RibbonItem> {
    let mut items: Vec<RibbonItem> = Vec::new();
    let Some(list) = value.and_then(serde_json::Value::as_array) else {
        return items;
    };
    for entry in list {
        let Some(item) = object(Some(entry)) else {
            continue;
        };
        let Some(action) = text(item, "action")
            .filter(|action| !action.is_empty() && action.encode_utf16().count() <= 200)
        else {
            continue;
        };
        if items.iter().any(|have| have.action == action) {
            continue;
        }
        items.push(RibbonItem {
            action: action.to_string(),
            face: boolean(item, "face").unwrap_or(false),
        });
    }
    items
}

/// A ribbon name: trimmed and cut to eighty characters.
fn short_name(name: &str) -> String {
    name.trim().chars().take(NAME_MAX).collect()
}

/// A ribbon id: a built-in tab's `[a-z][a-zA-Z]*`, or one the writer made,
/// `user:` followed by 1–64 of `[A-Za-z0-9-]`.
fn ribbon_id(id: &str) -> bool {
    if let Some(rest) = id.strip_prefix("user:") {
        return (1..=64).contains(&rest.len())
            && rest.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    }
    let mut chars = id.chars();
    match chars.next() {
        Some(first) if first.is_ascii_lowercase() => chars.all(|c| c.is_ascii_alphabetic()),
        _ => false,
    }
}

impl Writer {
    /// Read a stored `ksav.settings` object into this schema.
    ///
    /// The migrations Ksav's `loadSettings` ran are here, once: `layout:
    /// "page"` → `pageView`, the top-level page fields rescued into
    /// `newDocument`, `previewSide`/`previewFrac` dropped, `shell` made whole.
    /// Every field is read by name and type, with its shipped default as the
    /// fallback for absent or wrong-typed, so the effective values are what
    /// Ksav's reader produced for a well-formed blob.
    ///
    /// The three fields the session already holds — `lang`, `theme` and
    /// `keybindings` — are read by
    /// `Session::from_ksav_settings`, which owns the merged
    /// schema; this function reads everything else.
    pub fn read_ksav(raw: &Raw) -> Self {
        let d = Self::default();
        Self {
            new_document: new_document(raw),
            panes: raw.get("panes").filter(|v| v.is_object()).cloned(),
            tabs: raw.get("tabs").filter(|v| v.is_object()).cloned(),
            named_layouts: raw.get("namedLayouts").filter(|v| v.is_array()).cloned(),
            panel_placement: text(raw, "panelPlacement")
                .and_then(PanelPlacement::named)
                .unwrap_or(d.panel_placement),
            page_view: page_view(raw),
            zoom: numeric(raw, "zoom").unwrap_or(d.zoom),
            source_zoom: numeric(raw, "sourceZoom").unwrap_or(d.source_zoom),
            fit_width: boolean(raw, "fitWidth").unwrap_or(d.fit_width),
            outline: boolean(raw, "outline").unwrap_or(d.outline),
            notes_pane: boolean(raw, "notesPane").unwrap_or(d.notes_pane),
            marks_pane: boolean(raw, "marksPane").unwrap_or(d.marks_pane),
            nikud: boolean(raw, "nikud").unwrap_or(d.nikud),
            autocomplete: boolean(raw, "autocomplete").unwrap_or(d.autocomplete),
            auto_pair_brackets: boolean(raw, "autoPairBrackets").unwrap_or(d.auto_pair_brackets),
            auto_pair_quotes: boolean(raw, "autoPairQuotes").unwrap_or(d.auto_pair_quotes),
            show_whitespace: boolean(raw, "showWhitespace").unwrap_or(d.show_whitespace),
            click_selects_tag: text(raw, "clickSelectsTag")
                .and_then(ClickSelectsTag::named)
                .unwrap_or(d.click_selects_tag),
            indent_view: boolean(raw, "indentView").unwrap_or(d.indent_view),
            dim_outside_tag: integral(raw, "dimOutsideTag").unwrap_or(d.dim_outside_tag),
            minimap: boolean(raw, "minimap").unwrap_or(d.minimap),
            minimap_colors: boolean(raw, "minimapColors").unwrap_or(d.minimap_colors),
            minimap_at: point(raw, "minimapAt"),
            indent_amount: integral(raw, "indentAmount").unwrap_or(d.indent_amount),
            indent_min_words: integral(raw, "indentMinWords").unwrap_or(d.indent_min_words),
            indent_percent: integral(raw, "indentPercent").unwrap_or(d.indent_percent),
            keep_menu_position: boolean(raw, "keepMenuPosition").unwrap_or(d.keep_menu_position),
            shell: read_shell(raw.get("shell")),
            prose_strip: boolean(raw, "proseStrip").unwrap_or(d.prose_strip),
            context_strip: text(raw, "contextStrip")
                .and_then(ContextStrip::named)
                .unwrap_or(d.context_strip),
            spellcheck: boolean(raw, "spellcheck").unwrap_or(d.spellcheck),
            spellcheck_comments: boolean(raw, "spellcheckComments")
                .unwrap_or(d.spellcheck_comments),
            spell_modern_hebrew: boolean(raw, "spellModernHebrew").unwrap_or(d.spell_modern_hebrew),
            spell_talmudic_hebrew: boolean(raw, "spellTalmudicHebrew")
                .unwrap_or(d.spell_talmudic_hebrew),
            tab_strip: text(raw, "tabStrip")
                .and_then(TabStrip::named)
                .unwrap_or(d.tab_strip),
            sync_scroll: boolean(raw, "syncScroll").unwrap_or(d.sync_scroll),
            follow_caret: boolean(raw, "followCaret").unwrap_or(d.follow_caret),
            compile_budget_s: budget(raw),
            click_to_preview: boolean(raw, "clickToPreview").unwrap_or(d.click_to_preview),
            click_to_source: boolean(raw, "clickToSource").unwrap_or(d.click_to_source),
            click_target: text(raw, "clickTarget")
                .and_then(ClickTarget::named)
                .unwrap_or(d.click_target),
            outline_jump: text(raw, "outlineJump")
                .and_then(OutlineJump::named)
                .unwrap_or(d.outline_jump),
            open_in: text(raw, "openIn")
                .and_then(OpenIn::named)
                .unwrap_or(d.open_in),
            note_delete: text(raw, "noteDelete")
                .and_then(NoteDelete::named)
                .unwrap_or(d.note_delete),
            source_motions: text(raw, "sourceMotions")
                .and_then(SourceMotions::named)
                .unwrap_or(d.source_motions),
            sync_match: text(raw, "syncMatch")
                .and_then(SyncMatch::named)
                .unwrap_or(d.sync_match),
            sync_dead_zone: integral(raw, "syncDeadZone").unwrap_or(d.sync_dead_zone),
            sync_settle_ms: integral(raw, "syncSettleMs").unwrap_or(d.sync_settle_ms),
            sync_exact: boolean(raw, "syncExact").unwrap_or(d.sync_exact),
            preview_delay: text(raw, "previewDelay")
                .and_then(PreviewDelay::named)
                .unwrap_or(d.preview_delay),
            search_scope: text(raw, "searchScope")
                .and_then(SearchScope::named)
                .unwrap_or(d.search_scope),
            search_case_sensitive: boolean(raw, "searchCaseSensitive")
                .unwrap_or(d.search_case_sensitive),
            renumber_auto: boolean(raw, "renumberAuto").unwrap_or(d.renumber_auto),
            renumber_report: boolean(raw, "renumberReport").unwrap_or(d.renumber_report),
            defer_grouped: boolean(raw, "deferGrouped").unwrap_or(d.defer_grouped),
            max_snapshots: integral(raw, "maxSnapshots").unwrap_or(d.max_snapshots),
            max_history_mb: numeric(raw, "maxHistoryMB").unwrap_or(d.max_history_mb),
            autosave_file: boolean(raw, "autosaveFile").unwrap_or(d.autosave_file),
            auto_snapshot: boolean(raw, "autoSnapshot").unwrap_or(d.auto_snapshot),
            auto_snapshot_minutes: integral(raw, "autoSnapshotMinutes")
                .unwrap_or(d.auto_snapshot_minutes),
            custom_commands: text(raw, "customCommands")
                .map(str::to_string)
                .unwrap_or_default(),
            snippets: text(raw, "snippets")
                .map(str::to_string)
                .unwrap_or_default(),
            reviewer: text(raw, "reviewer")
                .map(str::to_string)
                .unwrap_or_default(),
            note_body_home: text(raw, "noteBodyHome").and_then(NoteBodyHome::named),
            linked_interweave: text(raw, "linkedInterweave")
                .filter(|v| matches!(*v, "reserve" | "append"))
                .map(str::to_string),
            linked_headings: raw
                .get("linkedHeadings")
                .and_then(serde_json::Value::as_bool),
            linked_heading_levels: text(raw, "linkedHeadingLevels").map(str::to_string),
            linked_heading_shift: raw
                .get("linkedHeadingShift")
                .and_then(serde_json::Value::as_i64),
            defer_note_bodies: boolean(raw, "deferNoteBodies").unwrap_or(d.defer_note_bodies),
            note_body_placement: placement_map(raw.get("noteBodyPlacement")),
            hydra_keys: key_map(raw.get("hydraKeys")),
            macros: raw.get("macros").filter(|v| v.is_array()).cloned(),
            editing_mode: text(raw, "editingMode")
                .and_then(EditingMode::named)
                .unwrap_or(d.editing_mode),
            tab_compile: text(raw, "tabCompile")
                .and_then(TabCompile::named)
                .unwrap_or(d.tab_compile),
            scroll_speed: numeric(raw, "scrollSpeed").unwrap_or(d.scroll_speed),
            focus_mode: boolean(raw, "focusMode").unwrap_or(d.focus_mode),
            typewriter: boolean(raw, "typewriter").unwrap_or(d.typewriter),
            typewriter_anchor: text(raw, "typewriterAnchor")
                .and_then(TypewriterAnchor::named)
                .unwrap_or(d.typewriter_anchor),
            check_updates: boolean(raw, "checkUpdates").unwrap_or(d.check_updates),
        }
    }
}

// ------------------------------------------------- the writer block's keys

/// The camelCase names of every field this build's [`Writer`] owns in the
/// session file.
///
/// A key outside this list is unknown to this build: it is left where it is
/// when Ksav writes the writer block back (#79). A key inside it that is absent
/// from the serialized writer is removed, which is how a cleared optional field
/// still goes away.
pub const WRITER_FIELDS: &[&str] = &[
    "newDocument",
    "panes",
    "tabs",
    "namedLayouts",
    "panelPlacement",
    "pageView",
    "zoom",
    "sourceZoom",
    "fitWidth",
    "outline",
    "notesPane",
    "marksPane",
    "nikud",
    "autocomplete",
    "autoPairBrackets",
    "autoPairQuotes",
    "showWhitespace",
    "clickSelectsTag",
    "indentView",
    "dimOutsideTag",
    "minimap",
    "minimapColors",
    "minimapAt",
    "indentAmount",
    "indentMinWords",
    "indentPercent",
    "keepMenuPosition",
    "shell",
    "proseStrip",
    "contextStrip",
    "spellcheck",
    "spellcheckComments",
    "spellModernHebrew",
    "spellTalmudicHebrew",
    "tabStrip",
    "syncScroll",
    "followCaret",
    "compileBudgetS",
    "clickToPreview",
    "clickToSource",
    "clickTarget",
    "outlineJump",
    "openIn",
    "noteDelete",
    "sourceMotions",
    "syncMatch",
    "syncDeadZone",
    "syncSettleMs",
    "syncExact",
    "previewDelay",
    "searchScope",
    "searchCaseSensitive",
    "renumberAuto",
    "renumberReport",
    "deferGrouped",
    "maxSnapshots",
    "maxHistoryMB",
    "autosaveFile",
    "autoSnapshot",
    "autoSnapshotMinutes",
    "customCommands",
    "snippets",
    "reviewer",
    "noteBodyHome",
    "linkedInterweave",
    "linkedHeadings",
    "linkedHeadingLevels",
    "linkedHeadingShift",
    "deferNoteBodies",
    "noteBodyPlacement",
    "hydraKeys",
    "macros",
    "editingMode",
    "tabCompile",
    "scrollSpeed",
    "focusMode",
    "typewriter",
    "typewriterAnchor",
    "checkUpdates",
];

/// Keys an older Ksav wrote in the writer block that this build migrates or
/// drops, so a save does not carry them forward as if they were unknown
/// future fields.
const RETIRED_WRITER_FIELDS: &[&str] = &[
    "layout",
    "previewSide",
    "previewFrac",
    // Top-level page setup fields rescued into `newDocument`.
    "font",
    "size_pt",
    "margin_cm",
    "dir",
    "numbering",
    "justify",
    "text_align",
    "line_spacing_em",
    "para_spacing_em",
    "first_line_indent_em",
    "columns",
    "line_numbers",
    "paper",
    "page_width_cm",
    "page_height_cm",
    "hebrew_numbering",
    "header",
    "footer",
    "margin_top_cm",
    "margin_bottom_cm",
    "margin_inner_cm",
    "margin_outer_cm",
    "gutter_cm",
    "two_sided",
    "header_even",
    "header_odd",
    "footer_even",
    "footer_odd",
    "head_align",
    "reserve_overflow",
    "notes_region_cm",
    "max_lines_warn",
    "max_lines_refuse",
    "title",
    "author",
    "keywords",
    "pdf_standard",
    "pdf_tagged",
    "engine",
    "unprintable",
    "prevent_orphans",
    "continuous",
    "separate_volume",
];

/// Whether a value in a known writer field is one the strict schema would
/// refuse — the values [`Writer::read_ksav`] falls back to the default for.
fn writer_field_refused(key: &str, value: &serde_json::Value) -> bool {
    match key {
        // These four are opaque and `read_ksav` keeps only the right shape.
        "panes" | "tabs" => !value.is_null() && !value.is_object(),
        "namedLayouts" | "macros" => !value.is_null() && !value.is_array(),
        // The compile budget is the one field read as a number or a string
        // holding one; anything else is the fallback.
        "compileBudgetS" => match value {
            serde_json::Value::Null => false,
            serde_json::Value::Number(_) => false,
            serde_json::Value::String(s) => s.trim().parse::<f64>().is_err(),
            _ => true,
        },
        _ => {
            let mut one = serde_json::Map::new();
            one.insert(key.to_string(), value.clone());
            serde_json::from_value::<Writer>(serde_json::Value::Object(one)).is_err()
        }
    }
}

/// Read the `writer` member of a session file field by field.
///
/// A member that is not an object costs the writer block and nothing else; a
/// known field with the wrong type or spelling costs that one field. The
/// returned list names what was discarded so the shell can keep the original
/// file aside. Unknown fields are neither read nor reported — they survive a
/// save (see [`ReaderSession::apply`]).
#[must_use]
pub fn read_writer_member(value: Option<&serde_json::Value>) -> (Writer, Vec<String>) {
    let Some(value) = value else {
        return (Writer::default(), Vec::new());
    };
    let Some(raw) = value.as_object() else {
        return (Writer::default(), vec!["writer".to_string()]);
    };
    let mut discarded = Vec::new();
    for (key, value) in raw {
        if WRITER_FIELDS.contains(&key.as_str()) && writer_field_refused(key, value) {
            discarded.push(format!("writer.{key}"));
        }
    }
    (Writer::read_ksav(raw), discarded)
}

/// The Ksav-owned values in a session body that this build would discard.
///
/// Empty when the body is fully readable or is not a JSON object at all (a
/// file that will not parse is handled by the caller as a whole). Used by the
/// shells' session loaders to keep the original file aside whenever a partial
/// read drops something (#80).
#[must_use]
pub fn session_discards(text: &str) -> Vec<String> {
    ReaderSession::from_session_json(text)
        .map(|session| session.discarded().to_vec())
        .unwrap_or_default()
}

// ------------------------------------------------------- the browser's shape

/// The interface language as Ksav wrote it: `"he"` or `"en"`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Interface {
    #[default]
    Hebrew,
    English,
}
spelled!(Interface {
    Hebrew => "he",
    English => "en",
});

/// The theme as Ksav wrote it: `"light"` or `"dark"`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    Light,
    Dark,
}
spelled!(Theme {
    Light => "light",
    Dark => "dark",
});

/// Every bound the settings view needs to draw its own rows and to step a
/// number, owned here so the view carries no copy of the rule.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rules {
    pub zoom_min: f64,
    pub zoom_max: f64,
    pub zoom_step: f64,
    pub zoom_default: f64,
    pub snapshots_min: i32,
    pub snapshots_max: i32,
    pub snapshots_default: i32,
    pub history_mb_min: f64,
    pub history_mb_max: f64,
    pub history_mb_default: f64,
    pub snapshot_minutes_min: i32,
    pub snapshot_minutes_max: i32,
    pub snapshot_minutes_default: i32,
    pub scroll_speed_min: f64,
    pub scroll_speed_max: f64,
    pub scroll_speed_step: f64,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            zoom_min: SMALLEST_ZOOM,
            zoom_max: LARGEST_ZOOM,
            zoom_step: ZOOM_STEP,
            zoom_default: DEFAULT_ZOOM,
            snapshots_min: SMALLEST_SNAPSHOTS,
            snapshots_max: LARGEST_SNAPSHOTS,
            snapshots_default: DEFAULT_SNAPSHOTS,
            history_mb_min: SMALLEST_HISTORY_MB,
            history_mb_max: LARGEST_HISTORY_MB,
            history_mb_default: DEFAULT_HISTORY_MB,
            snapshot_minutes_min: SMALLEST_SNAPSHOT_MINUTES,
            snapshot_minutes_max: LARGEST_SNAPSHOT_MINUTES,
            snapshot_minutes_default: DEFAULT_SNAPSHOT_MINUTES,
            scroll_speed_min: SLOWEST_SCROLL_SPEED,
            scroll_speed_max: FASTEST_SCROLL_SPEED,
            scroll_speed_step: SCROLL_SPEED_STEP,
        }
    }
}

/// Ksav's `Settings` object, flat: every [`Writer`] field plus the three
/// questions the two applications ask in common.
///
/// This is the shape the TypeScript view holds and the boot snapshot carries.
/// `lang`, `theme` and `keybindings` are not stored inside `writer` in the
/// session file — they are `Session::interface`, `Look::theme` and
/// `Session::keys` — so [`ReaderSession`] places them there on the way to disk
/// and gathers them back on the way in.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Snapshot {
    pub lang: Interface,
    pub theme: Theme,
    #[serde(flatten)]
    pub writer: Writer,
    pub keybindings: BTreeMap<String, String>,
}

/// What a shell hands the page before the application module runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Boot {
    pub settings: Snapshot,
    pub rules: Rules,
    /// Why a stored value could not be read, if it could not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure: Option<String>,
    /// Whether a legacy blob was written into the session file by this call.
    ///
    /// The desktop shell sets it after a successful migration save, which is
    /// what tells the page the old `localStorage` copy may be removed. A boot
    /// with nothing to migrate leaves it false.
    #[serde(default)]
    pub imported: bool,
}

impl Boot {
    /// A boot answer with nothing wrong to report.
    #[must_use]
    pub fn ok(settings: Snapshot) -> Self {
        Self {
            settings,
            rules: Rules::default(),
            failure: None,
            imported: false,
        }
    }

    /// Defaults and the reason the stored value was not read.
    #[must_use]
    pub fn unreadable(because: &str) -> Self {
        Self {
            settings: Snapshot::default(),
            rules: Rules::default(),
            failure: Some(format!(
                "your Ksav preferences would not read ({because}) — a fresh set is being shown"
            )),
            imported: false,
        }
    }
}

/// Read a `ksav.settings` blob — old or canonical — the way Ksav's
/// `loadSettings` did, or say why it could not.
///
/// The field-by-field reading and every migration are in [`Writer::read_ksav`];
/// this adds the three fields that live on the session in Girsa's schema and
/// runs the one clamp. A blob that is not JSON or not an object is an error, so
/// the shell can quarantine it and report it rather than quietly starting fresh.
///
/// # Errors
///
/// If the text is not JSON, is not an object, or is not readable as a settings
/// blob in the shape `Settings` declared.
pub fn read_ksav_blob(blob: &str) -> Result<Snapshot, String> {
    let value: serde_json::Value = serde_json::from_str(blob).map_err(|e| e.to_string())?;
    let serde_json::Value::Object(raw) = value else {
        return Err("stored preferences are not an object".to_string());
    };
    Ok(Snapshot {
        lang: match text(&raw, "lang") {
            Some("en") => Interface::English,
            _ => Interface::Hebrew,
        },
        theme: match text(&raw, "theme") {
            Some("dark") => Theme::Dark,
            _ => Theme::Light,
        },
        keybindings: read_keybindings(&raw),
        writer: Writer::read_ksav(&raw).sane(),
    })
}

/// Build the boot answer from an optional stored blob.
///
/// Absent or empty is a first run: Ksav wrote `localStorage.getItem(KEY) || "{}"`,
/// so an empty string and a missing key both mean the defaults and neither is a
/// failure.
#[must_use]
pub fn boot_from_blob(blob: Option<&str>) -> Boot {
    match blob {
        None | Some("") => Boot::ok(Snapshot::default()),
        Some(text) => match read_ksav_blob(text) {
            Ok(settings) => Boot::ok(settings),
            Err(why) => Boot::unreadable(&why),
        },
    }
}

/// A ribbon layout from an exported `ksav-ribbon` file, made whole.
///
/// The wrapper's `kind` is what tells an import from any other JSON; the layout
/// itself is read part by part by the same reader a stored setting uses.
#[must_use]
pub fn read_ribbon_file(text: &str) -> Option<RibbonLayout> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let object = value.as_object()?;
    if object.get("kind").and_then(serde_json::Value::as_str) != Some("ksav-ribbon") {
        return None;
    }
    read_ribbon(Some(&value))
}

// ---------------------------------------------------- the one session file

/// The names `Session` in `girsa-app` spells its own two fields with.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum GirsaInterface {
    #[default]
    Hebrew,
    English,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum GirsaTheme {
    #[default]
    System,
    Light,
    Dark,
}

/// Ksav's side of the one session file: the `writer` block, the interface
/// language, the theme and the key overrides, read from and written back into
/// a JSON object that also holds Girsa's fields.
///
/// It holds the whole root as [`serde_json::Value`] and replaces only its own
/// keys, so a field this build does not know about — written by a newer Girsa
/// or a newer Ksav — survives a Ksav save untouched. That is the same
/// round-trip property `Session::save` gives Girsa's own fields.
#[derive(Debug, Clone, PartialEq)]
pub struct ReaderSession {
    root: serde_json::Value,
    last: Snapshot,
    discarded: Vec<String>,
}

impl ReaderSession {
    /// A fresh session with no file yet.
    #[must_use]
    pub fn fresh() -> Self {
        Self {
            root: serde_json::Value::Object(serde_json::Map::new()),
            last: Snapshot::default(),
            discarded: Vec::new(),
        }
    }

    /// Read the Ksav slice out of a `session.json` body.
    ///
    /// Field by field, so a session written before a field existed opens the
    /// way Girsa opens it: absent means the shipped default. A wrong-typed
    /// `writer` field or a `writer` that is not an object costs only that field
    /// or block (the rest of the shared session — Girsa's workspace included —
    /// is kept), and [`Self::discarded`] names what was dropped so the shell can
    /// keep the original file aside (#80).
    ///
    /// # Errors
    ///
    /// If the text is not JSON or is not a JSON object.
    pub fn from_session_json(text: &str) -> Result<Self, String> {
        let root: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let root_object = root
            .as_object()
            .ok_or_else(|| "the session file is not a JSON object".to_string())?;
        let mut discarded = Vec::new();
        let (writer, writer_discarded) = read_writer_member(root_object.get("writer"));
        discarded.extend(writer_discarded);
        let interface = match root_object.get("interface") {
            None => GirsaInterface::Hebrew,
            Some(serde_json::Value::String(word)) => match word.as_str() {
                "hebrew" => GirsaInterface::Hebrew,
                "english" => GirsaInterface::English,
                _ => {
                    discarded.push("interface".to_string());
                    GirsaInterface::Hebrew
                }
            },
            Some(_) => {
                discarded.push("interface".to_string());
                GirsaInterface::Hebrew
            }
        };
        let theme = match root_object.get("look") {
            None => GirsaTheme::System,
            Some(serde_json::Value::Object(look)) => match look.get("theme") {
                None => GirsaTheme::System,
                Some(serde_json::Value::String(word)) => match word.as_str() {
                    "dark" => GirsaTheme::Dark,
                    "light" => GirsaTheme::Light,
                    "system" => GirsaTheme::System,
                    _ => {
                        discarded.push("look.theme".to_string());
                        GirsaTheme::System
                    }
                },
                Some(_) => {
                    discarded.push("look.theme".to_string());
                    GirsaTheme::System
                }
            },
            Some(_) => {
                discarded.push("look".to_string());
                GirsaTheme::System
            }
        };
        let mut keybindings = BTreeMap::new();
        match root_object.get("keys") {
            None => {}
            Some(serde_json::Value::Object(keys)) => {
                for (name, chord) in keys {
                    if let Some(chord) = chord.as_str() {
                        keybindings.insert(name.clone(), chord.to_string());
                    } else {
                        discarded.push(format!("keys.{name}"));
                    }
                }
            }
            Some(_) => discarded.push("keys".to_string()),
        }
        let last = Snapshot {
            lang: match interface {
                GirsaInterface::Hebrew => Interface::Hebrew,
                GirsaInterface::English => Interface::English,
            },
            theme: match theme {
                GirsaTheme::Dark => Theme::Dark,
                // Girsa's `system` has no Ksav spelling, and Ksav's shipped
                // default was light. `apply` notices when the writer never
                // changed it and leaves `look.theme` as `system` on disk.
                GirsaTheme::Light | GirsaTheme::System => Theme::Light,
            },
            writer: writer.sane(),
            keybindings,
        };
        Ok(Self {
            root,
            last,
            discarded,
        })
    }

    /// The Ksav fields of the session file that would not read and were
    /// replaced by their defaults. Empty when everything read.
    #[must_use]
    pub fn discarded(&self) -> &[String] {
        &self.discarded
    }

    /// The settings this session currently holds.
    #[must_use]
    pub fn snapshot(&self) -> Snapshot {
        self.last.clone()
    }

    /// Write a snapshot back into the session object, clamping as it goes, and
    /// return the settings as they were actually written.
    ///
    /// `writer` is replaced whole (it is this crate's schema); `interface`,
    /// `look.theme` and `keys` are only changed when the snapshot changed them,
    /// so a `system` theme Girsa wrote is not flattened to `light` by a Ksav
    /// save that had nothing to say about the theme.
    ///
    /// # Errors
    ///
    /// If the snapshot cannot be serialized — a JSON value that is not
    /// representable — which cannot happen for these types.
    pub fn apply(&mut self, next: Snapshot) -> Result<Snapshot, String> {
        let writer = next.writer.sane();
        let canonical = Snapshot {
            lang: next.lang,
            theme: next.theme,
            writer,
            keybindings: next.keybindings,
        };
        let root = self
            .root
            .as_object_mut()
            .ok_or_else(|| "the session root is not an object".to_string())?;
        // Replace only the fields this build owns inside `writer`, so a field
        // a newer Ksav wrote survives the save (#79), while a known optional
        // field the snapshot cleared is removed because it is no longer in the
        // serialized writer.
        let mut merged = root
            .get("writer")
            .and_then(serde_json::Value::as_object)
            .cloned()
            .unwrap_or_default();
        for key in WRITER_FIELDS.iter().chain(RETIRED_WRITER_FIELDS.iter()) {
            merged.remove(*key);
        }
        let written = serde_json::to_value(&canonical.writer).map_err(|e| e.to_string())?;
        if let serde_json::Value::Object(fields) = written {
            for (key, value) in fields {
                merged.insert(key, value);
            }
        }
        root.insert("writer".to_string(), serde_json::Value::Object(merged));
        root.insert(
            "interface".to_string(),
            serde_json::Value::String(
                match canonical.lang {
                    Interface::Hebrew => "hebrew",
                    Interface::English => "english",
                }
                .to_string(),
            ),
        );
        let existing_theme = root
            .get("look")
            .and_then(serde_json::Value::as_object)
            .and_then(|look| look.get("theme"))
            .and_then(serde_json::Value::as_str)
            .map(str::to_string);
        let change_theme = canonical.theme != self.last.theme || existing_theme.is_none();
        // Only make a new `look` object when there is not one already. A Girsa
        // session written before `theme` existed — or one whose look carries
        // only `line_height` and the like — is still an object; replacing it
        // with an empty one to add a theme threw away every other field the
        // reader had stored there.
        if !root.get("look").is_some_and(serde_json::Value::is_object) {
            root.insert(
                "look".to_string(),
                serde_json::Value::Object(serde_json::Map::new()),
            );
        }
        if change_theme {
            if let Some(look) = root
                .get_mut("look")
                .and_then(serde_json::Value::as_object_mut)
            {
                look.insert(
                    "theme".to_string(),
                    serde_json::Value::String(
                        match canonical.theme {
                            Theme::Light => "light",
                            Theme::Dark => "dark",
                        }
                        .to_string(),
                    ),
                );
            }
        }
        root.insert(
            "keys".to_string(),
            serde_json::to_value(&canonical.keybindings).map_err(|e| e.to_string())?,
        );
        self.last = canonical.clone();
        Ok(canonical)
    }

    /// The session file's text, pretty-printed as `Session::save` writes it.
    ///
    /// # Errors
    ///
    /// If the value cannot be serialized.
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(&self.root).map_err(|e| e.to_string())
    }
}

/// Lay the change *this* window made over the settings another window saved.
///
/// A window holds the session it read at boot and sends the whole snapshot back
/// on every change. Two windows therefore write whole snapshots built from the
/// same starting point, and the later write replaced the whole `writer` block —
/// so a shell handed back the value the other window had just changed. The
/// session file is one file shared by every window, and a preference lost to
/// whichever window saved last is the same bug the page-side hand-over had.
///
/// `base` is the snapshot this window started from, `next` is what it now wants,
/// and `disk` is the session as it currently stands on disk (read again just
/// before the write). Every field that differs between `base` and `next` is
/// taken from `next`; every field this window did not touch keeps the value on
/// disk. Compared as JSON objects, so a field added to the schema later is
/// carried without touching this function.
#[must_use]
pub fn merge_changes(base: &Snapshot, next: &Snapshot, disk: &Snapshot) -> Snapshot {
    let (Ok(base_value), Ok(next_value), Ok(mut disk_value)) = (
        serde_json::to_value(base),
        serde_json::to_value(next),
        serde_json::to_value(disk),
    ) else {
        return next.clone();
    };
    let (Some(base_obj), Some(next_obj), Some(disk_obj)) = (
        base_value.as_object(),
        next_value.as_object(),
        disk_value.as_object_mut(),
    ) else {
        return next.clone();
    };
    let mut names: BTreeSet<&str> = BTreeSet::new();
    names.extend(base_obj.keys().map(String::as_str));
    names.extend(next_obj.keys().map(String::as_str));
    for name in names {
        let before = base_obj.get(name);
        let after = next_obj.get(name);
        if before == after {
            continue;
        }
        match after {
            Some(value) => {
                disk_obj.insert(name.to_string(), value.clone());
            }
            None => {
                disk_obj.remove(name);
            }
        }
    }
    serde_json::from_value(disk_value).unwrap_or_else(|_| next.clone())
}

#[cfg(test)]
mod tests {
    // A panic in a test is a failure report. The workspace denies these in
    // library code, where a panic would take the reader's window with it.
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    /// Read a Ksav settings blob the way the merged session does: the blob's
    /// fields, then the one clamp.
    fn read(blob: &str) -> Writer {
        let value: serde_json::Value = serde_json::from_str(blob).expect("a json blob");
        let raw = value.as_object().expect("an object");
        Writer::read_ksav(raw).sane()
    }

    #[test]
    fn a_first_run_gets_the_shipped_defaults() {
        // Ksav's `DEFAULTS`, field by field. A first run, and a blob written
        // before a field existed, both land here.
        let w = read("{}");
        assert_eq!(w, Writer::default());
        assert_eq!(w.zoom, 1.0);
        assert_eq!(w.source_zoom, 1.0);
        assert!(w.fit_width);
        assert_eq!(w.dim_outside_tag, 55);
        assert_eq!(w.indent_amount, 2);
        assert_eq!(w.indent_min_words, 4);
        assert_eq!(w.indent_percent, 50);
        assert_eq!(w.sync_dead_zone, 6);
        assert_eq!(w.sync_settle_ms, 150);
        assert_eq!(w.auto_snapshot_minutes, 3);
        assert_eq!(w.max_snapshots, DEFAULT_SNAPSHOTS);
        assert_eq!(w.max_history_mb, DEFAULT_HISTORY_MB);
        assert_eq!(w.tab_strip, TabStrip::Always);
        assert_eq!(w.open_in, OpenIn::Current);
        assert_eq!(w.source_motions, SourceMotions::Raw);
        assert_eq!(w.context_strip, ContextStrip::Reserved);
        assert_eq!(w.outline_jump, OutlineJump::Source);
        assert_eq!(w.sync_match, SyncMatch::Direction);
        assert_eq!(w.editing_mode, EditingMode::Default);
        assert_eq!(w.typewriter_anchor, TypewriterAnchor::Center);
        assert_eq!(w.click_selects_tag, ClickSelectsTag::Whole);
        assert_eq!(w.shell, ShellSettings::default());
        assert_eq!(w.body_home(), NoteBodyHome::Inline);
    }

    #[test]
    fn a_stored_preference_comes_back_and_what_was_not_stored_falls_back() {
        let w = read(r#"{"editingMode":"emacs","theme":"dark","fitWidth":false}"#);
        assert_eq!(w.editing_mode, EditingMode::Emacs);
        assert!(!w.fit_width, "a false is not mistaken for absent");
        assert!(w.auto_snapshot, "what was not stored falls back");
        assert!(w.spellcheck);
    }

    #[test]
    fn a_bad_number_is_clamped_not_believed() {
        let w = read(
            r#"{
                "zoom": 99,
                "sourceZoom": 0.01,
                "dimOutsideTag": 900,
                "indentAmount": 99,
                "indentMinWords": -4,
                "indentPercent": 5,
                "syncDeadZone": 999,
                "syncSettleMs": 99999,
                "autoSnapshotMinutes": 0,
                "maxSnapshots": 100000,
                "maxHistoryMB": 1000,
                "scrollSpeed": -3,
                "compileBudgetS": 0
            }"#,
        );
        assert_eq!(w.zoom, LARGEST_ZOOM);
        assert_eq!(w.source_zoom, SMALLEST_ZOOM);
        assert_eq!(w.dim_outside_tag, 100);
        assert_eq!(w.indent_amount, 8);
        assert_eq!(w.indent_min_words, 0);
        assert_eq!(w.indent_percent, 10);
        assert_eq!(w.sync_dead_zone, 60);
        assert_eq!(w.sync_settle_ms, 2_000);
        assert_eq!(w.auto_snapshot_minutes, SMALLEST_SNAPSHOT_MINUTES);
        assert_eq!(w.max_snapshots, LARGEST_SNAPSHOTS);
        assert_eq!(w.max_history_mb, LARGEST_HISTORY_MB);
        assert_eq!(
            w.scroll_speed, 1.0,
            "an unusable speed is native, as wheelDistance took it"
        );
        assert_eq!(
            w.compile_budget_s, None,
            "an unusable budget is 'ask this build'"
        );
    }

    #[test]
    fn a_zoom_keeps_the_hundredths_the_panel_writes() {
        assert_eq!(read(r#"{"zoom": 1.234}"#).zoom, 1.23);
        assert_eq!(read(r#"{"sourceZoom": 1.25}"#).source_zoom, 1.25);
    }

    #[test]
    fn a_compile_budget_is_a_positive_number_or_nothing() {
        assert_eq!(
            read(r#"{"compileBudgetS": 45}"#).compile_budget_s,
            Some(45.0)
        );
        assert_eq!(
            read(r#"{"compileBudgetS": "45"}"#).compile_budget_s,
            None,
            "a stored string is the wrong type and is dropped as loadSettings did"
        );
        assert_eq!(read(r#"{"compileBudgetS": ""}"#).compile_budget_s, None);
        assert_eq!(read(r#"{"compileBudgetS": -2}"#).compile_budget_s, None);
    }

    #[test]
    fn the_old_page_view_migration_and_the_dropped_keys() {
        assert!(read(r#"{"layout": "page"}"#).page_view);
        assert!(!read(r#"{"layout": "one"}"#).page_view);
        assert!(!read(r#"{"layout": "page", "pageView": false}"#).page_view);
        assert!(!read(r#"{"previewSide": "right", "previewFrac": 0.3}"#).page_view);

        // A wrong-typed pageView was deleted by the type check before the
        // migration read it, so the migration still ran.
        assert!(read(r#"{"layout": "page", "pageView": "yes"}"#).page_view);
        assert!(read(r#"{"layout": "page", "pageView": null}"#).page_view);
        assert!(!read(r#"{"pageView": "yes"}"#).page_view);

        // The retired keys are not fields of this schema at all, so a round trip
        // cannot carry them.
        let w = read(r#"{"layout": "page", "previewSide": "right", "previewFrac": 0.3}"#);
        let body = serde_json::to_value(&w).expect("a writer serializes");
        assert!(body.get("layout").is_none());
        assert!(body.get("previewSide").is_none());
        assert!(body.get("previewFrac").is_none());
    }

    #[test]
    fn a_page_field_at_the_top_level_is_rescued_into_new_document() {
        let w =
            read(r#"{"theme":"dark","dir":"ltr","size_pt":13,"font":"David Libre","columns":2}"#);
        let page = w.new_document.clone().expect("rescued into newDocument");
        assert_eq!(page.dir, Some(Direction::Ltr));
        assert_eq!(page.size_pt, Some(13.0));
        assert_eq!(page.font.as_deref(), Some("David Libre"));
        assert_eq!(page.columns, Some(2));

        let body = serde_json::to_value(&w).expect("a writer serializes");
        assert!(
            body.get("dir").is_none(),
            "a page field is off the app settings"
        );
        assert!(body.get("size_pt").is_none());
    }

    #[test]
    fn only_an_absent_or_null_new_document_lets_the_old_page_fields_be_rescued() {
        for stored in ["false", "\"\"", "0", "[]", "{}"] {
            let blob = format!(r#"{{"dir":"ltr","newDocument":{stored}}}"#);
            assert_eq!(
                read(&blob).new_document,
                None,
                "newDocument {stored} suppresses the rescue, as loadSettings did"
            );
        }
        for absent in [r#"{"dir":"ltr"}"#, r#"{"dir":"ltr","newDocument":null}"#] {
            let page = read(absent)
                .new_document
                .expect("the top-level page fields are rescued");
            assert_eq!(page.dir, Some(Direction::Ltr));
        }
    }

    #[test]
    fn a_stored_new_document_is_read_field_by_field() {
        let w = read(
            r#"{"newDocument":{"size_pt":13,"paper":{},"title":"חבור","keywords":["א","ב"],"margin_top_cm":"2"}}"#,
        );
        let page = w.new_document.expect("a page setup");
        assert_eq!(page.size_pt, Some(13.0));
        assert_eq!(
            page.paper, None,
            "a wrong-typed field is dropped, not the setup"
        );
        assert_eq!(page.title.as_deref(), Some("חבור"));
        assert_eq!(page.keywords, Some(vec!["א".to_string(), "ב".to_string()]));
        assert_eq!(page.margin_top_cm, None);

        let w = read(r#"{"newDocument":{"paper":{}}}"#);
        assert_eq!(w.new_document, None, "no surviving keys is no setup");
    }

    #[test]
    fn a_stored_shell_is_made_whole_field_by_field() {
        assert_eq!(read("{}").shell, ShellSettings::default());
        for junk in ["null", "7", "\"tabs\"", "[]", "true"] {
            let blob = format!(r#"{{"shell": {junk}}}"#);
            assert_eq!(read(&blob).shell, ShellSettings::default(), "shell {junk}");
        }
        let shell =
            read(r#"{"shell":{"collapsed":"yes","quick":["bold",7,"","bold","x","nikud"]}}"#).shell;
        assert!(!shell.collapsed);
        assert_eq!(
            shell.quick,
            vec!["bold".to_string(), "x".to_string(), "nikud".to_string()]
        );
        let long = "x".repeat(201);
        let blob = format!(r#"{{"shell":{{"quick":["a","{long}"]}}}}"#);
        assert_eq!(read(&blob).shell.quick, vec!["a".to_string()]);
        let many = (0..40)
            .map(|i| format!("\"a{i}\""))
            .collect::<Vec<_>>()
            .join(",");
        let blob = format!(r#"{{"shell":{{"quick":[{many}]}}}}"#);
        assert_eq!(read(&blob).shell.quick.len(), QUICK_MAX);
        let shell = read(r#"{"shell":{"collapsed":true,"quick":["print"]}}"#).shell;
        assert!(shell.collapsed);
        assert_eq!(shell.quick, vec!["print".to_string()]);
        let old =
            read(r#"{"shell":{"variant":"menus","menubar":"always","labels":"names"}}"#).shell;
        assert_eq!(old, ShellSettings::default());
    }

    #[test]
    fn a_stored_ribbon_is_read_part_by_part() {
        for junk in [
            "null",
            "7",
            "\"x\"",
            "[]",
            "{}",
            r#"{"version":2,"tabs":[]}"#,
            r#"{"version":1,"tabs":"no"}"#,
            r#"{"version":9}"#,
        ] {
            let blob = format!(r#"{{"shell":{{"ribbon":{junk}}}}}"#);
            assert!(read(&blob).shell.ribbon.is_none(), "ribbon {junk}");
        }
        let w = read(
            r#"{"shell":{"ribbon":{
                "version": 1,
                "known": ["bold", 7, "bold"],
                "tabs": [
                    {"id": "home", "hidden": "yes", "groups": [
                        {"id": "font", "items": [{"action": "bold", "face": true}, {"face": true}, "x", {"action": "bold"}]},
                        {"id": 5}
                    ]},
                    {"id": "Bad Id!", "groups": []},
                    {"id": "home", "groups": []},
                    {"id": "user:k1", "name": "  קונטרס  ", "from": ["notes", 3], "groups": "none"}
                ]
            }}}"#,
        );
        let ribbon = w.shell.ribbon.expect("a ribbon");
        assert_eq!(ribbon.version, 1);
        assert_eq!(ribbon.known, vec!["bold".to_string()]);
        assert_eq!(ribbon.tabs.len(), 2);
        let home = &ribbon.tabs[0];
        assert_eq!(home.id, "home");
        assert_eq!(home.hidden, None);
        assert_eq!(home.name, None);
        assert_eq!(home.from, None);
        assert_eq!(home.groups.len(), 1);
        assert_eq!(home.groups[0].id, "font");
        assert_eq!(
            home.groups[0].items,
            vec![RibbonItem {
                action: "bold".to_string(),
                face: true,
            }]
        );
        let mine = &ribbon.tabs[1];
        assert_eq!(mine.id, "user:k1");
        assert_eq!(mine.from, Some(vec!["notes".to_string()]));
        assert_eq!(mine.name.as_deref(), Some("קונטרס"));
        assert!(mine.groups.is_empty());
    }

    #[test]
    fn the_writer_survives_a_json_round_trip() {
        let w = read(
            r##"{
                "zoom": 1.25,
                "editingMode": "vim",
                "syncMatch": "bottom",
                "maxHistoryMB": 12.5,
                "customCommands": "#let x = 1",
                "macros": [{"name": "a", "keys": "jk"}],
                "hydraKeys": {"table.rowDelete": "r"},
                "noteBodyPlacement": {"footnote": "file"},
                "minimapAt": {"x": 12, "y": 34},
                "noteBodyHome": "section",
                "shell": {"collapsed": true, "quick": ["print"], "ribbon": {
                    "version": 1, "known": ["bold"],
                    "tabs": [{"id": "home", "groups": [{"id": "font", "items": [{"action": "bold", "face": true}]}]}]
                }}
            }"##,
        );
        let body = serde_json::to_string(&w).expect("a writer serializes");
        let back: Writer = serde_json::from_str(&body).expect("a writer reads back");
        assert_eq!(back, w);
        assert_eq!(back.zoom, 1.25);
        assert_eq!(back.editing_mode, EditingMode::Vim);
        assert_eq!(back.body_home(), NoteBodyHome::Section);
        assert_eq!(back.minimap_at, Some(Point { x: 12.0, y: 34.0 }));
        assert_eq!(
            back.hydra_keys.get("table.rowDelete").map(String::as_str),
            Some("r")
        );
        assert!(back.shell.ribbon.is_some(), "and the ribbon is kept whole");
    }

    #[test]
    fn a_window_change_is_laid_over_what_another_window_saved() {
        // This window booted from the defaults and changed the theme and a
        // keybinding. Another window, starting from the same defaults, changed
        // the zoom and the editing mode and saved first.
        let base = Snapshot::default();
        let mut mine = base.clone();
        mine.theme = Theme::Dark;
        mine.keybindings
            .insert("save".to_string(), "Mod-s".to_string());
        let mut disk = base.clone();
        disk.writer.zoom = 1.8;
        disk.writer.editing_mode = EditingMode::Vim;

        let merged = merge_changes(&base, &mine, &disk);
        assert_eq!(merged.theme, Theme::Dark, "this window's change lands");
        assert_eq!(
            merged.keybindings.get("save").map(String::as_str),
            Some("Mod-s")
        );
        assert_eq!(merged.writer.zoom, 1.8, "the other window's zoom survives");
        assert_eq!(
            merged.writer.editing_mode,
            EditingMode::Vim,
            "and its editing mode"
        );

        // And a field both windows set: this window's later answer wins.
        let mut both = base.clone();
        both.writer.editing_mode = EditingMode::Emacs;
        let merged = merge_changes(&base, &both, &disk);
        assert_eq!(merged.writer.editing_mode, EditingMode::Emacs);
        assert_eq!(
            merged.writer.zoom, 1.8,
            "the untouched field still survives"
        );
    }

    #[test]
    fn the_two_answers_to_where_a_note_body_lives_agree() {
        let old = read(r#"{"deferNoteBodies": true}"#);
        assert_eq!(
            old.body_home(),
            NoteBodyHome::File,
            "the old boolean is still honoured"
        );
        let newer = read(r#"{"deferNoteBodies": true, "noteBodyHome": "companion"}"#);
        assert_eq!(
            newer.body_home(),
            NoteBodyHome::Companion,
            "the new answer wins"
        );
        assert_eq!(Writer::default().body_home(), NoteBodyHome::Inline);
    }
}

#[cfg(test)]
mod boot_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    #![allow(clippy::field_reassign_with_default)]
    use super::*;

    #[test]
    fn the_snapshot_is_the_flat_shape_the_view_expects() {
        let value = serde_json::to_value(Snapshot::default()).expect("a snapshot serializes");
        assert_eq!(
            value.get("lang").and_then(serde_json::Value::as_str),
            Some("he")
        );
        assert_eq!(
            value.get("theme").and_then(serde_json::Value::as_str),
            Some("light")
        );
        assert_eq!(
            value.get("editingMode").and_then(serde_json::Value::as_str),
            Some("default")
        );
        assert_eq!(
            value
                .get("maxHistoryMB")
                .and_then(serde_json::Value::as_f64),
            Some(DEFAULT_HISTORY_MB)
        );
        assert_eq!(
            value.get("keybindings"),
            Some(&serde_json::Value::Object(serde_json::Map::new()))
        );
        assert!(value.get("writer").is_none(), "the writer fields are flat");
    }

    #[test]
    fn a_stored_blob_becomes_a_snapshot_with_the_same_effective_values() {
        let blob = r#"{
            "lang": "en",
            "theme": "dark",
            "editingMode": "emacs",
            "zoom": 99,
            "layout": "page",
            "dir": "ltr",
            "size_pt": 13,
            "keybindings": {"save": "Mod-s"},
            "shell": {"collapsed": true, "quick": ["print", "print", 7]}
        }"#;
        let snapshot = read_ksav_blob(blob).expect("a blob Ksav wrote reads");
        assert_eq!(snapshot.lang, Interface::English);
        assert_eq!(snapshot.theme, Theme::Dark);
        assert_eq!(snapshot.writer.editing_mode, EditingMode::Emacs);
        assert_eq!(snapshot.writer.zoom, LARGEST_ZOOM, "clamped on the way in");
        assert!(snapshot.writer.page_view, "layout: page migrated");
        assert_eq!(
            snapshot.writer.new_document.and_then(|page| page.dir),
            Some(Direction::Ltr),
            "the old page fields were rescued"
        );
        assert_eq!(
            snapshot.keybindings.get("save").map(String::as_str),
            Some("Mod-s")
        );
        assert!(snapshot.writer.shell.collapsed);
        assert_eq!(snapshot.writer.shell.quick, vec!["print".to_string()]);
    }

    #[test]
    fn an_unreadable_blob_is_an_error_not_a_silent_first_run() {
        let bad = read_ksav_blob("{not json at all").expect_err("not JSON");
        assert!(!bad.is_empty());
        let not_object = read_ksav_blob("[1,2,3]").expect_err("not an object");
        assert_eq!(not_object, "stored preferences are not an object");
    }

    #[test]
    fn a_first_run_is_absent_or_empty_and_reports_nothing() {
        for blob in [None, Some("")] {
            let boot = boot_from_blob(blob);
            assert_eq!(boot.settings, Snapshot::default());
            assert_eq!(boot.rules, Rules::default());
            assert!(boot.failure.is_none());
            assert!(!boot.imported);
        }
    }

    #[test]
    fn an_unreadable_boot_gives_ksav_defaults_and_says_so() {
        let boot = boot_from_blob(Some("{not json at all"));
        assert_eq!(boot.settings, Snapshot::default());
        let said = boot.failure.expect("the reader is told");
        assert!(said.contains("would not read"), "{said}");
        assert!(said.contains("fresh set"), "{said}");
        assert_eq!(boot.settings.theme, Theme::Light);
    }

    #[test]
    fn a_canonical_snapshot_survives_being_read_as_a_blob() {
        let mut snapshot = Snapshot::default();
        snapshot.lang = Interface::English;
        snapshot.theme = Theme::Dark;
        snapshot
            .keybindings
            .insert("save".to_string(), "Mod-s".to_string());
        snapshot.writer.zoom = 1.25;
        snapshot.writer.editing_mode = EditingMode::Vim;
        snapshot.writer.scroll_speed = 1.3;
        snapshot.writer.note_body_home = Some(NoteBodyHome::Companion);
        snapshot.writer.max_snapshots = 120;
        snapshot.writer.max_history_mb = 8.0;
        snapshot.writer.compile_budget_s = Some(45.0);
        snapshot
            .writer
            .note_body_placement
            .insert("footnote".to_string(), NoteBodyHome::File);
        snapshot
            .writer
            .hydra_keys
            .insert("table.rowDelete".to_string(), "r".to_string());
        snapshot.writer.minimap_at = Some(Point { x: 12.0, y: 34.0 });
        snapshot.writer.shell.quick = vec!["print".to_string()];
        snapshot.writer.shell.ribbon = Some(RibbonLayout {
            version: 1,
            tabs: vec![RibbonTab {
                id: "home".to_string(),
                from: None,
                name: None,
                hidden: None,
                groups: vec![RibbonGroup {
                    id: "font".to_string(),
                    name: None,
                    items: vec![RibbonItem {
                        action: "bold".to_string(),
                        face: true,
                    }],
                }],
            }],
            known: vec!["bold".to_string()],
        });
        let text = serde_json::to_string(&snapshot).expect("a snapshot serializes");
        let back = read_ksav_blob(&text).expect("a canonical snapshot reads as a blob");
        assert_eq!(back, snapshot);
    }

    #[test]
    fn the_limits_each_feature_used_to_clamp_belong_to_the_one_clamp() {
        // The cases `docs.test.mjs`, `zoom.test.mjs`, `scrollpolicy.test.mjs` and
        // `compiletime.test.mjs` asserted at the point of use.
        let blob = r#"{
            "zoom": 0.1,
            "sourceZoom": 9,
            "maxSnapshots": 99999,
            "maxHistoryMB": 99999,
            "autoSnapshotMinutes": 999,
            "scrollSpeed": 0,
            "compileBudgetS": 0
        }"#;
        let w = read_ksav_blob(blob).expect("read").writer;
        assert_eq!(w.zoom, SMALLEST_ZOOM);
        assert_eq!(w.source_zoom, LARGEST_ZOOM);
        assert_eq!(w.max_snapshots, LARGEST_SNAPSHOTS);
        assert_eq!(w.max_history_mb, LARGEST_HISTORY_MB);
        assert_eq!(w.auto_snapshot_minutes, LARGEST_SNAPSHOT_MINUTES);
        assert_eq!(w.scroll_speed, 1.0, "an unusable speed is native, not zero");
        assert_eq!(
            w.compile_budget_s, None,
            "an unusable budget asks the build"
        );

        let fractional = read_ksav_blob(r#"{"maxSnapshots": 12.4}"#)
            .expect("read")
            .writer;
        assert_eq!(fractional.max_snapshots, 12, "a count is a whole number");
        let tiny = read_ksav_blob(r#"{"maxHistoryMB": 0}"#)
            .expect("read")
            .writer;
        assert_eq!(tiny.max_history_mb, SMALLEST_HISTORY_MB);
    }

    #[test]
    fn the_rules_carry_every_bound_the_view_draws() {
        let rules = Rules::default();
        assert_eq!(rules.zoom_min, SMALLEST_ZOOM);
        assert_eq!(rules.zoom_max, LARGEST_ZOOM);
        assert_eq!(rules.zoom_step, ZOOM_STEP);
        assert_eq!(rules.zoom_default, DEFAULT_ZOOM);
        assert_eq!(rules.snapshots_default, DEFAULT_SNAPSHOTS);
        assert_eq!(rules.snapshot_minutes_default, DEFAULT_SNAPSHOT_MINUTES);
        assert_eq!(rules.history_mb_default, DEFAULT_HISTORY_MB);
        let value = serde_json::to_value(&rules).expect("rules serialize");
        assert_eq!(
            value.get("zoomMin").and_then(serde_json::Value::as_f64),
            Some(0.5)
        );
        assert_eq!(
            value
                .get("scrollSpeedStep")
                .and_then(serde_json::Value::as_f64),
            Some(0.05)
        );
    }

    #[test]
    fn the_reader_session_reads_girsas_fields_and_keeps_the_rest() {
        let text = r#"{
            "workspace": {"active": 0},
            "text_size": 120,
            "interface": "english",
            "look": {"theme": "dark", "line_height": 200},
            "keys": {"open": "Mod-o"},
            "writer": {"zoom": 1.5, "editingMode": "vim", "shell": {"quick": ["print"]}}
        }"#;
        let mut session = ReaderSession::from_session_json(text).expect("a session reads");
        let snapshot = session.snapshot();
        assert_eq!(snapshot.lang, Interface::English);
        assert_eq!(snapshot.theme, Theme::Dark);
        assert_eq!(
            snapshot.keybindings.get("open").map(String::as_str),
            Some("Mod-o")
        );
        assert_eq!(snapshot.writer.zoom, 1.5);
        assert_eq!(snapshot.writer.editing_mode, EditingMode::Vim);

        let mut next = snapshot.clone();
        next.writer.zoom = 99.0;
        let canonical = session.apply(next).expect("applies");
        assert_eq!(canonical.writer.zoom, LARGEST_ZOOM);
        let body = session.to_json().expect("serializes");
        let value: serde_json::Value = serde_json::from_str(&body).expect("valid JSON");
        assert_eq!(
            value["workspace"]["active"], 0,
            "Girsa's fields are untouched"
        );
        assert_eq!(value["text_size"], 120);
        assert_eq!(value["writer"]["zoom"], LARGEST_ZOOM);
        assert_eq!(value["interface"], "english");
        assert_eq!(value["look"]["theme"], "dark");
        assert_eq!(value["look"]["line_height"], 200);
        assert_eq!(value["keys"]["open"], "Mod-o");
    }

    #[test]
    fn a_girsas_system_theme_is_not_flattened_by_a_ksav_save_that_did_not_touch_it() {
        let text = r#"{"look": {"theme": "system"}}"#;
        let mut session = ReaderSession::from_session_json(text).expect("a session reads");
        let snapshot = session.snapshot();
        assert_eq!(snapshot.theme, Theme::Light, "Ksav has no system spelling");
        session.apply(snapshot).expect("applies");
        let value: serde_json::Value =
            serde_json::from_str(&session.to_json().expect("serializes")).expect("valid JSON");
        assert_eq!(
            value["look"]["theme"], "system",
            "untouched by a Ksav save, so Girsa's answer survives"
        );

        let mut changed = session.snapshot();
        changed.theme = Theme::Dark;
        session.apply(changed).expect("applies");
        let value: serde_json::Value =
            serde_json::from_str(&session.to_json().expect("serializes")).expect("valid JSON");
        assert_eq!(value["look"]["theme"], "dark", "a changed theme is written");
    }

    #[test]
    fn a_look_block_without_a_theme_keeps_its_other_fields_when_one_is_written() {
        let text = r#"{"look": {"line_height": 200, "font": "David"}}"#;
        let mut session = ReaderSession::from_session_json(text).expect("a session reads");
        let snapshot = session.snapshot();
        assert_eq!(snapshot.theme, Theme::Light);
        session.apply(snapshot).expect("applies");
        let value: serde_json::Value =
            serde_json::from_str(&session.to_json().expect("serializes")).expect("valid JSON");
        assert_eq!(
            value["look"]["line_height"], 200,
            "Ksav's save must not wipe Girsa's look fields"
        );
        assert_eq!(value["look"]["font"], "David");
        assert_eq!(value["look"]["theme"], "light");
    }

    #[test]
    fn a_wrong_typed_writer_field_costs_only_that_field_not_the_shared_session() {
        let text = r#"{
            "workspace": {"active": 0, "tabs": ["gemara"]},
            "text_size": 120,
            "writer": {"zoom": "big", "editingMode": "vim"}
        }"#;
        let mut session = ReaderSession::from_session_json(text).expect("the session still reads");
        let snapshot = session.snapshot();
        assert_eq!(
            snapshot.writer.zoom, DEFAULT_ZOOM,
            "the bad field fell back"
        );
        assert_eq!(
            snapshot.writer.editing_mode,
            EditingMode::Vim,
            "its neighbour still read"
        );
        assert_eq!(session.discarded(), &["writer.zoom".to_string()]);
        session.apply(snapshot).expect("applies");
        let value: serde_json::Value =
            serde_json::from_str(&session.to_json().expect("serializes")).expect("valid JSON");
        assert_eq!(
            value["workspace"]["active"], 0,
            "Girsa's workspace survives"
        );
        assert_eq!(value["workspace"]["tabs"][0], "gemara");
        assert_eq!(value["text_size"], 120);

        let whole = r#"{"workspace": {"active": 1}, "writer": "not an object"}"#;
        let session = ReaderSession::from_session_json(whole).expect("the session still reads");
        assert_eq!(session.snapshot().writer, Writer::default());
        assert_eq!(session.discarded(), &["writer".to_string()]);
        assert_eq!(session.root["workspace"]["active"], 1);

        assert!(ReaderSession::from_session_json("[1,2,3]").is_err());
        assert!(ReaderSession::from_session_json("not json").is_err());
    }

    #[test]
    fn a_good_writer_block_reports_nothing_discarded() {
        let text =
            r#"{"writer": {"zoom": 1.25, "compileBudgetS": "45", "shell": {"quick": ["print"]}}}"#;
        let session = ReaderSession::from_session_json(text).expect("a session reads");
        assert!(session.discarded().is_empty(), "{:?}", session.discarded());
        assert_eq!(session.snapshot().writer.zoom, 1.25);
    }

    #[test]
    fn an_unknown_field_inside_writer_survives_a_save_and_a_cleared_one_is_removed() {
        let text = r#"{
            "writer": {"futureFlag": true, "zoom": 1.5, "minimapAt": {"x": 3, "y": 4}}
        }"#;
        let mut session = ReaderSession::from_session_json(text).expect("a session reads");
        let mut next = session.snapshot();
        next.writer.minimap_at = None;
        next.writer.zoom = 1.25;
        session.apply(next).expect("applies");
        let value: serde_json::Value =
            serde_json::from_str(&session.to_json().expect("serializes")).expect("valid JSON");
        assert_eq!(
            value["writer"]["futureFlag"], true,
            "an unknown field survives a Ksav save"
        );
        assert_eq!(value["writer"]["zoom"], 1.25);
        assert!(
            value["writer"].get("minimapAt").is_none(),
            "a cleared optional field is removed"
        );
    }

    #[test]
    fn the_known_writer_field_list_is_the_whole_schema() {
        let mut probe = Writer::default();
        probe.new_document = Some(PageSetup::default());
        probe.panes = Some(serde_json::json!({}));
        probe.tabs = Some(serde_json::json!({}));
        probe.named_layouts = Some(serde_json::json!([]));
        probe.minimap_at = Some(Point { x: 0.0, y: 0.0 });
        probe.compile_budget_s = Some(1.0);
        probe.note_body_home = Some(NoteBodyHome::Inline);
        probe.linked_interweave = Some(String::new());
        probe.linked_headings = Some(false);
        probe.linked_heading_levels = Some(String::new());
        probe.linked_heading_shift = Some(0);
        probe
            .note_body_placement
            .insert("x".to_string(), NoteBodyHome::Inline);
        probe.hydra_keys.insert("x".to_string(), String::new());
        probe.macros = Some(serde_json::json!([]));
        let value = serde_json::to_value(&probe).expect("a writer serializes");
        let mut written: Vec<&str> = value
            .as_object()
            .expect("an object")
            .keys()
            .map(String::as_str)
            .collect();
        let mut known: Vec<&str> = WRITER_FIELDS.to_vec();
        written.sort_unstable();
        known.sort_unstable();
        assert_eq!(written, known, "WRITER_FIELDS drifted from Writer");
    }

    #[test]
    fn the_type_script_test_fixture_is_this_snapshot_and_these_rules() {
        // `ksav/app/test/settings-boot.json` is what the unit suite hands
        // `settings.ts` in place of a shell. If a default or a bound moves here
        // and nobody regenerates it, the TypeScript suite would be asserting
        // yesterday's numbers; this is the line that says so.
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../ksav/app/test/settings-boot.json");
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{} reads: {e}", path.display()));
        let fixture: Boot = serde_json::from_str(&text).expect("the fixture is a Boot");
        assert_eq!(fixture, Boot::ok(Snapshot::default()));
    }

    #[test]
    fn a_ribbon_file_is_read_through_the_kind_wrapper() {
        let file = r##"{
            "kind": "ksav-ribbon",
            "version": 1,
            "known": ["bold", 7, "bold"],
            "tabs": [
                {"id": "home", "hidden": "yes", "groups": [
                    {"id": "font", "items": [{"action": "bold", "face": true}, {"face": true}]},
                    {"id": 5}
                ]},
                {"id": "Bad Id!", "groups": []},
                {"id": "user:k1", "name": "  קונטרס  ", "from": ["notes", 3], "groups": "none"}
            ]
        }"##;
        let ribbon = read_ribbon_file(file).expect("a ribbon file");
        assert_eq!(ribbon.known, vec!["bold".to_string()]);
        assert_eq!(ribbon.tabs.len(), 2);
        assert_eq!(ribbon.tabs[0].groups.len(), 1);
        assert_eq!(ribbon.tabs[1].name.as_deref(), Some("קונטרס"));
        assert!(
            read_ribbon_file(r#"{"version":1,"tabs":[]}"#).is_none(),
            "no kind"
        );
        assert!(read_ribbon_file("{").is_none());
    }

    #[test]
    fn a_wrong_typed_value_falls_back_to_the_default() {
        let blob = r#"{
            "customCommands": 9, "snippets": 7, "reviewer": 12, "keybindings": "abc",
            "hydraKeys": 5, "macros": 4, "namedLayouts": "x", "maxSnapshots": "many",
            "maxHistoryMB": {}, "compileBudgetS": "soon", "panes": 5, "tabs": 7,
            "outline": "yes", "noteBodyHome": 3, "noteBodyPlacement": "inline"
        }"#;
        let read = read_ksav_blob(blob).expect("wrong types are not an unreadable blob");
        assert_eq!(read, Snapshot::default());
    }

    #[test]
    fn what_the_sort_dialog_was_answered_with_survives_a_reload() {
        let blob = r#"{"linkedInterweave":"append","linkedHeadings":true,
            "linkedHeadingLevels":"1","linkedHeadingShift":-2}"#;
        let read = read_ksav_blob(blob).expect("a blob Ksav wrote reads");
        let written = serde_json::to_value(&read).expect("a snapshot serializes");
        assert_eq!(written["linkedInterweave"], "append");
        assert_eq!(written["linkedHeadings"], true);
        assert_eq!(written["linkedHeadingLevels"], "1");
        assert_eq!(written["linkedHeadingShift"], -2);
    }

    /// Every field the view's `Settings` interface names has a field here.
    ///
    /// The merge moved the schema into this crate and the interface stayed in
    /// TypeScript; nothing compared the two, so four fields sefer had added
    /// were silently dropped by serde on every save (#69). This reads the
    /// interface out of the source and holds the serialized snapshot's keys
    /// against it, both ways.
    #[test]
    fn every_type_script_setting_has_a_rust_field() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../ksav/app/src/settings.ts");
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{} reads: {e}", path.display()));
        let body = text
            .split_once("export interface Settings {")
            .and_then(|(_, rest)| rest.split_once("\n}"))
            .map(|(body, _)| body)
            .expect("the Settings interface is in settings.ts");
        let mut named: Vec<String> = Vec::new();
        for line in body.lines() {
            let Some(rest) = line.strip_prefix("  ") else {
                continue;
            };
            let Some((key, _)) = rest.split_once(':') else {
                continue;
            };
            let key = key.trim_end_matches('?');
            if !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                named.push(key.to_string());
            }
        }
        assert!(!named.is_empty(), "the interface named no fields");
        // The JSON names of `Writer`'s fields, read from its declaration: a
        // default snapshot omits the optional ones on the way out, so the
        // serialized shape would not name them.
        let source = include_str!("lib.rs");
        let writer = source
            .split_once("pub struct Writer {")
            .and_then(|(_, rest)| rest.split_once("\n}\n"))
            .map(|(body, _)| body)
            .expect("the Writer struct is in this file");
        let mut rust: Vec<String> = vec![
            "lang".to_string(),
            "theme".to_string(),
            "keybindings".to_string(),
        ];
        let mut renamed: Option<String> = None;
        for line in writer.lines() {
            if let Some(rest) = line.trim().strip_prefix("#[serde(rename = \"") {
                renamed = rest.split('"').next().map(str::to_string);
                continue;
            }
            let Some(rest) = line.trim().strip_prefix("pub ") else {
                continue;
            };
            let Some((name, _)) = rest.split_once(':') else {
                continue;
            };
            if let Some(json) = renamed.take() {
                rust.push(json);
                continue;
            }
            let mut camel = String::new();
            let mut up = false;
            for c in name.chars() {
                if c == '_' {
                    up = true;
                } else if up {
                    camel.extend(c.to_uppercase());
                    up = false;
                } else {
                    camel.push(c);
                }
            }
            rust.push(camel);
        }
        let missing: Vec<&String> = named.iter().filter(|k| !rust.contains(*k)).collect();
        assert!(
            missing.is_empty(),
            "these TypeScript settings have no Rust field: {missing:?}"
        );
        let extra: Vec<&String> = rust
            .iter()
            .filter(|k| !named.iter().any(|n| n == *k))
            .collect();
        assert!(
            extra.is_empty(),
            "these Rust fields are not on the Settings interface: {extra:?}"
        );
    }
}
