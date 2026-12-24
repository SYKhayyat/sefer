# gquote (Girsa #64) — report

## Is the block gone?

Yes. The block was *"the fix is a Source Packet field change in `sefer-crates`
(pinned at rev `7d64cba`, 0.5.6) plus a coordinated release of both
applications."* Sefer-crates is now a path dependency inside this one
repository, and the field already exists:

- `sefer-crates/crates/girsa-source/src/lib.rs`: `SourcePacket.was:
  Option<String>` beside `range`, no schema bump, filled by
  `SourcePacket::new`.
- Already landed in this history (not redone): `a7b5346f` (the Rust half,
  `girsa-ksav::mekor_with_words`, `Anchored::place` in `/quote`, `ksav.typ`
  accepts `מילים:`) and `960bc983` (the pen's own `citation.ts` writes
  `מילים:`).

## What was still missing and is now done (commit `4511ed42`)

Issue #64's old half: a packet **carrying a range and no words** (written
between the two fields) was used at its stored offsets with no sign that the
words could not be checked. After a correction above the quote it still came
back as a different slice under the same citation, silently.

- `girsa/crates/girsa-app/src/sending.rs`, `quote`: when a partial range is
  present and `was` is absent or empty, the words still come back from the
  stored range (the packet is read, not refused) and `trouble` carries
  `WORDS_UNRECORDED` — *"…regenerated from the stored range and could not be
  checked"*. A whole-place citation (`range` absent or `all()`) stays quiet:
  there is no slice that can have moved, and hand-written `#מראה_מקום(מקור:)`
  citations must not read as trouble.
- Through `girsa_desk::refreshing`, that reason travels as the refresh row's
  `trouble`, which Ksav's engine already passes to the panel.
- Doc notes updated on `Wanted::Parsed::was` (girsa-desk) and on Ksav's
  `post::Refreshed::trouble`.

### Tests added (not run — writer-only batch)

- `girsa-app::sending` tests: an old packet with a partial range and no words
  reads and says regenerated; a whole-place old packet carries no trouble.
- `girsa-app/tests/a_quote_survives_a_correction_above_it.rs`:
  `an_old_packet_with_no_words_still_quotes_and_says_it_was_regenerated` — the
  words move after a correction above and the result says so.
- `girsa-desk::refreshing` tests: a `תווים:`-only document refreshes and its
  row says regenerated.
- `girsa-ksav` tests: a document written before `מילים:` still reads its range
  with `was: None`.
- `ksav/engine/tests/from_girsa.rs`: an old packet (no `was` in the JSON) still
  inserts, writes `תווים:` and no `מילים:`, and compiles on the real page.

### Checks

- Ran: `rustfmt --edition 2021 --check` on all six touched files — clean.
- Not run (per the task): `cargo test`, `cargo clippy`, `cargo check`,
  `npm test`, `tsc`. No fixture regeneration was needed: the checked-in
  `ksav/engine/tests/fixtures/girsa-packet.json` already matches the packet
  shape, and the new tests build their old packet by clearing `was`.

## UI needed (collected for the design pass; none built)

- The Ksav refresh panel (`ksav/app/src/girsa.ts`, `showRefreshed`) already
  renders `trouble` rows and hides the replace button for them. For a
  regenerated row (old citation, or words gone) the writer therefore sees the
  reason and the new words but has **no button to accept them**. An *accept
  this regenerated text* affordance on those rows would close the loop.
- Optional: a panel hint that a citation holds no stored words (`מילים:`), so
  a writer knows a later refresh of it cannot follow a correction above the
  quote until the quote is re-made from Girsa.

## Note for a follow-up (not changed)

`POST /quote` in `girsa/app/src-tauri/src/post.rs` replies with
`sent.packet.to_json()` and drops `sent.trouble`. Nothing in the tree calls
`/quote` today (Ksav uses `/refresh`), so no caller loses the reason now; if a
caller is ever added it needs the trouble on the reply.
