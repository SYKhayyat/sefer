Follow-up on your commit 5d6d348d (noteindex, #320) in the worktree ~/.cache/ksav-crew/w-perf (work only here; file ksav/engine/src/noteindex.rs).

Defect found in review: `Open::take` removes the Doc from the table while it is answered, so a concurrent request for the SAME document (the next keystroke, while the last is still being answered) is refused with an error, where before it simply waited its turn; an edit refused this way is lost and the client has to resync.

Fix: keep each held document behind its own lock (e.g. `Arc<Mutex<Doc>>` in the table). Lock the table only to look up / insert / remove and clone the Arc; then lock the document and answer. Same document: requests serialize. Different documents: never block each other. This should delete `take`/`put`/generation and the "changed while it was being answered" refusal. A request holding the Arc of a document that was closed or re-opened meanwhile just answers from its own Arc; that is fine. Handle poisoning as the code does now. Keep the LRU/eviction behaviour.

Add a regression test: two threads editing the same open document concurrently are both answered (neither refused).

Rules: CARGO_TARGET_DIR=/tmp/claude-1000/s/843171278020/scratchpad/target-ds and nice; run only the noteindex tests once (cargo test noteindex). One commit "fix(noteindex): requests for one document queue on its own lock (#320)". Never push, no gh, no web, no subagents.
When done create ~/.cache/ksav-crew/pi/perf2-done containing "ok".
