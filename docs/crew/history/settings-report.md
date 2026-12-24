# Ksav #314 — settings wiring & pane cleanup (non-UI parts)

Worktree: `~/.cache/ksav-crew/w-settings`, branch `work/ds14-settings`.
Commits made:

- `a7cc5970` test(settings): fence one ValueOf and one SettingsWiring (#314)
- `da638ed8` refactor(panes): delete pane code nothing reaches, and fence the rest (#314)

## 1. SettingsWiring and ValueOf (already collapsed on main, now fenced)

The production duplication had already been fixed by `c10d965a` (ancestor of this branch):

- `ValueOf` has one definition, in `ksav/app/src/settings.ts:1030`; it covers both halves of `Field` (`Settings[K]` for app fields, `DocConfig[K]` for page fields, `never` otherwise). `settingsdrawer.ts` imports it (`import type { ValueOf } from "./settings"`) and no longer has the old local `ValueOf<T> = T extends keyof typeof settings ...` which silently mapped page fields to `never`.
- `SettingsWiring` has one definition, in `ksav/app/src/settings.ts:1354` (`applyChange`, `setPageSetup`, `rememberConfig`). The drawer's view-side wiring is a different contract and is named `DrawerWiring` (`settingsdrawer.ts:60`); the name collision is gone.
- No drift remains between drawer and model: `DrawerWiring.live`/`write` use the shared `ValueOf`, and `main.ts` registers settings.ts's own `now` and `setSetting` as `live`/`write`.

Added a source fence in `ksav/app/test/settings.test.mjs` asserting:

- `whereInSource(/^export type ValueOf\b/m)` is exactly `["settings.ts"]`;
- `whereInSource(/^export interface SettingsWiring\b/m)` is exactly `["settings.ts"]`;
- `settingsdrawer.ts` declares neither `ValueOf` nor `SettingsWiring`;
- the drawer imports `ValueOf` from `./settings`;
- `DrawerWiring.live`/`write` and `settings.ts`'s `now`/`setSetting` use the shared `ValueOf`;
- `main.ts` wires `live: now` and `write: setSetting`.

## 2. Pane split tree decision (already recorded, no new doc edit needed)

`FRONTENDS.md` at the repository root (not `ksav/FRONTENDS.md`, which does not exist) already carries the required rationale from `7ea136fd` (ancestor of this branch): **"Why the split tree is kept."** It states the Emacs-like window model — many windows onto one buffer, each with its own point, scroll and mode — is the stated user want (#138), and that split/move/swap are that model rather than extra generality bolted onto three arrangements. No UI or behaviour changes were made.

## 3. Pane code that nothing reaches — removed, with proof

Scope measured: the ten pane-system modules that make up the ~6.4k-line pane tree named in #314: `panes.ts`, `panestate.ts`, `paneview.ts`, `panedrag.ts`, `panemenu.ts`, `panehost.ts`, `panescroll.ts`, `paneplaces.ts`, `panelviews.ts`, `panels.ts`.

Removed (all had zero production callers according to an import-accurate scan of `src/`, counting only real value imports/namespace member reads):

- **`panes.nodeById`** (`panes.ts`): added for zooming a region, but `zoomChain` walks with `parentOf`, not `nodeById`. Its only references were its own recursive calls and two assertions in `panes.test.mjs` (`nodeById(outer, inner.id)` / `nodeById(outer, src.id)`), both removed with the function.
- **`panes.Leaf.zoom`** (`panes.ts` optional field): no reader, writer, validation or test ever reads/writes a leaf's `zoom` (the only `.zoom` uses in `src/` are `settings.zoom` for preview zoom). Per-pane zoom was superseded by window-level `panestate.zoomedNode`. Removed the field and its orphan comment; the header comment no longer claims a pane owns a zoom.
- **`panelviews.pickedDestination`** (`panelviews.ts`): its comment claimed the shell asked the same question, but no source module imports or calls it; the shell reads `view.pick.dest` directly. Its only reader was the tautological check in `panelviews.test.mjs`, removed.

Deliberately kept (reached by tests/seams, not dead): `panes._resetIds`, `paneplaces.panesRemembering`, `paneplaces.reset`, `panels.resetPanels` (named test seams with reasons in the new fence). `panes.parentOf` and `panes.zoomChain` are reached internally (`zoomChain` calls `parentOf`; `nextZoom` calls `zoomChain`).

Added proof fence **`ksav/app/test/panesreach.test.mjs`**:

- scans all value exports in the ten pane modules;
- marks one reached if read by another production module through its actual import, or read in its own module outside the declaration/body (so a self-recursive function cannot pass on its own recursion);
- allowlists only the four documented test seams above, with a check that no stale seam entry remains.

Dry-run of the scan over the current tree: `150 exports, 0 dead, 0 stale seams`.

## Verification / gates

Per the writer-only rules, **no `cargo build/check/clippy/test`, no `npm test`, no `tsc` were run**. What was run:

- `node --check` on the two changed/new test files (`settings.test.mjs`, `panesreach.test.mjs`) — syntax OK.
- Standalone Node dry-run of the reachability scan and the settings static assertions against `ksav/app/src` — all pass (0 dead pane exports, 150 exports seen; every settings source assertion evaluates true).

Not run: the full editor suite and TypeScript typecheck (left for the batched build as instructed). Tests are written but unrun.

## UI needed

None. This task changed no user interface or behaviour; no design-pass items to collect.
