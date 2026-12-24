# One session store, wired into Ksav (window migration step 2)

**Branch** `merge-session`, commit `bdb1f027` (one commit on top of `646f968a`).
**Tree** `~/.cache/ksav-crew/w-gsess`.
**Status** written and formatted (`cargo fmt` over `girsa`, `sefer-crates`, `ksav/engine`, `ksav/app/src-tauri`, `ksav/wasm`); `node --check` passes on every changed JS/TS file; `node tools/imports.mjs` reports 192 modules, acyclic. **Not** compiled or tested — builds were batched by instruction, so `cargo build/check/clippy/test`, `npm test`, `tsc`, the wasm build and the browser suite were not run. The new Rust and JS tests are unrun.

## What was done

### 1. The schema is its own crate

`girsa/crates/girsa-app/src/writer.rs` moved to
`sefer-crates/crates/ksav-settings/src/lib.rs` (package `ksav-settings`, in the
shared sefer-crates workspace, version `0.5.6`). It depends on `serde` and
`serde_json` only — no corpus, search, lane, link, fs or runtime dependency —
and declares its own `spelled!` macro instead of borrowing `girsa-corpus`'s.
`girsa-app` re-exports it as `pub use ksav_settings as writer;`, keeps
`girsa_app::writer::*` working, and `Session::from_ksav_settings` now goes
through `ksav_settings::read_ksav_blob`, so Girsa and Ksav share one default, one
migration and one clamp.

The crate adds the boot-facing pieces, all still serde-only:

- `Snapshot` — the flat settings object the TypeScript view holds (`lang`,
  `theme`, `keybindings` plus every `Writer` field);
- `Rules` — the bounds/defaults/steps the settings rows and zoom commands draw
  with, so the view has no copy of them;
- `Boot` — `{settings, rules, failure?, imported}`;
- `read_ksav_blob` / `boot_from_blob` — the one field-by-field reader (old blob
  or canonical snapshot), returning a report instead of a silent first run;
- `ReaderSession` — Ksav's slice of the one `session.json` (`writer`,
  `interface`, `look.theme`, `keys`), preserving every other field Girsa wrote
  and leaving a Girsa `system` theme alone when Ksav did not change it;
- `read_ribbon_file` — the `ksav-ribbon` wrapper and the part-by-part ribbon
  reader, now Rust-only.

`girsa/crates/girsa-app/tests/manifests.rs` names `ksav-settings` with the other
shared crates. `ksav/engine/tests/manifests.rs` is unchanged for its `girsa-*`
count (the new package is not a `girsa-*` name). Lock files gained the new path
package by hand; cargo will keep or rewrite those entries on the first build.

**Builds fence:** `tools/builds.mjs` does **not** exist on this branch, so there
was no fence file to edit. The crate is deliberately named `ksav-settings` (not
`girsa-*`), so `ruleKsavOnly`, `ruleWasm` and the `girsa_` source scan in
`merge-fences`' `tools/builds-rules.mjs` see no new Girsa application crate; the
wasm source of the service uses `ksav_settings::` and no forbidden `girsa_`
name. If that branch lands and wants shared crates listed explicitly, the name
to add is `ksav-settings`.

### 2. Ksav desktop shell, service and wasm

- `ksav/app/src-tauri/src/settings.rs` (new, `mod settings;`) manages the
  session file (`app_data_dir/session.json`): `install` loads it in `setup` and
  moves an unreadable file to `session.json.unreadable` with a sentence;
  `ksav_settings_boot` hands the page the boot snapshot and adopts a legacy
  `ksav.settings` localStorage blob once (reporting an unreadable one and
  leaving quarantine to the page), and `ksav_settings_save` applies the one
  `Writer::sane` clamp, patches the session file atomically beside-and-renamed,
  and returns the canonical settings. Both commands are in `ksav_commands!`.
