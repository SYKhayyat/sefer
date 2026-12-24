# Task kexidx: indexes in Word, ODT and EPUB (write only)

Worktree: ~/.cache/ksav-crew/w-kexidx (branch work/kexidx). Read ~/.cache/ksav-crew/pi/ktoc-report.md and the commits
177f243f..d7c29deb it lists: follow the same pattern. #מפתח_ענינים, #מפתח_מקורות, #רשימת_סימונים and #מראה_מקומות are dropped from
Word, ODT and EPUB. Make each a typed block in the model and write a real list with its entries (sorted and grouped as the Typst
prelude does it), linked to the places where the format allows; also LaTeX/ConTeXt where the engine has a native index. Entries marked
inside notes, notes on notes and table cells must be collected too, at any depth. Add tests.
Do NOT run cargo: read types and signatures with care. No gh, web, subagents, bare git stash or pkill; never push.
Commit per index. Report to ~/.cache/ksav-crew/pi/kexidx-report.md
