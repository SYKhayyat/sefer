# gsurf report — merge plan step 3, Girsa's command surface

Commit `5beb766f` on branch `merge-surface`: "One command registry for Girsa, a family at a time (step 3)".

## What moved

100 of Girsa's 161 commands now sit on a service registry shaped like Ksav's
`ksav_engine::services` / `ksav_call`:

- `girsa/app/src-tauri/src/service_macro.rs` — one `service!` declaration beside
  each migrated command; it generates the JSON argument adapter, the service
  metadata, and the `SERVICE` constant. The typed command function keeps its
  body, its types and its tests, and loses only `#[tauri::command]`.
- `girsa/app/src-tauri/src/services.rs` — `SERVICES` (the only list of migrated
  commands), `find`, `call`, argument/answer helpers, and the facts serialiser.
  The committed `girsa/app/src-tauri/services.gen.json` is the folded registry
  facts; a `#[cfg(test)]` Rust test (`the_committed_services_are_this_crates_services`)
  fails if it is stale and rewrites it under `GIRSA_BLESS=1`.
- `girsa/app/src-tauri/src/lib.rs` — one `girsa_call` Tauri command (declared
  and registered), on the same `#[tauri::command(async)]` blocking pool every
  migrated command used. Its 100 `generate_handler!` rows and one unused
  `commands::proof` import are gone.
- `girsa/app/tools/emit-services.mjs` → `girsa/app/src/services.gen.ts` — the
  generated Rust→TypeScript pairing: `ServiceName`, `SERVICE`/`ServiceArgs`,
  and typed `svc.<name>(…)` constructors. This is the one source for names and
  argument wire keys; `api.ts` now calls migrated commands as
  `call<T>(svc.split({ pane, axis, slug, follow }))`, so a renamed command, a
  wrong key or a missing required key is a `tsc` error rather than a click that
  throws `invalid args`. The 100 hand-written `call<T>("name", {…})` command
  strings and the hand-written Tauri declarations/handler rows they duplicated
  are gone.
- `girsa/app/src/api.ts` — `call<T>` has two overloads: a `ServiceRequest` from
  `svc` goes through `invoke("girsa_call", { name, input: JSON.stringify(args) })`
  and `JSON.parse`s the answer; a plain string still uses the existing
  `invoke(cmd, args)` path for the remaining Tauri commands. The browser
  fixture shim is unchanged and receives the same command name and args.

## Families migrated (18, 100 commands)

buffer (7), chain (2), cite (6), corrections (4), desks (4), export (1),
following (2), luach (4), mefarshim (10), panes (17), people (1), proof (2),
questions (9), queue (3), report (1), scans (14), updates (2), yours (11).
Server-side wire names and JSON argument keys are unchanged; the only transport
change is for these names, from one Tauri command per command to `girsa_call`.

## Families deliberately left on `#[tauri::command]` (61 commands)

- **settings/session wiring (left to branch merge-session)**: `commands/settings.rs`
  (8), plus `state` and `choose_corpus` in `lib.rs` (the boot snapshot/wiring),
  and `crates/girsa-app` session internals untouched.
- **other branches**: `links` (6; branch merge-finish edits `commands/links.rs`),
  `search` (10; merge-search branch), `lane` (8; also has the AppHandle-taking
  `lane_bring`), and `shelf` (17; has the AppHandle-taking `add_mine`).
- **plain blocking commands kept on the window thread**: `nav` (2, includes
  `nav_ask`), `reading` (7, includes `sefer_sheet`), `ksav` (1, `copy`). These
  are the exceptions documented in `lib.rs`; routing them through the
  blocking-pool `girsa_call` would have changed which thread runs them, so they
  stay put.

## Tests and checks

Written / updated (unrun Rust and TS per the writer-only rule):
- `girsa/app/src-tauri/src/services.rs` in-crate tests: committed facts current;
  unique service names, all reachable by `find`, unique param names.
- `girsa/app/src-tauri/services.gen.json`: committed facts artefact.
- `girsa/tools/commands.mjs`: now reads both sets — `declared` = remaining
  `#[tauri::command]` declarations + registry service facts; `registered` =
  handler rows + registry; `called` = `call<>` sites + `svc.<name>` sites;
  merged parameter-shape check for both sets; registry-table vs facts count
  check; separate transport declared/registered check. Self-test grew to 21
  cases, including three registry cases (service never called, missing required
  key, stale table vs facts).
- `girsa/crates/girsa-app/tests/the_numbers_in_the_readme_are_measurements.rs`
  and `girsa/tools/readme-numbers.sh`: `commands` now counts remaining
  `#[tauri::command]` declarations (excluding the one `girsa_call` transport)
  plus `service!` declarations; README/docs markers recount to 161 commands,
  shell-lines and window-modules updated.
- `girsa/tools/verify.mjs` and `.github/workflows/ci.yml`: `node
  app/tools/emit-services.mjs --check` added beside `tools/commands.mjs`.
- `girsa/docs/coverage.md`: prose counts updated (109 forwarding / 206 names /
  52 plumbing; 61 Tauri + 100 registry, with `girsa_call` as the transport).

Run here (allowed static checks):
- `cargo fmt -p girsa-shell -p girsa-app -- --check` — passes (and `cargo fmt`
  parsed the new macro invocations and services file).
- `node --check` on the two edited/added `.mjs` tools — passes.
- `node app/tools/emit-services.mjs --check` — `services up to date`.
- `node tools/commands.mjs` — exit 0: declared 161, services 100, registered
  161, called 161, dev cases 110, arg shapes 161, no test 0, plumbing 52,
  forwards 206.
- `node tools/commands.mjs --self-test` — 21/21 caught, unbroken tree no drift.
- `node tools/commands.mjs --register` — identical to `tools/commands-manifest.json`.

Not run (per task rules): `cargo build/check/clippy/test`, `npm test`, `tsc`,
or the built app/installer. The Rust and TypeScript changes are therefore
unverified by a compiler; the type-sensitive points are the `service!` macro
expansion, the `Service` function-pointer HRTB alias, the `serde(rename_all =
"camelCase")` argument structs and the generated `services.gen.ts`.

## Decisions / notes for the merger

- The registry lives in `girsa/app/src-tauri` because command adapters need
  Girsa's window `Shared` state; Ksav's engine registry cannot reach it and the
  ksav-only build must not link Girsa app crates. The shape deliberately
  mirrors Ksav's: one table, one `*_call` Tauri command, facts JSON blessed by a
  Rust test, generated TS table checked by `--check`.
- `girsa_call` is the one transport command and is excluded from the 161
  command count in `readme-numbers.sh` and the Rust measurement test.
- `merge-session`'s branch was not touched in `commands/settings.rs`,
  `state.rs`, `session` crates, `settings.ts`, or the `state`/`choose_corpus`
  commands; `lib.rs` and `api.ts` were edited for the registry and may want a
  normal merge-eyes pass when both branches are combined.

## UI needed

None from this step — no visible change, no new controls or labels. The
registry is transport/wiring only; the remaining families can be moved the same
way later without UI work. If a future design pass wants it, a developer-facing
indicator of migrated vs Tauri-backed commands is not needed for the reader;
no UI is requested here.
