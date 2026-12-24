# Task: update the Girsa app itself from a USB stick (Girsa #21, owner approved)
Cwd: ~/.cache/ksav-crew/w-g21, branch merge-g21 (continue on it). Context: ~/.cache/ksav-crew/pi/g21-report.md item 4, ~/.cache/ksav-crew/pi/g21-issues.md, girsa/crates/girsa-app/src/newer.rs, the release workflow in .github/.
Build: an offline app update that verifies an Ed25519 signature over the installer/release file (and its version, so an older or other-platform file is refused) against a public key compiled into the app, then installs or hands off to the platform installer. Use an established, maintained signature crate or the Tauri updater's minisign format if the tree already depends on it; never write your own cryptography. Include the signing step for the release workflow reading the private key from a CI secret. Do NOT generate or commit any private key; with no public key configured the updater must refuse everything and say so. Tests use a throwaway key generated inside the test.

## Rules (writer-only task)
- You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm, tsc. 'cargo fmt' is fine. Read real signatures before using them.
- Commit per step. Never push, gh, web or subagents. Never bare git stash, pkill, cargo clean.
- No user interface changes: describe the needed UI in the report (it is collected for one UI pass).
- Report to ~/.cache/ksav-crew/pi/usb-report.md (DONE|PARTIAL|SKIPPED, commits, what is unsure to compile, exact steps the owner must take to create the key, UI needed), then create ~/.cache/ksav-crew/pi/usb-done.