- `ksav/engine/src/settings.rs` (new) is a pure `settings` service (`POST
  /settings`, `ksav_call("settings", …)`): `boot` (stored blob → `Boot`), `save`
  (snapshot → clamped snapshot), `ribbon` (exported file → normalised ribbon).
  It touches no filesystem, so the wasm build compiles it. Added to
  `SERVICES`; regenerated `services.gen.ts`, `sw-services.gen.js` and
  `ksav-services.el`; `facts.gen.json` updated; `services.test.mjs` has the one
  row that drives the new service; `wire.test.mjs` exempts its envelope with a
  reason.
- `ksav/app/src/settingsipc.ts` (new) is the page's one door: on Tauri it calls
  `ksav_settings_boot`/`ksav_settings_save` and `ksav_call`; on the wasm build it
  asks the wasm worker's `settings` service (the boot-created worker is cached
  in `wasm-worker-host.ts` and adopted by `WasmBackend`, so the 23 MB module is
  not loaded twice); on the server build it POSTs `/settings`.
- `ksav/app/src/start.ts` (new) is the entry in `index.html`: it awaits
  `bootSettings()`, installs `globalThis.__ksavSettings`, and only then imports
  `main`. `main.ts` is unchanged and still the module tests read as text.
- Legacy localStorage carry-over: a readable old blob is migrated once into the
  session file (desktop) or into the canonical flat snapshot under the same
  `ksav.settings` key (browser); the desktop copy is removed only after the
  shell reports `imported`. An unreadable blob is copied to
  `ksav.settings.unreadable` before the original key is cleared, and the
  existing settings banner reports it; an unreadable `session.json` is moved to
  `session.json.unreadable` and reported the same way.

### 3. TypeScript copies deleted

- `settings.ts`: `DEFAULTS`, `loadSettings`' migration/rescue and `readShell`
  are gone; `settings` is a thin view over the injected snapshot, `rules` the
  snapshot's bounds, and `settingsLoadFailure()` reads the boot report.
  `saveSettings()` keeps localStorage for browser/test builds, writes the
  session file through the shell on desktop (coalesced to the latest change),
  and adopts the clamped answer back into the live object.
- `shellsettings.ts`: only the TypeScript interfaces remain; `SHELL_DEFAULTS`,
  `readShell`, `readRibbon`, the id/name/item regexes and quick-list rules are
  gone (Rust `read_ksav`/`read_ribbon_file` own them). `ribbonlayout.importLayout`
  and `ribboncustomize.applyImport` became async and ask the `settings` service
  for validation; their call sites await them.
- `zoom.ts`: `MIN`/`MAX`/`STEP`/`DEFAULT`/`clamp` deleted; `step`/`percent`
  use the snapshot's `rules` (the bounds/default/step are Rust's).
- `docs.ts`: `MAX_SNAPSHOTS`, `MAX_HISTORY_BYTES`, `historyLimits`,
  `MIN/MAX/DEFAULT_SNAPSHOT_MINUTES` and `autoInterval` deleted; `trim` and the
  history footer read the snapshot's clamped `maxSnapshots`/`maxHistoryMB`;
  `boot.ts` reads `autoSnapshot`/`autoSnapshotMinutes` directly.
