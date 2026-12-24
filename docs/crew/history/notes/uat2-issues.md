# #481 UAT 28: nothing watches that Ksav opens from its installed shortcut, and a stale Start-menu link into a deleted build tree still leaves the shortcut doing nothing

**What happens.** UAT.org line 28 says: "Now, ksav will not open, even when I click the keyboard shortcut." #195 found a reproducible cause on Windows, not in the window code: the Start-menu shortcut was dated 4 August and pointed into `…\Videos\Ksav\ksav\app\src-tauri\target\release\app.exe`, a build tree whose `app.exe` no longer exists, and the `ksav://` registration pointed there too. The application now notices the stale protocol registration (`ksav/app/src-tauri/src/lib.rs:1383-1418`, `scheme.rs`, and its unit tests cover the four outcomes of `decide`), and the log says "was registered to …, which is gone — taking it back". But the Windows `.lnk` itself is never checked or repaired, and no check in the tree launches the installed application by its shortcut, or fails when a launcher points at a deleted binary. #195 was closed with `docs/troubleshooting.md` and a decision to defer app-side `.lnk` resolution. `test/rules/uat.mjs` now records line 28 as `unfiled` with no watcher.

**What should happen.** Either (a) a check in the desktop shell or the release smoke test proves that launching the installed Ksav from its shortcut works and that a shortcut or `ksav://` registration pointing at a deleted executable is detected and reported/taken back, or (b) an open issue tracks the deferred `.lnk` repair so the complaint is not only a documentation note. The complaint is not "the scheme handler is claimed wrongly" (that is fenced in `scheme.rs`) but "clicking the installed shortcut does nothing and the writer is not told why".

**How to reproduce.** On Windows: install or copy Ksav to a temporary path, create a Start-menu/desktop shortcut to `ksav.exe` there, delete that folder, then press the shortcut. Nothing opens (the shortcut's target is gone). The same machine's `%LOCALAPPDATA%\org.ksav.app\logs\Ksav.log` shows the stale `ksav://` registration message quoted in #195. On Linux, the equivalent is a `.desktop` `Exec=` line pointing at a deleted binary. `ls -l` the shortcut / inspect the `.lnk` target, then run the installed binary from the current path: the app itself starts, so the failure is the unverified launcher path, not the engine build.


# #483 UAT.ksav carries a pasted shell heredoc footer (`EOF` and an absolute command line) that compiles into the acceptance PDF

**What happens.** In `UAT.ksav` the document body closes at line 131 (`]`), but lines 132-133 are:

```text
EOF
~/ksav/ksav/engine/target/release/ksav ~/ksav/UAT.ksav /tmp/uatout 2>&1 | head -40
```

They are outside the `#document(...)[…]` call but still in the file, so the engine treats them as prose. Compiling the file with the release binary produces `/tmp/uatout-ksav/UAT.pdf` with 4 pages, and the last page's text contains `EOF ~/ksav/ksav/engine/target/release/ksav … | tmp/uatout 2>&1 | head −40` (the shell command is printed into the workbook). `ksav/engine/tests/model.rs:263-269` reads `UAT.ksav` and compares pages/read-back, so it treats the footer as valid document text and never flags it. This is a defect in the acceptance document, not in the product's rendering, and it is why a reader of the acceptance PDF sees a shell prompt after "Report any mismatch."

**What should happen.** `UAT.ksav` should end at line 131 (`]`) with no heredoc terminator or command line. Add a small check over `UAT.ksav` (in `test/rules/uat.mjs` or the engine model test) that the workbook has only its numbered sections and no shell-command/`EOF` lines, and that it still compiles to its workbook pages; the acceptance document should not be able to acquire tool output silently again.

**How to reproduce.** `sed -n '128,133p' UAT.ksav` shows the footer. Compile it with the release binary (`ksav UAT.ksav /tmp/uatout`), then read the last page's text (for example with `node -e` importing `ksav/app/test/rules/pdf.mjs`'s `readPdf`) and search for `EOF` and `~/ksav/ksav/engine/target/release/ksav`; both are present on page 4.


