# Watch report — two missing UAT watchers (#483, #481)

Worktree: `~/.cache/ksav-crew/w-watch`, branch `work/ds11-watch`.
Two commits on top of `30f0ac9b` (the UAT.ksav fix):

| commit | issue | what |
| --- | --- | --- |
| `6351f357` | #483 | `test/rules/uat.mjs`: UAT.ksav and UAT.org carry no shell leftovers, and UAT.ksav ends at its closing bracket |
| `d66e86c7` | #481 | `test/rules/shortcut.mjs`: the tree half of UAT row 28, plus its gate check and row 28's watcher link |

Nothing was pushed, and no cargo build/check/clippy/test, `npm test` or `tsc`
was run (writer-only rules). What did run: the two node rule files, the
`gate` unit file via `node test/run.mjs gate`, and `eslint` on the two edited
rule files (with `node_modules` symlinked from `~/ksav/ksav/app` for
the run and removed afterwards).

## #483 — UAT.ksav's shell heredoc footer

### What the test is

`ksav/app/test/rules/uat.mjs` now reads both UAT documents and adds four
checks (all recorded under the existing `editor-uat` gate check):

1. **`uat · neither UAT document carries a shell leftover`** — a line in
   `UAT.ksav` or `UAT.org` that is a heredoc terminator (`EOF`, `'EOF'`,
   `__END__`, `END_OF_FILE`), a heredoc opener (`<<EOF`), a command invoked by
   an absolute/home/relative path, a shell prompt line (`$ …`, excluding Typst
   display math `$ … $`), a known command line (`cargo …`, `node …`,
   `ksav …`, etc.), an `VAR=value cmd` line, or a shell pipeline/redirection
   (`2>&1`, `| head` …). Each hit names the line and the rule that matched.
2. **`uat · UAT.ksav ends at the closing bracket of its document`** — the last
   non-empty line of `UAT.ksav` must be `]`. The footer sat after it.
3. **`uat · the shell-leftover detector flags the footer #483 removed`** — the
   detector is self-tested against the exact two lines `6beb9bbb` removed
   (`git show 6beb9bbb:UAT.ksav`, lines 132–133), so it cannot silently lose its
   teeth.
4. **`uat · the shell-leftover detector leaves Typst display math alone`** —
   negative control for `$ integral_0^1 x^2 "dx" = 1/3 $` (a line of `UAT.ksav`).

### Proof it fails on the old text

```
cd ~/.cache/ksav-crew/w-watch
git show 6beb9bbb:UAT.ksav > UAT.ksav      # parent of the fix 30f0ac9b
cd ksav/app && node test/rules/uat.mjs
```

Observed (exit 1):

```
FAIL uat · neither UAT document carries a shell leftover
  got  ["UAT.ksav:132: EOF — a heredoc terminator on a line of its own",
         "UAT.ksav:133: ~/ksav/ksav/engine/target/release/ksav ~/ksav/UAT.ksav /tmp/uatout 2>&1 | head -40 — a command invoked by an absolute or relative path"]
  want []
FAIL uat · UAT.ksav ends at the closing bracket of its document
  got  "~/ksav/ksav/engine/target/release/ksav ~/ksav/UAT.ksav /tmp/uatout 2>&1 | head -40"
  want "]"
uat · 12 passed, 2 failed
```

`UAT.ksav` was restored from the saved copy afterwards (`git status` showed no
change to it). On the current tree `node test/rules/uat.mjs` prints
`uat · 14 passed, 0 failed` (was 10 checks before; +4).

No UI needed: this is a document-hygiene rule.

## #481 — UAT row 28, the installed desktop shortcut

### What the watcher checks

