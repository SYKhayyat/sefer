CI is red on the branch checked out in /tmp/claude-1000/s/843171278020/scratchpad/night (work only there). Four checks in ksav/app fail, caused by recent commits on the branch (git log ba6c288b..HEAD; #312 girsa arrival push, #271 emitted source map, #310 dispatch, #313):
1. asyncaction.test.mjs: bare `void f(` not accounted for: src/girsa.ts:drain, src/girsa.ts:import, src/girsa.ts:drain. Prefer voidAction(doing, …) so a failure is told to the writer; add to INVENTORY only if silence is truly right, with the reason.
2. modulesurface.test.mjs: exports read only by their own file: emitted.ts:gapsByLine, emittedmap.ts:lineAtOffset (drop the export, or check whether a caller was meant to exist).
3. retention.test.mjs: "...and a caret-follow holds the floor only against the boxes it wrote into" (line ~215). Find out which change broke it and fix the root cause in the source; change the test only if the test's assumption is what is now wrong.
4. silent.test.mjs: 53 silent catches, 52 reasoned about. Find the new one; make it report, or if silence is right add it with its reason.
Run only those four: cd ksav/app && node test/run.mjs <name>. Light machine use: no cargo, no full suite.
One commit "fix(app): account for the merged arrivals and source map (#312, #271)". Never push, no gh, no web, no subagents.
When done create ~/.cache/ksav-crew/pi/ci-done containing "ok".
