# #316 lamdan: Tracked junk and dead tooling: .claude/settings.local.json, .preview-tmp/, .freebuff/, moved.mjs, packaging/

From the lamdan design audit of 2026-12-01. **Lens 1 · Verdict: delete.**

1. **Tracked junk**, all from commit 162c186 ("LiNix Integration", 2026-09-01):
   - `.preview-tmp/` (16 files);
   - `.claude/settings.local.json`: a *local* Claude Code permission file with 123 `Bash(...)` allow rules (`cargo build *`, `gh api *`, /tmp paths). No secrets were found, but in a public repo it pre-approves those commands for anyone who opens the repo with Claude Code. Remove it, and add `.claude/settings.local.json` to `.gitignore`.
   - `.freebuff/project-id`.
2. **Dead or duplicated tooling:**
   - `ksav/tools/moved.mjs` (387 lines) isn't in gate.mjs's CHECKS. Nothing runs it.
   - `app/tools/imports.mjs` reimplements cycle detection (madge or dpdm do this).
   - `ksav/packaging/` is a second Linux build path beside `release.yml`.
   - `gate.test.mjs` (1,567 lines) fences `gate.mjs` (791 lines). The fence is twice the size of the thing it fences.
   - `wasmbuild.mjs` exists only for a lint rule.
3. `AI_ISSUE_ROUTING.md` is agent process inside the product repo. Move it next to the agent config, or delete it.

Cost: deletions plus one `.gitignore` line.


## comment
Partly done on main (0759ef76): committed junk and the move verifier are untracked. Left: the rest of the list.
# #323 texinstall: `curl --location` may land on plain HTTP, and the installer's checksum is fetched from the same channel it checks