New file `ksav/app/test/rules/shortcut.mjs`, added to `ksav/tools/gate.mjs` as
`editor-shortcut` (group `editor`, tree `editor`, so CI's editor job runs it),
and `test/rules/uat.mjs` row 28 now names it in `watch`. The row keeps carrier
`unfiled` because the shortcut itself is still not repaired by the product, and
its note now records that the manual path is in `docs/troubleshooting.md`.

The rule runs ten checks, all without installing anything:

1. **Manual remedy still written down** — `docs/troubleshooting.md` keeps the
   section `### I press the shortcut and nothing happens at all`, the
   Properties → **Target** check, "**The fix is to install the current release
   again**", the Start-menu/desktop shortcut sentence, "A shortcut is the one
   case Ksav cannot repair", and `#195`.
2. **Log line agrees with the shell** — the stale-scheme log line quoted in
   the page (`ksav:// was registered to … which is gone — taking it back`)
   matches the format string in `src-tauri/src/lib.rs`, and the page's log path
   `%LOCALAPPDATA%\<identifier>\logs\Ksav.log` uses the identifier declared in
   `tauri.conf.json` (`org.ksav.app`).
3. **Installer configured and built** — `bundle.active`, non-empty
   `bundle.targets`, `bundle.windows.nsis.installerHooks` pointing at an
   existing file, and `release.yml` has `tauri-action` plus the Windows
   (`windows-latest`) and Linux (`ubuntu-22.04`) installer legs.
4. **Uninstaller follows configuration** — `installer/uninstall.nsh` defines
   `NSIS_HOOK_PREUNINSTALL`, deletes
   `HKCU "Software\Classes\<scheme>"` and
   `$APPDATA\<identifier>\scheme-owner.txt`, with scheme (`ksav`) and
   identifier (`org.ksav.app`) derived from `tauri.conf.json`.
5. **Stale `ksav://` claim repaired and tested** — `lib.rs` (comments
   stripped) still calls `scheme::decide(` exactly once `register_all` and has
   the `Claim::Stale` arm; `scheme.rs`'s `#[cfg(test)]` block still contains a
   `Claim::Stale` case (the gone-copy repair, `a_copy_that_is_gone_does_not_keep_it`).
6. **The Rust tests are gated** — `tools/gate.mjs` has a `cargo test` check in
   `app/src-tauri` (`shell-tests`).
7. **Startup guards before the app** — in `src/main.rs`'s `main()`,
   `prefer_x11_on_wayland();` and `ensure_file_dialog_schemas();` both precede
   `app_lib::run();`, and `ensure_file_dialog_schemas` calls `schemas::ensure()`
   (the `.desktop`/deep-link/plain-`ksav` launch path that has no wrapper).
8. **Row 28 names this watcher** — the `uat.mjs` row with
   `starts: "Now, ksav will not open"` lists
   `ksav/app/test/rules/shortcut.mjs`.
9. **The rule is in the gate** — `CHECKS` contains the `shortcut.mjs` command.
10. **Population was read** — the seven files the rule reads are non-empty.

### Run results

- `node test/rules/shortcut.mjs` — **10 passed, 0 red**, exit 0.
- `node test/rules/uat.mjs` — **14 passed, 0 failed**; summary now prints
  `no watcher: 1 (14/#126)` (was 2, row 28 is watched).
- `node test/run.mjs gate` — **513 passed, 0 failed** (the new gate entry
  satisfies `gate.test.mjs`: distinct id, group/tree, `why` present, cwd,
  runs under its group/tree).
- `eslint test/rules/shortcut.mjs test/rules/uat.mjs` — exit 0.
- Mutation probe for the new rule (files saved and restored): renaming the
  troubleshooting heading and changing the uninstaller's identifier each turned
  the corresponding check red with the missing piece named (`8 passed, 2 red`,
  exit 1); restored, `git status` clean.

### What stays manual (and is named in the report for the design pass)

Nothing in this repository can install Ksav, click a shortcut, or delete its
target, so these remain manual checks on a real machine:

- Windows: build/install the NSIS `.exe` (or `.msi`), then confirm the
  Start-menu and desktop shortcuts are created and their **Target** points at
  the installed exe.
- Delete or move the installed folder (or `target/` for a source build), then
  press the shortcut / its assigned keyboard shortcut: it fails silently, and
  the documented manual check is Properties → **Target**.
- Reinstall the current release and confirm the installer rewrites the
  Start-menu and desktop shortcuts it owns; uninstall and confirm both are
  removed.
- Confirm the runtime `ksav://` registration is repaired on a real Windows
  registry / Linux `xdg-mime` when it points at a gone exe, and that the
  uninstaller removes `HKCU\Software\Classes\ksav` and the marker.
- Launch a store-based (Nix/AppImage/tarball) build from a `.desktop` entry
  with no wrapper environment and confirm the schema/X11 startup guards make
  the window usable and file dialogs not abort.
- A stale `.lnk`/`.desktop` itself is still not repaired by the product (the
  app is what the shortcut was supposed to start); it remains the unfiled issue
  in `~/.cache/ksav-crew/pi/uat-issues.md`.

### UI needed (collected for one design pass)

No user-interface change was made. For UAT 28 an in-app surface cannot catch
the failure it names: if the shortcut points at a deleted target, the app never
runs to show anything. The only surfaces that could change are the installer
(rewriting/validating its own shortcuts on install is already the manual
remedy) and the troubleshooting page (`docs/troubleshooting.md`, which names
the manual Target check and reinstall). If the design pass wants a UI reminder,
it belongs in the installer finish page or the release notes, not in the
editor. #483 needs no UI.

## Checks skipped and why

- `cargo build/test/clippy`, `npm test`, `tsc`: forbidden by the writer-only
  rules. The Rust unit tests the rule names (`scheme.rs`, `deep_link.rs`,
  main/schemas tests) were read, not run; the Rust source was not compiled.
- Full node suite: not run; only the two touched rule files, `gate.test.mjs`,
  and `eslint` on the two rule files. `node test/rules/uatlive.mjs` and browser
  rules were not re-run (no changes touch them).
- No browser or installed-package runs; the manual list above is what those
  runs would settle.
