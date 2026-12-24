## sefer-crates #1 [Low/bug] Address::parse silently drops empty levels
Evidence: crates/girsa-ref/src/address.rs:93-98 filter empty parts, so 1: parses as Some(1) contradicting doc 89-91. Promotes seif-level to siman-level. Fix: reject empty parts.

## sefer-crates #2 [Low/bug] Lexicon keeps first-seen titles per slug
Evidence: crates/girsa-ref/src/lexicon.rs:78-85 or_insert_with first row; short variant becomes he_title/en_title. Fix: prefer canonical row.

## sefer-crates #3 [Low/bug] cite daf spacing relies on fragile suffix check
Evidence: crates/girsa-cite/src/lib.rs:256-258 ends_a_daf ends with ./:. Named level ending ./: takes wrong branch. Fix: typed is_daf flag.

## sefer-crates #4 [Low/bug] Resolution dedups only adjacent entries
Evidence: crates/girsa-ref/src/resolve.rs:68-75 dedup_by without sort. Non-adjacent dupes show twice. Fix: sort+dedup.

## Girsa #64 [Blocked/on sefer-crates] a Source Packet carries a range and no words, so /quote regenerates different words under the same citation
## The claim

A Source Packet carries which characters of the quoted place a quote is, and **not the words**. So after any change to the text — a reader's own correction, or a corpus update — Girsa regenerates a *different* quote under a *correct-looking citation*, and says nothing.

This is #43's defect one layer up. `girsa_corpus::span`'s header has said *"an offset is not a place"* since W27, and every stored range in Girsa now carries the words it named — except this one, which crosses the repository boundary.

## Evidence

`girsa-source`'s own note on `Range` says the offsets are *"characters — not bytes — of the segment's text **as it was shown**"*. It is explicit that this is a fact about a text at a moment:

- `crates/girsa-app/src/sending.rs:571` — `slice()` clamps the offsets against **today's** text and returns whatever falls there. The clamp is deliberate ("an offset past the end of a line is what arrives when the reader drags past the last word") and it is what makes this silent: a drifted range does not fail, it returns a plausible slice.
- `crates/girsa-app/src/sending.rs:514` — `quote()` takes `range: Option<Range>` and has no way to check it, because nothing told it what the words were.
- `crates/girsa-desk/src/refreshing.rs:132` — `Refreshed::range` carries the characters back *"unchanged: refreshing a quote is the same words, re-read, and a range that moved would be a different quote"*. **The comment names the failure and the code does nothing about it.**
- `girsa_ksav::cited_in` returns `Cited { reference, range }` and no text, so the desk cannot check it either — the words are in the `.ksav` document, and only Ksav can read them.

### A reproduction that needs no corpus

```sh
cargo test -p girsa-app --test a_quote_survives_a_correction_above_it
```

(written alongside the fix; it fails today, in the shape the sibling test in
`crates/girsa-app/tests/a_commentary_stays_on_the_words_it_names.rs` fails —
same root, one layer up.)

## Why it is not fixed here

BUILDER.md §0.1 puts **Source Packet field changes on the STOP AND ASK list**: a semver break in `sefer-crates` and a coordinated release of both applications. The words have to ride on the packet, and the packet is `girsa-source`'s — a different repository, pinned here at rev `7d64cba` (0.5.6).

## Proposed shape

One optional field beside `Range`, not inside it:

```rust
pub struct Range { pub from: usize, pub to: Option<usize>, }

/// The characters `from..to` named, so a range that has rotted can be found
/// again. `None` on a packet written before this field existed.
#[serde(default, skip_serializing_if = "Option::is_none")]
pub was: Option<String>,
```

`girsa_corpus::span::Anchored` is the rule to apply it with — `locate` first on
the offsets, then the words if the offsets have rotted, and **nothing** if the
words are there twice. Girsa's side then needs `sending::quote` to hand that
`Range` to `Anchored::place` instead of to `slice`, and `girsa-desk` to pass
`cited.was` through `Wanted`.

An **optional** field does not need a `PACKET_SCHEMA_VERSION` bump — `girsa-source`'s own note says so, and says why the *required* case is different. An older Ksav keeps ignoring it; an older Girsa keeps regenerating whole. That is the shape §10.1 already has for `note`.

## Acceptance

Send half a se'if to Ksav. Correct a word **above** the half in Girsa. Refresh
the document. It comes back as the same words, re-read — not as the words that
now sit at those offsets.

## Acceptance of the *refusal* half

A packet whose words are gone, or there twice, regenerates **whole** and says so
in the row's `trouble` — never as a plausible slice of somebody else's text.


