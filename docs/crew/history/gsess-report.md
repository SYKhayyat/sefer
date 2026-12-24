# One session store — window migration step 1

**Branch** `merge-session`, commit `646f968a` (one commit).
**Tree** `~/.cache/ksav-crew/w-gsess`.
**Status** written and formatted (`cargo fmt -p girsa-app` parses both files); **not** compiled or tested — builds are batched by instruction, so cargo build/check/clippy/test were not run. No TypeScript was changed, so no node test was needed.

## What was done

One Rust schema for Ksav's settings fields and Girsa's `Session`/`Look`:

- `girsa/crates/girsa-app/src/writer.rs` (new) holds `Writer`, every field of Ksav's `Settings` interface (73 fields) typed:
  - closed sets as `spelled!` enums (panel placement, tab strip, editing mode, sync match, note body home, direction, engine, unprintable, …), so the file word is stated once;
  - `PageSetup` for `newDocument` (all 43 `PAGE_FIELDS`, optional, snake_case as `DocConfig` spells them), plus `ShellSettings`/`RibbonLayout` and a `Point` for `minimapAt`;
  - the four opaque blobs (`panes`, `tabs`, `namedLayouts`, `macros`) as `Option<serde_json::Value>` — their shape belongs to the pane tree (step 2) and the macro recorder, not this module;
  - `Default` written out field by field = Ksav's `DEFAULTS` (54 keys) plus, for fields Ksav's blob omitted, the value the reading feature treated absence as (`panelPlacement: float`, `maxSnapshots: 50`, `maxHistoryMB: 2.0`, `noteBodyHome` absent → `deferNoteBodies`, …);
  - `Writer::sane()` — the one clamp, run by `Session::sane()` on load and on write: zoom/sourceZoom 0.5–2.0 rounded to hundredths (`zoom.ts`), dimOutsideTag 0–100, indentAmount 1–8, indentMinWords 0–40, indentPercent 10–90, syncDeadZone 0–60, syncSettleMs 0–2000, maxSnapshots 1–500, maxHistoryMB 0.25–200, autoSnapshotMinutes 1–60 (`docs.ts`), compileBudgetS positive-or-None (`compiletime.ts`), scrollSpeed positive-or-native only (deliberately not clamped to the panel row, because `wheelDistance` used any positive number — clamping it would change an effective value);
  - `Writer::read_ksav` — reads an existing `ksav.settings` object field by field, type-checked, with Ksav's `loadSettings` migrations in one place: `layout: "page"` → `pageView` (only when `pageView` is absent), `previewSide`/`previewFrac`/`layout` dropped, old top-level page fields rescued into `newDocument` through `readPageSetup`'s per-field validation, `shell` and `ribbon` made whole by `readShell`/`readRibbon`'s rules (quick: strings 1–200 chars, deduped, capped 16; ribbon ids/names/items/known validated and deduped).
