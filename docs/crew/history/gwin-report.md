# gwin — window bugs in Girsa's TypeScript and shell adapters

Worktree: `~/.cache/ksav-crew/w-gwin`, branch `work/gwin` (base `7f648293`).
Read earlier reports (`window-report.md`, `ghunt2-report.md`, `ghunt-report.md`, `gfix3-report.md`), so the already-fixed window bugs were left alone.

## Fixes committed (8)

1. **`bd45f82d` — Ctrl++ is the larger-text key, not an unbound Ctrl+Shift+=**
   `keys.ts` / `main.ts`: `shortcut` normalised `event.key === "+"` to `"="` but kept `shiftKey` set, which a US keyboard reports for `+`. `said` then produced `Ctrl+Shift+=`, which no table holds, so Ctrl++ did nothing while Ctrl+= mapped to `bigger`. Added `pressOf()` in `keys.ts`, tested in `keys.test.mjs`.

2. **`84046e4b` — clearing the search box burns the ticket of a search in flight**
   `search.ts`: the `typed === ""` branch returned before taking a `Latest` ticket. A slow previous `api.find` still had the newest ticket and drew its old results over the cleared panel; `close()` also left the ticket live. Both now call `draws.take()`. Source guard in `search.test.mjs`.

3. **`693675e8` — go-to box: newest question wins, closed box takes no answer**
   `navbox.ts`: `go()` awaited `ask` and wrote the note/choices with no ticket. Two Enters in flight let the slower first answer overwrite the second; an answer arriving after close wrote into the next open box. Added `Latest`, ticket checks before and after the await, and `close()` burning the ticket. Test in `navbox.test.mjs` (fake DOM, two overlapping asks; unrun).

4. **`5f6d385d` — writing drawer saves are serialized**
   `writing.ts`: every timer/flush fired `api.bufferSave` concurrently. Two round trips can finish in the wrong order and the older text can be what remains on disk; the note had the same race (an earlier success overwrote a later failure). `save()` now chains on `this.writing`, returns the chain so `flush()` waits for all of it, and guards its status by document name. Source guard in `writing.test.mjs`.

5. **`432aac47` — a pane in an inactive tab keeps its view, scroll position and folds**
   `main.ts` / `tabs.ts`: `draw()` pruned `views`/`scans`/`reported`/`movers`/`pickers` against the **active tab's** panes only, so switching tabs destroyed every other tab's `PaneView` and rebuilt it from `pane.at` on return, losing exact scroll offset, folded headings, marks and find lighting. Added `livePaneIds(tabs)` over the whole workspace and prune against that. Test in `tabs.test.mjs`.

6. **`378f492d` + `f24ad09d` — find bar closes when its pane leaves the tab; stale walk cannot paint**
   `findhere.ts` / `main.ts`: the find bar is in the panel table as `keyboard: "all"`. Switching tabs or closing its pane removed its element but left `open = true`, so it swallowed every reading shortcut in the new tab until Escape. Added `keepTo(live, views)` (checks id and the actual view identity, so a settings redraw that rebuilds the same pane id also closes it) and call it in `draw()`. `show()` now takes a `Latest` ticket and checks it after `focusPane` and `goToWords`, so a walk that loses a race or a closed bar neither paints marks nor steals focus. Source guards in `findhere.test.mjs`.

7. **`6ce312ea` — a second programmatic pane move keeps the hush**
   `pane.ts`: `scrollTo` and `markWord` each armed an independent 120 ms `quiet = false` timer. A second move inside that window had its hush ended early by the first timer, so the browser's scroll event was reported as the reader's own move and dragged followers after a jump. Added one stored `quietTimer` cleared on every `hush()`. Source guard in `pane.test.mjs`.

8. **`13b2f78d` — refused opens, failed shelf reads and failed jumps are said**
   `main.ts` / `shelf.ts`: `openSeferAt` and `openBeside` rejected into un-awaited callers with no message; `goToMyPlace` rejected out of a `void`ed shortcut; `shelf.refresh` awaited `shelfTree` with no catch, so opening the bookcase on a failed read showed a blank column and said nothing. Each now catches and announces/says the trouble in the window's words. Source guard in `shelf.test.mjs`.

## UI needed (collected for the design pass)

None. No button, screen, label or layout was added or changed.

## Checks run / not run

- Ran: `node --check` on every edited `.mjs` test file, `node --experimental-strip-types --check` on every edited `.ts` file, `git status` (clean).
- Not run: `npm test`, `tsc`, `cargo`, or any build — writer-only rules. All tests above are written and **unrun**; the browser legs of the NavBox test use the existing fake DOM in that file.
