# UAT round 2 report — #481 and #483

Worktree: `~/.cache/ksav-crew/w-uat2`, branch `work/ds15-uat2`, base
`b98acdc7` (Merge origin/main into work/ds12-mainmerge). Two commits, one per
issue:

| commit | issue | what |
| --- | --- | --- |
| `0a31969f` | #483 | `UAT.ksav`: dropped the pasted `EOF` + command footer; `test/rules/uat.mjs` and `engine/tests/model.rs` now check the workbook |
| `eb3bccb3` | #481 | desktop shell reads its own launcher at startup and logs a deleted target; `test/rules/shortcut.mjs` (gate: `editor-shortcut`) watches the tree half; docs and row 28 updated |

Nothing was pushed, and no `cargo build/check/clippy/test`, `npm test` or `tsc`
was run (writer-only rules). What was run is listed under "What ran" below.

## #483 — UAT.ksav's pasted shell heredoc footer

### The fix

`UAT.ksav` now ends at line 131 (`]`), with a trailing newline and no footer:
the `EOF` line and the `~/.../target/release/ksav ... 2>&1 | head -40`
line are gone (same two lines deleted by the earlier branch's `30f0ac9b`).

### The checks added

**Fast text check — `ksav/app/test/rules/uat.mjs`** (existing gate check
`editor-uat`, so no CI wiring was needed):

- `shellLeftovers()` detects a heredoc terminator on a line of its own
  (`EOF`, `__END__`, `END_OF_FILE`), a command invoked by an absolute path
  (`/home/...`, `~/...`, `/usr/...`, ...), and a shell redirection/pipeline
  (`2>&1`, `| head|tail|grep|...`). It leaves Typst display math (`$ … $`)
  alone.
- `uat · neither UAT document carries a shell leftover` — over `UAT.ksav` and
  `UAT.org`.
- `uat · UAT.ksav ends at the closing bracket of its document` — last non-empty
  line must be `]`.
- `uat · UAT.ksav's top-level headings are its numbered sections 1..15 in
  order` — reads every `#hlevel(level: 1)[…]`, requires the first 15 to start
  `1. ` … `15. ` in order, requires 15 of them, and requires the last level-1
  heading to be `Conclusion`.
- Two self-tests on the detector: the exact footer two lines are flagged
  (line numbers `[1, 2]`), and a Typst display formula is not.

**Engine check — `ksav/engine/tests/model.rs`** (new test
`the_acceptance_document_is_only_its_numbered_sections`):

- source: ends at `]`; no line is `EOF` / has `2>&1` / `| head` / starts with
  `~/` or `/home/`; level-1 headings are the 15 numbered sections in order then
  `Conclusion`;
- compile: `compile_parts` with `Wants { pdf: true, text: true }` succeeds and
  lays out at least one page; every level-1 heading prints on the pages; the
  last page contains `Conclusion`; the printed text contains none of `EOF`,
  `2>&1`, `target/release/ksav`. (I deliberately did **not** assert the page
  count — it was 4 with the footer and removing two lines could make it 3 — nor
  the exact sentence "Report any mismatch." which could wrap across a typeset
  line; the section headings and conclusion are what "the workbook's pages"
  means here.)

### What ran for #483

- `node test/rules/uat.mjs` (temporarily symlinked `ksav/app/node_modules` →
  `~/ksav/ksav/app/node_modules`, removed afterwards): **14 passed,
  0 failed**; the tally now prints `27 closed as fixed — a test names the
  issue: 27, re-asked in the writer's words: 1, a claim only: 0` (row 28 is
  now fenced because `shortcut.mjs` names `#195`).
- The detector and the heading/end checks were also exercised inline with
  `node --input-type=module -e` against the real `UAT.ksav`/`UAT.org` and
  against the old footer text: the footer gives lines `[1, 2]`, the current
  files give `[]` and headings `1.`…`15.` + `Conclusion`.
- `rustfmt --edition 2021 --check ksav/engine/tests/model.rs`: clean.
- The new `model.rs` test was **not compiled or run** (`cargo test` forbidden).

## #481 — UAT row 28, the installed shortcut

### What was added

**Desktop shell — `ksav/app/src-tauri/src/shortcut.rs` (new module, wired in
`lib.rs`):**

- `Launch` / `judge(target, exists)`: the pure decision (target there →
  `Works`; target missing → `Stale { target }`; no readable target →
  `Unreadable`, never reported). Same shape as `scheme::decide`.
- `desktop_entry_exec(text)` + `resolve_program(program, path_var)`: reads the
  `Exec=` of the `[Desktop Entry]` group (quoted paths with spaces work; field
  codes `%U` etc. ignored); a bare name goes through `PATH` using the existing
  `scheme::find_on_path`.
- `lnk_target(bytes)`: a small reader for the Windows Shell Link format —
  header + CLSID, optional target-ID list, LinkInfo
  `LocalBasePath`+`CommonPathSuffix` (ANSI pair, and the Unicode pair when the
  LinkInfo header is 0x24, preferred).
- `stale_shortcuts_in(dirs, path_var, exists)` scans dirs recursively for
  `*.desktop`/`*.lnk` whose file stem or `Name=` mentions Ksav, reads the
  target and returns the stale `(shortcut, target)` pairs.
- `system_dirs()`: Linux `$XDG_DATA_HOME/applications` + `$XDG_DATA_DIRS/
  applications`; Windows Start Menu `Programs` + Start Menu + user/public
  Desktop; other platforms none (macOS has no launcher file to read).
- `system_stale_shortcuts()` is called in `lib.rs` setup (right after the
  `ksav://` claim block) and logs `stale_warning(...)`:
  `the Ksav shortcut <path> points at <target>, which is gone — clicking it
  will not open Ksav. Install the current release again to rewrite the
  shortcut.`
- Rust unit tests (8, **written but not compiled/run** — `cargo test`
  forbidden): desktop entry whose binary exists → not stale; delete the binary
  → stale; other app's `.desktop` ignored; quoted `Exec` and field codes; bare
  `Exec` through a fake `PATH`; `.lnk` into a deleted build tree → stale, and
  the same `.lnk` with the binary there → not stale; `.lnk` with an IDList and
  with Unicode strings; suffix split; non-LNK bytes → `None`; warning text
  names both paths and the remedy; unreadable launcher not reported.

**Watcher rule — `ksav/app/test/rules/shortcut.mjs` (new, 11 checks):**

1. the manual remedy in `docs/troubleshooting.md` (heading, Properties →
   **Target**, "install the current release again", "A shortcut is the one case
   Ksav cannot repair", `#195`);
2. the log lines the page quotes match the shell's strings (both the stale
   `ksav://` line and the new stale-shortcut line), and the log path uses the
   configured identifier (`org.ksav.app`);
3. the shell reads its own launcher: `mod shortcut;` + the
   `crate::shortcut::system_stale_shortcuts()` call in `lib.rs`,
   `stale_shortcuts_in`/`desktop_entry_exec`/`lnk_target`/`stale_warning` and
   `Launch::Stale` in `shortcut.rs`, and the `.desktop`/`.lnk` stale tests by
   name;
4. the gate's `shell-tests` (`cargo test` in `app/src-tauri`) exists and runs
   those Rust tests;
5. the stale `ksav://` claim is still decided (`scheme::decide`), still
   repaired by exactly one `register_all()` call, with the `Claim::Stale` arm
   and a `Stale` unit test in `scheme.rs`;
6. installer configured and built (`bundle.active`, targets,
   `installerHooks` exists, `tauri-action`, Windows + Linux legs in
   `release.yml`);
7. uninstaller kills `HKCU "Software\Classes\<scheme>"` and
   `$APPDATA\<identifier>\scheme-owner.txt` under the configured scheme and
   identifier;
8. `.desktop`-launch startup guards (`prefer_x11_on_wayland`,
   `ensure_file_dialog_schemas` → `schemas::ensure`) run before `app_lib::run()`;
9. `uat.mjs` row 28 names `ksav/app/test/rules/shortcut.mjs`;
10. this rule is a gate check (`CHECKS` contains it);
11. the files it reads are non-empty.

**Gate and docs:**

- `ksav/tools/gate.mjs`: new check `editor-shortcut` (group `editor`, tree
  `editor`, cwd `app`, `node test/rules/shortcut.mjs`), immediately after
  `editor-uat`.
- gate check count 73 → 74 updated in `CONTRIBUTING.md`, `ksav/README.md`,
  `HANDOFF.md` (the three `gateChecks` claims in `docfacts.mjs`).
- `docs/troubleshooting.md`: the shortcut section now says the shell reads its
  own launcher on the next start by another route and quotes the new log line.
- `ksav/app/test/rules/uat.mjs` row 28 note names the new module and watcher
  (`carrier` stays `"nothing"` — no open issue number exists in this tree's
  row schema; the row now counts as "a test names the issue" because
  `shortcut.mjs` names `#195`).

### What ran for #481

- `node test/rules/shortcut.mjs`: **11 checks, 11 pass, 0 red** (exit 0).
- `node test/run.mjs gate`: **gate.test.mjs 513 passed, 0 failed** (new check
  satisfies id/group/tree/cwd/why rules and runs under its group and tree).
- `node test/run.mjs documentation`: **273 passed, 0 failed** (gate count 74
  claims in the three pages agree).
- `node test/run.mjs readme`: **47 passed, 0 failed**.
- `eslint test/rules/shortcut.mjs test/rules/uat.mjs`: exit 0.
- `node --check` on `shortcut.mjs`, `uat.mjs`, `gate.mjs`: clean.
- `rustfmt --edition 2021 --check` on `shortcut.rs` and `lib.rs`'s module: clean.
- **Not run:** `cargo build/check/clippy/test` (forbidden). The `shortcut.rs`
  unit tests and the `lib.rs` startup call were written and read against the
  real signatures (`scheme::find_on_path`, `docfile::read`,
  `compile_parts`/`Wants`, `pagetext::PageLine`), not compiled. The types and
  clippy lints were checked by eye; `rustfmt` parsed both files.

### What stays manual

No test in this repo can install Ksav and click a shortcut. Still manual on a
real machine:

- Windows: install the NSIS `.exe`/`.msi`, confirm the Start-menu and desktop
  `.lnk` targets point at the installed `app.exe`; delete/move that folder,
  press the shortcut (nothing opens), then start Ksav another way and confirm
  `Ksav.log` contains the new `the Ksav shortcut … points at …, which is
  gone` line; reinstall and confirm the installer rewrites the shortcuts.
- Linux: a `.desktop` `Exec=` pointing at a deleted binary: start Ksav another
  way and confirm the same log line naming the `.desktop` file; install the
  current release to rewrite the entry.
- Real Windows `.lnk` files written by Windows (the parser is tested against a
  hand-built Shell Link covering the IDList, ANSI and Unicode LinkInfo forms,
  not against a Windows-written binary).

## UI needed (collected for one design pass)

No user-interface change was made.

- **#483:** none — it is the acceptance document and its checks.
- **#481:** an in-app surface cannot catch the case the complaint names: when
  the shortcut points at a deleted target, the application never runs to show
  anything. What was added is the log line (same channel as the stale
  `ksav://` warning). If the design pass wants a visible surface, candidates
  are:
  - a note on the installer's finish page or in the release notes telling the
    writer to reinstall if the shortcut does nothing (the remedy is already in
    `docs/troubleshooting.md`);
  - on the next start by another route, a small one-time notice (status line
    or diagnostics entry) when a stale shortcut was found — the string is
    already produced by `shortcut::stale_warning`; it would only be visible
    after Ksav has been started some other way, since a stale shortcut cannot
    start it.

## Checks skipped and why

- `cargo build/test/clippy`, `npm test`, `tsc`: forbidden by the writer-only
  rules. The two new Rust checks (the `model.rs` acceptance test and the
  `shortcut.rs` unit tests) and the `lib.rs` startup wiring are unrun and
  uncompiled.
- Full suite / `npm test`: not run. Only the touched rule files, `gate.test.mjs`,
  `documentation.test.mjs`, `readme.test.mjs`, and eslint on the two rule
  files were run (with `node_modules` symlinked in temporarily and removed).
- No browser or installed-package runs; the manual list above is what those
  runs would settle.
