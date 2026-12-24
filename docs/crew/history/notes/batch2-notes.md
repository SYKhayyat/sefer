- work/ds5-scan 79e06b22 (#443, TS scanner deleted). Owed: compile/test ksav-engine (scan_service, scan_incremental, words), eslint, whole suite, browser rules.
  Reds it says predate it (check on the merged tree): asyncaction smartnav.ts:lookup (from e4bd09bc), prohibitions x3, documentation x9.
- w-crates branch merge-bugs: sefer-crates #1-#4 (f9684d7c 706e6a00 74578bf4 0f6d8bfd), Girsa #64 (a7b5346f). Gates ran per crates-report.md.
  Owed: compile girsa/app/src-tauri (post.rs), full ksav/engine suite (only 7 targets ran). Merge into the merge branch; close issues after.

- notes (w-notes, #480): tsc, eslint, notewriting test (19) passed 23 Dec; whole suite and dist rules still owed; merge needs gate count 75 with scan.
- gtrust (merge-gtrust, ed5c26a7 2e0957e5 0f4e6038, #67 I1/A4-5/A8): unbuilt, fmt only. Girsa crates, src-tauri and tsc owed.
- gfind (merge-gfind, f4970d80..22d5e7e8, #67 E3/D2/D4/F5/G5/F4/F1; report says all were already in tree, gaps filled): unbuilt. girsa-app, girsa-note, girsa-search, girsa-mcp, src-tauri owed.
- watch (work/ds11-watch, 6351f357 d66e86c7, on ds10-uat; #483 #481): node rules passed. Adds gate check editor-shortcut: on merge recount gate checks in CONTRIBUTING/README/HANDOFF (scan, notes and watch each add one).
- kedit (#444) done engine-side only (work/kedit, 5 commits). Owed before merge: a follow-up writer that deletes the view's TS copies of the eight editing services (owner rule 12-22). #444 stays open until then.