- `girsa/crates/girsa-app/src/session.rs`:
  - `Session` gains `#[serde(default)] pub writer: Writer`; `Session::sane` clamps it; `Session::load` (quarantine an unreadable file and say where, one `sane` on the way in) and `Session::save` (atomic rename through `girsa_personal::beside`) are unchanged and now cover the writer block too; `Session` lost `Eq` (it now holds `f64`), nothing in the tree required it;
  - `Session::from_ksav_settings(blob) -> (Session, Option<String>)` is the migration entry: it fills the writer block and places the three questions both apps asked on the fields the session already has — Ksav's `lang` → `Session::interface`, `theme` → `Look::theme`, `keybindings` → `Session::keys`. A blob that will not parse or is not an object is reported with `Code::Unreadable` and gives Ksav's own defaults; the theme default for a Ksav blob is `Light` (Ksav's default), while a fresh Girsa `Session::default()` stays `Theme::System`.
- `girsa/crates/girsa-app/src/lib.rs`: `pub mod writer;` and `pub use writer::Writer;`.

No shell reads `from_ksav_settings` yet and no field is shown anywhere, so there is **no visible change**. Girsa's `session.json` will carry a `writer` block on its next save; an older Girsa session loads with Ksav's shipped defaults for it (tested).

## Tests written (unrun — see status)

In `writer.rs` (`mod tests`): first-run defaults = Ksav's `DEFAULTS`; stored preference comes back and unstored falls back; bad numbers clamped; zoom hundredths; compile budget number/string; `layout: page`/`one`/explicit `pageView` and dropped retired keys; top-level page fields rescued into `newDocument`; `newDocument` read field-by-field (wrong-typed dropped, all-bad = none); shell normalization (junk shapes, bad field costs only that field, quick dedupe/cap/length, old shell ignored); ribbon read part by part (the `ribbonlayout.test.mjs` case: bad id, duplicate id, hidden "yes", wrong-typed items/groups, `from` filter, trimmed name, deduped `known`); full JSON round trip; the two `noteBodyHome` spellings agreeing.

In `session.rs` (`mod tests`): a Ksav blob lands in the one session with the same effective values (incl. lang/theme/keybindings mapping and rescued page setup); retired keys migrated once and absent from the serialized writer block; unreadable/non-object blob reported with `Code::Unreadable` and Ksav defaults (light theme); a first run on either side keeps its own defaults; a Girsa session from before the writer field loads with the same values and writer defaults; a bad number in `session.json` is clamped on load (both `text_size` and the writer numbers); a Ksav blob survives save/load of the merged session file unchanged; a `writer` block that will not parse is quarantined to `session.json.unreadable` and reported like any other unreadable session.

The existing Girsa session tests are untouched and should still pass (the new field is `serde(default)`).

## TypeScript copies — where I stopped, as instructed

I did not delete the Ksav TS copies, because replacing them needs the Ksav shell wired to this store and that wiring is a behaviour change; the task says to stop there and describe it. What is duplicated today (Rust now owns the rule; TS still holds the old copy for the old shell):

- `ksav/app/src/settings.ts`: `DEFAULTS` (~line 670), `loadSettings`'s migration and rescue (~917–950), `PAGE_FIELDS`/`readPageSetup` page-setup validation as it applies to settings blobs.
- `ksav/app/src/shellsettings.ts`: `SHELL_DEFAULTS`, `readShell`, `readRibbon` (and the ribbon id/name/item rules).
- Clamps now in `Writer::sane`: `ksav/app/src/zoom.ts` (`MIN`/`MAX`/`STEP`/`DEFAULT`, `clamp`), `ksav/app/src/docs.ts` (`MAX_SNAPSHOTS`, `MAX_HISTORY_BYTES`, `historyLimits`, `MIN/MAX/DEFAULT_SNAPSHOT_MINUTES`, `autoInterval`), `ksav/app/src/compiletime.ts` (`usable`/`chosenSeconds` positivity rule), `ksav/app/src/scrollpolicy.ts` (`wheelDistance`'s unusable-speed fallback).

Why it is a boundary and not a deletion:

1. `settings.ts` evaluates `export const settings: Settings = loadSettings()` synchronously at module scope and ~10 modules mutate it in place and call `saveSettings()`. A Rust-owned store has to arrive as a **boot snapshot injected before the module runs** (Ksav's shell already does this shape for `window.__ksavCompileTimeoutMs` via `window.eval` in `src-tauri/src/lib.rs`) and every `saveSettings()` becomes an async command or a debounced write — a change to how and where preferences persist (`session.json` instead of `localStorage`), i.e. behaviour.
2. Ksav also builds for the browser and wasm with **no Rust at all**, and its settings tests (`settings.test.mjs`, `shellsettings.test.mjs`, `ribbonlayout.test.mjs`, `scrollpolicy.test.mjs`, `focus.test.mjs`, `uilanguage.test.mjs`, `enginefacts.test.mjs`, `opening.test.mjs`, `rules/registries.mjs`) import `DEFAULTS`/`loadSettings`/`readShell` from `.tmp-test/settings.mjs`. Those tests would have to move to the Rust tests written here (or run against an injected snapshot) in the same change.
3. Compile boundary: `girsa-app` depends on `girsa-corpus`, `girsa-fix`, `girsa-note`, `girsa-link`, `girsa-scan`; merge step 2's fence says the Ksav-only build links no girsa corpus, search, lane or link. So the shared schema needs its own crate with no corpus dependency (or a serde projection of it) before `ksav/app/src-tauri` can depend on it. That is a structural decision for the merge, not step 1.

The wiring plan for the next step: extract this schema into a crate Ksav-only may link → have `ksav/app/src-tauri` load `Session` from `session.json`, inject the writer JSON as a boot snapshot, and expose one save command → `settings.ts` becomes a thin view over the snapshot (its `DEFAULTS`, migration and the clamps above deleted) → port the Ksav settings tests to the Rust ones. The shapes and defaults they must agree on are now in `girsa-app::writer` and held by its tests.

## UI needed

None for this step. For the later one-panel settings rebuild (step 7), every row it needs already has a typed field/default in `writer.rs`; nothing in the schema is UI-shaped.

## Checked / not checked

- Ran: `cargo fmt -p girsa-app` (succeeded; both changed Rust files parse).
- Not run: `cargo build`, `cargo check`, `cargo clippy`, `cargo test`, `npm test`, `tsc` — forbidden in this writer-only pass; the new tests are unrun.
- Not changed: any TypeScript, either shell, `.comtai/`, any UI.
