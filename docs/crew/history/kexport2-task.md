# Task kexport: two export failures

Work only in ~/.cache/ksav-crew/w-kexport2 (branch work/kexport2). Do NOT run cargo (write Rust carefully; report what needs compiling).
node ksav/app/test/rules/uat-uatprint.mjs (release engine: ~/.cache/ksav-crew/uat-bin/ksav) fails two checks:
  - pdf · an orphan sidenote has one marker, not two
  - markdown · an included part is expanded (the included part is dropped)
Find each cause, decide whether the app/engine or the check is wrong, and fix the whole family: every export format
(PDF, HTML, docx, odt, epub, markdown, org, plain) must expand included parts and print each note marker once.
One commit each, each with a test. No new controls: list UI questions. No screenshots. Never push, gh, web, subagents, bare git stash
or pkill; stop only processes you started, by pid. Write the report to ~/.cache/ksav-crew/pi/kexport2-report.md and create ~/.cache/ksav-crew/pi/kexport2-done when finished.