From `backends-install` (#286), `ksav/engine/src/texinstall.rs`.

## What

The TeX Live installer is fetched and checked like this (`texinstall.rs:222-256`):

1. `curl --fail --location --silent --show-error -o <archive> https://mirror.ctan.org/systems/texlive/tlnet/<archive>`
2. `curl … -o sum https://mirror.ctan.org/…/<archive>.sha512`
3. compare the sha512 of the file against `sum`; refuse on mismatch.

Three things follow from that:

- **`--location` with no `--proto-redir`.** `mirror.ctan.org` redirects to a mirror near the writer, and nothing stops that redirect from landing on `http://`. curl's default allows a redirect down to plain HTTP. `ci.yml` knows this: its own download lines carry `--proto '=https' --tlsv1.2`.
- **The checksum is fetched the same way as the file.** Whoever can answer for the mirror can answer for the `.sha512` too, so the check only defends against corruption in transit, not against a hostile mirror — which is the thing a checksum is for when the download is executable.
- **Nothing is pinned.** `archive()` (`texinstall.rs:32`) is whichever `install-tl` the mirror is serving today, and TeX Live's tlnet is rolling — the same code installs different bytes next month, silently.

This is the download-and-execute path: what comes out is `install-tl` (a Perl script) or `install-tl-windows.bat`, run with `-profile` and no further checks.

#298 is the same disease one layer out (the Emacs package's `ksav-install-engine` checks no checksum at all); this one does check, but against a number from the same untrusted channel.

## Fix

- `--proto '=https' --proto-redir '=https'` on both curls.
- Pin the TeX Live release and the installer's digest in the source (`tex::TL_VERSION`-style constant) and refuse a mirror that serves anything else; refresh it deliberately, the way the CI action versions are pinned.
- Optionally verify TeX Live's own signature where `gpg` is present — `install-tl` does this for packages, not for itself.

## Test that resolves it

- `ksav/engine/tests/texinstall.rs` already builds the curl arguments and the profile; extend it to assert the argv contains `--proto-redir` and that the expected digest is a constant in the source rather than read from the mirror's sibling file.


## comment
Checked at the current head: both curls already carry --proto '=https' --proto-redir '=https' (engine/src/texinstall.rs). Still open: pinning the installer's digest. tlnet is rolling, so a pin needs a dated/historic TeX Live repository — a choice of which release Ksav installs, left for the owner.
# #312 lamdan: Delete send_or_legacy, replace the desktop Girsa poll with a Tauri event, move glyph flattening to Rust

From the lamdan design audit of 2026-12-01. **Lens 3 + legacy · Verdict: delete / move.**

1. **Legacy shim.** `engine/src/post.rs:712, 729-737` `send_or_legacy` falls back to a legacy Girsa endpoint on 404. This is a compatibility shim of the kind the project's no-legacy rule exists to forbid. Delete it, and require a current Girsa.
2. **Desktop Girsa poll.** `girsa.ts:498, 517-590` runs a 1 Hz poll with an ack list and an epoch-guarded timer chain. On desktop the push point already exists: `src-tauri lib.rs:294` `deliver()` calls `post::arrived`. Emit a Tauri event there and drop the desktop poll. Keep the poll for HTTP and Emacs.
3. **Glyph flattening in the wrong layer.** `preview.ts:693` `flattenGlyphs` runs regexes over every page's SVG to undo the engine's symbol table. The 19× win (its comment, :655-670) is real, but the engine owns the SVG (`pagesvg.rs`). Emit flat glyphs from Rust once, and delete the per-page TS pass.

Cost: each is small and independent.


## comment
Partly done on main (3b7996fb): the repeated post handling is one path. Left: the rest of the list.
# #313 lamdan: Emacs: ksav.el parses the .ksav container itself (4th copy of the format) and claims it parses nothing

From the lamdan design audit of 2026-12-01. **Lens 2 · Verdict: delete the elisp container code; wrong-but-keep for font-lock.**

## Claim
The Emacs package's header (`ksav.el:18`) and `ksav/README.md:656` say "Nothing here parses Ksav markup". That's false in three places:
1. **A fourth copy of the .ksav file format.** `ksav.el:209-230` detects and parses the JSON wrapper (`json-parse-string`), and `:288-320` unwraps and rewraps it on save. The authoritative copies are `app/src/docs.ts` (FILE_MAGIC) and `engine/src/docfile.rs`. `docfile-oracle.json` exists because a copy of this rule went wrong once, and the elisp copy isn't under that oracle.
2. **A third lexer.** `ksav.el:107-118` is regex font-lock (`#name`, named args, `$math$`). The ERT tests check only its own regex (`ksav-tests.el:186-198`).
3. `ksav--preamble-lines` parses `#let` by regex.

## Steelman
Offline use without the engine. That doesn't hold: the package already requires a running engine.

## Change
- Expose `docfile` read and write as an engine service, and call it from `ksav--unwrap` and `ksav--wrap-on-save`. Delete the elisp JSON handling.
- Keep the regex font-lock: a round trip per fontify is worse. Add a corpus check against spans.ts, or generate the command regex from the services/facts table.
- Fix the README claim.

## Cost
One new service (two calls) and about 60 lines of elisp deleted.


## comment
Partly done on main (7057893b): the docs now say what the elisp reads for itself. Left: it still parses the container.
# #314 lamdan: Settings wiring and ValueOf defined twice; 6.4k-line pane tree against three fixed layouts

From the lamdan design audit of 2026-12-01. **Lens 2 · Verdict: rewrite (merge) for settings; rewrite or justify for panes.**

1. **Settings wiring is duplicated.** `export interface SettingsWiring` is defined at both `settings.ts:1342` and `settingsdrawer.ts:61`, and `ValueOf` at both `settings.ts:1018` and `settingsdrawer.ts:58`. Two definitions of one contract drift apart quietly. Keep one, in settings.ts, and import it.
2. **Pane tree against fixed layouts.** The pane modules (`pane*.ts`) total about 6,427 lines and implement a general split tree with move, swap and the like. Meanwhile settings already names the fixed layouts `"two" | "page" | "source"`. #138, #139, #153 and #250 are all bugs from this generality. *Steelman:* the Emacs-like window model (#138) is a stated user want. *If that holds,* keep the tree but say so in FRONTENDS.md. *If it doesn't,* replace it with the three arrangements and delete most of the 6.4k lines.
3. **main.ts is still the wiring hub.** actionsurface imports about 50 modules, and there are 42 `wire*` calls. This is a continuation of the earlier lamdan #3 / #222 shape. No new verdict, but it's live.


## comment
Partly done on main (3be02015): one ValueOf, and the two wirings no longer share a name. Left: the pane tree.
# #310 lamdan: Engine-call policy (deadline/cost/background) is written three times; Backend.kind string switches

From the lamdan design audit of 2026-12-01. **Lens 2 · Verdict: rewrite.**

## Claim
The deadline and cost policy for engine calls is written **three times**, and each transport differs:
- `server.rs:411` `run_service`: Layout means deadline plus cap;
- `src-tauri` `lib.rs:139-160` `ksav_call`: offload by Cost;
- a TS race in `TauriBackend.compile` (transports.ts ~837);
- `HttpBackend` has none.

The caller-facing contract leaks transport details:
- `CompileOpts.background` is honoured only by WasmBackend. The Tauri `call` (transports.ts:806) drops `opts`.
- The `Backend.kind` doc (api.ts:912) says `"server" | "wasm"`, but Tauri returns `"desktop"` (transports.ts:785).
- Whether a build has Girsa sources is decided three ways: `implements`, inherited methods (WasmBackend inherits `inbox`/`mekoros`/`linkify` from ServiceClient, transports.ts:339-381), and `kind` string checks (`api.ts:1161` `sourcesOf`, `git.ts:62`).

## Change
1. Put one `dispatch(service, cost, deadline)` in the engine that every binding calls, and delete the TS race.
2. Replace the `kind` string switches with capability flags on `Backend` (`hasSources`, `background`).
3. Remove the inherited Sources methods from WasmBackend, so the type is the answer.

## Cost
Mostly deletions. #293 (TeX build has no deadline) gets this policy for free.



# #318 lamdan: Wrong-but-keep: public model/ with no caller, serve's static UI, two i18n dicts, the Emacs door rule

From the lamdan design audit of 2026-12-01. **Lens 1/2 · Verdict: wrong-but-keep.** These are recorded so the choices are explicit.

1. **`model/` is public API with no production caller on main.** `pub mod model` (lib.rs:49) is called only by `tests/model.rs`. It becomes live with the backends stack. Until then, make it `pub(crate)` or put it behind a feature, so nothing outside starts depending on an unshipped IR.
2. **`ksav serve`'s static-UI half.** The HTTP server serves the SPA as well as the engine API. Emacs needs only the API (`ksav-engine.el:44-64`), and dev could use Vite. Keep it for now. If git-in-the-browser isn't a product goal, the static half and its token/CSP surface can go. **Owner decision needed.**
3. **i18n as two hand-kept TS dictionaries** (`i18n-he.ts`, `i18n-en.ts`). The key sets are fenced, but the source should be one table (key → he, en) generated into TS.
4. **The Emacs package is a client for a small audience.** It's kept because "every service has a door" (emacs.test.mjs). That rule makes every new service an elisp chore. Consider letting a service opt out of the Emacs door, with a reason.



