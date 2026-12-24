# Task: each backend uses its own strengths (Typst, LaTeX, ConTeXt)

You work in ~/.cache/ksav-crew/w-engines, a git worktree of Ksav on branch work/ds9-engines.

The owner's words: make sure the engines (LaTeX, ConTeXt, Typst) don't just match, but that we can use
the unique features of each, like parallel texts and notes on notes (reledmac, I think).

1. Survey first. From the code, list what a .ksav document can say today and what each backend does with
   it. Then list what each engine can do that we do not reach: at least reledmac (several critical
   apparatus series, familiar footnote series, lemma and line-number notes, notes inside notes),
   reledpar (synchronised parallel texts and pages), bigfoot/manyfoot, ConTeXt (note classes, nested
   notes, column sets, streams, layers, side-by-side), and Typst's own. Do not trust memory: prove each
   feature with a small Hebrew test file that you COMPILE. A TeX Live is at ~/.cache/ksav-crew/texlive (see flake.nix
   for how ConTeXt and Typst are provided). Running lualatex, context or typst on small files is
   allowed; cargo and npm are still not. Say which features failed, including right-to-left failures.
   Write this as docs in the report as a table: feature x engine = works / works with limits / no.
2. Then implement, engine side, the two the owner named: notes on notes (a note attached to a note, more
   than one level, separate series) and parallel texts (check what issue #277 already did and extend it).
3. Where one backend can do something another cannot: never drop text silently. Keep the text, warn with
   a sentence, and let the writer choose the backend. Do not water a feature down to the weakest engine.
4. Where new .ksav syntax is needed, use the smallest addition consistent with the grammar and list each
   one in the report as a choice the owner may change.

Another writer is changing how both TeX writers escape output (issue #329), so keep your edits to the
TeX writers small and put new emission in its own functions or files.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No screen or button changes: describe the UI needed in the report.
- Report to ~/.cache/ksav-crew/pi/engines-report.md (the table, what changed, commits, what is unbuilt, open choices).