- `compiletime.ts`: `chosenSeconds` no longer re-runs the positivity rule (the
  snapshot's `compileBudgetS` is already `Some(positive)` or `None`); `usable`
  remains only for the non-settings shell/page sources (`__ksavCompileTimeoutMs`,
  the server meta), which Rust does not own.
- `scrollpolicy.ts`: the unusable-speed fallback in `wheelDistance` and the
  `SPEED_*` constants are gone; `Writer::sane` makes a stored speed usable and
  the drawer bounds come from the snapshot's `rules`.
- `settingsdrawer.ts`, `actionsurface.ts`, `layout.ts`, `shelltabs.ts`,
  `snapshots.ts`, `boot.ts` updated to the direct view/rules; no UI row or
  layout changed.

### Tests moved / rewritten

- Rust `ksav-settings` (`mod tests`, `mod boot_tests`) holds the moved cases:
  defaults, stored preference/fallback, migration (`layout: page`, rescued page
  fields, dropped retired keys), shell/ribbon normalisation, the clamp cases
  (zoom hundredths, snapshot/history limits, cadence minutes, positive compile
  budget, unusable scroll speed), the flat snapshot shape, unreadable blob
  reporting, Girsa session read/patch round trip, preserving a `system` theme,
  and reading a `ksav-ribbon` file. It also checks the checked-in TS test
  fixture against `Boot::ok(Snapshot::default())`.
- `settings.test.mjs` keeps the tests that are about the view (page-field
  `now`, align pair, About/feedback, control reachability, sync gates, write
  failure banner) and checks that `DEFAULTS`/`loadSettings`/migration are absent;
  the defaults/migration/unreadable cases are no longer restated in TS.
- `shellsettings.test.mjs` checks the snapshot shell and that the TS module is
  types-only/no `SHELL_DEFAULTS`/`readShell`/`readRibbon`.
- `ribbonlayout.test.mjs` dropped the `readRibbon`/`readShell` cases (Rust now)
  and tests export/import/migration through a service stub; `ribboncustomize.test.mjs`
  awaits the now-async import with the same stub.
- `zoom.test.mjs`, `docs.test.mjs`, `retention.test.mjs`, `scrollpolicy.test.mjs`,
  `compiletime.test.mjs` keep the view/wiring assertions and read the fixture's
  `settings`/`rules`; their clamp cases moved to Rust.
- `harness.mjs` and `tools/load.mjs` install `test/settings-boot.json` as the
  unit/tool boot snapshot; `pageserve.openApp` and `browserlang` inject it for
  the wire bundle; `modules.mjs` marks `start` unimportable (it boots the app);
  `mutants.mjs`'s settings-write mutation points at the new `SETTINGS_KEY` line;
  `rules/registries.mjs` reads the fixture's shipped settings.

### UI needed

None for this step. No new control, row or copy; the later one-panel settings
rebuild (step 7) can read `Snapshot`/`Rules` directly.

## What is deliberately different / what to know

- **One thing not identical by construction:** the point-of-use clamps were
  deleted as required; a stored value is clamped by `Writer::sane` on load and
  on the shell/wasm save answer. A number typed out of range in a session is
  therefore clamped when the save answer is adopted (an async IPC/worker
  round-trip) rather than synchronously inside the reading feature. Valid UI
  input and every existing stored blob behave as before. HTML `min`/`max` on the
  rows and all valid paths are unchanged.
- Desktop saves are coalesced and asynchronous through the shell command; a
  change followed by an immediate process kill before the IPC answer could lose
  the last value, unlike the old synchronous localStorage write. The raw value
  is still in memory and the next change flushes; this is worth a synchronous
  unload flush if the review wants the old guarantee.
- The existing two shells keep their own Tauri app-data directories
  (`org.ksav.app` vs `org.girsa.app`), so each reads/writes a `session.json` in
  its own directory with the one schema. Sharing one path across the installed
  apps belongs to the single-window shell (steps 3–4); the file format and
  reader are already the same.
- `ksav.settings` remains the browser build's storage key, now holding the flat
  canonical snapshot rather than a loose blob; an old blob is migrated on first
  boot. The desktop shell stops writing localStorage once migrated.

## Checked / not checked

- Ran: `cargo fmt` in `girsa`, `sefer-crates`, `ksav/engine`,
  `ksav/app/src-tauri`, `ksav/wasm` (all succeeded); `node --check` on every
  changed `.mjs` and on the changed TS entry files (syntax only); `node
  tools/imports.mjs` in `ksav/app` (acyclic, 192 modules);
  `node tools/emit-services.mjs` and `node tools/emit-emacs.mjs` (regenerated
  services.gen.ts, sw-services.gen.js and ksav-services.el).
- Not run: `cargo build`, `cargo check`, `cargo clippy`, `cargo test`, `npm
  test`, `tsc`, `npm run build:wasm`, the browser suite, `wasm-smoke`, or a real
  desktop launch/migration. The new Rust tests, the JS tests, and the
  `settings-boot.json` fixture check are unrun.
