# Window survey — report

**Done.** Wrote and committed `decisions/one-window-survey.md` at `4c4fd265` on branch `merge-window-survey`. No code changed; no build, test, browser or command run; only the document was committed (no `.comtai/`).

What the document holds:

1. **Duplicated concerns** — all nine with file:line both sides and line counts: panes/windows/tabs/layouts/docks, scrolling and linked follow, keymap, command palette (Ksav only), settings, i18n, RTL/text direction, search boxes, theming/reading look. Also records the structural gap: Ksav renders one document per window and refuses mixed tabs (`tabs.ts:256`), while Girsa's writing buffer is only a bottom drawer (`writing.ts:1-7`).
2. **Window/scroll bugs grouped by root cause** — with commit hashes: two copies of one value; event timing/feedback/stale answers; work proportional to held state; ownership/lifetime of pane place; wrong scroll quantity/end clamping. "Still exists" lists Ksav #164 (partial), #163 (measurement only), 14–30 ms caret on 520 KB, Ksav's one-document limit, Girsa's unverified drag/WebKit/shell flows, and stale docs (#433/#434/#450/#350–#352 in `ISSUE-CLUSTERS.md`; #54 in `girsa/triage.csv`).
3. **What to keep** — Ksav: pane/view-box model, keymap, palette; Girsa: Rust settings/session store, single-table i18n, theme system, search stack, line-buffer window arithmetic; split: Ksav's scroll controller + Girsa's bounded `PaneView` adapter; Ksav's direction/bidi model.
4. **Migration** — 12 small testable steps, each with a gate, from one session store through shared pane/scroll/key/settings/i18n/direction/theme/search layers to retiring old shells.
5. **Owner questions** — 19 short questions with options and a recommendation (library buffer meaning, writing buffer, placement, panels, split direction, restart, link rules, Vim/Emacs scope, palette, settings, languages, theme/look scope, search keys, tab strip).

Caveats noted in §6: statuses from commits/current code, not re-run; GitHub issues not read (no `gh`); the linked 2026-12-22 proposal decision file is not in this checkout; guesses marked where made.
