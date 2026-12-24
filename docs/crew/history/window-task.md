# Task: survey for merge step 4 (one window) — read and write a document, change no code
Cwd: ~/.cache/ksav-crew/w-window, branch merge-window-survey. Plan: ~/ksav/decisions/2026-12-22-merge-plan.md. Ksav's app is ksav/ or app/ at the root, Girsa's is girsa/app.
The owner says: we maintain duplicates, and the same problems (window management, scrolling) keep appearing in both; a library buffer and a writing buffer should sit side by side.
Write decisions/one-window-survey.md: (1) every duplicated concern (panes/windows, scrolling, keymap, palette, settings, i18n, RTL, search boxes, theming) with file:line on both sides and rough size; (2) window-management and scrolling bugs from git history and docs, grouped by root cause, and which still exist; (3) which implementation to keep for each, with the reason; (4) a migration in small steps, each testable; (5) the UI questions only the owner can answer, each with options and a recommendation, in plain short words. Cite what you read; mark guesses as guesses. Commit the document.

## Rules
- Read-only apart from that document. No builds, push, gh, web or subagents. Never bare git stash or pkill. Do not commit .comtai/.
- Report (short) to ~/.cache/ksav-crew/pi/window-report.md, then create ~/.cache/ksav-crew/pi/window-done.
