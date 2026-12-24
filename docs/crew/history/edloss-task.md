# Task edloss: editor commands that lose the writer's text

These are open issues; full text below.

## #487 The offer to rewrite a list in argument form deletes text between its items
The editor's one-click offer to put a list into the argument form drops everything in the list that is not an item's first body. The dropped text prints before the click and is gone after it. Nothing tells the writer.

**Reproduced** by running `bracketLists` from `origin/main` (b98acdc7):

| Before | What the offer writes |
|---|---|
| `#רשימה[לפני #פריט[אלף] באמצע #פריט[בית] אחרי]` | `#רשימה(פריט[אלף], פריט[בית])` |
| `#רשימה[#פריט[אלף][המשך] #פריט[בית]]` | `#רשימה(פריט[אלף], פריט[בית])` |
| `#רשימה[#פריט(סמן: [–])[אלף] #פריט[בית]]` | `#רשימה(פריט[אלף], פריט[בית])` |

For the first row I also compiled both forms with a local build. Before, the page shows לפני, באמצע and אחרי. After, only אלף and בית. For the other two rows I checked only the text, not whether they print.

**Cause.** `bracketLists` in `app/src/lists.ts` rebuilds the list from its item children, and takes only `k.bodies[0]` of each. Text between items, further bodies and an item's own arguments are never copied. `app/src/bracket-lint.ts` applies the result over the whole list.

The Rust port on `work/kint` (`bracket_lists` in `engine/src/edits.rs`) reads the same way, so it needs the same fix before it merges.

**Expected.** No text is lost. Either carry the loose text, extra bodies and arguments across, or do not make the offer for a list that has them.

**Test.** For any list the offer is made on, every piece of its text is still there afterwards. Include the three rows above.

Found while working on the design; not fixed.


## #485 Moving an inline note drops its tier command and every other argument
`retargetNote` (ksav/app/src/notes.ts) rewrites an inline note from its body and `pickLine`, which writes only `#הערה` and the destination. A tier command (`#הערה_ב`, `#מדור_א`) and named arguments (size, quote, name, id) are lost. The deferred path keeps them. Expected: only the destination changes. Found by reading the code; not yet reproduced in the app.

## #483 UAT.ksav carries a pasted shell heredoc footer (`EOF` and an absolute command line) that compiles into the acceptance PDF
**What happens.** In `UAT.ksav` the document body closes at line 131 (`]`), but lines 132-133 are:

```text
EOF
~/ksav/ksav/engine/target/release/ksav ~/ksav/UAT.ksav /tmp/uatout 2>&1 | head -40
```

They are outside the `#document(...)[…]` call but still in the file, so the engine treats them as prose. Compiling the file with the release binary produces `/tmp/uatout-ksav/UAT.pdf` with 4 pages, and the last page's text contains `EOF ~/ksav/ksav/engine/target/release/ksav … | tmp/uatout 2>&1 | head −40` (the shell command is printed into the workbook). `ksav/engine/tests/model.rs:263-269` reads `UAT.ksav` and compares pages/read-back, so it treats the footer as valid document text and never flags it. This is a defect in the acceptance document, not in the product's rendering, and it is why a reader of the acceptance PDF sees a shell prompt after "Report any mismatch."

**What should happen.** `UAT.ksav` should end at line 131 (`]`) with no heredoc terminator or command line. Add a small check over `UAT.ksav` (in `test/rules/uat.mjs` or the engine model test) that the workbook has only its numbered sections and no shell-command/`EOF` lines, and that it still compiles to its workbook pages; the acceptance document should not be able to acquire tool output silently again.

**How to reproduce.** `sed -n '128,133p' UAT.ksav` shows the footer. Compile it with the release binary (`ksav UAT.ksav /tmp/uatout`), then read the last page's text (for example with `node -e` importing `ksav/app/test/rules/pdf.mjs`'s `readPdf`) and search for `EOF` and `~/ksav/ksav/engine/target/release/ksav`; both are present on page 4.

After the three: hunt every other command that rewrites, moves, converts or wraps existing text and check none of it drops text, arguments or formatting.

Work only in ~/.cache/ksav-crew/w-edloss (branch work/edloss). Do NOT run cargo and do not build (write Rust carefully; report what needs compiling). You may
run single node tests in ksav/app. Fix the whole family, not one example, one commit each, each with a small test.
No new controls or redesign: list UI questions. No screenshots. Never push, gh, web, subagents, bare git stash or pkill; stop only your
own processes by pid. Write the report as you go to ~/.cache/ksav-crew/pi/edloss-report.md and create ~/.cache/ksav-crew/pi/edloss-done when finished.
