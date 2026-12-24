# Trust and provenance — Girsa #67 (branch `merge-gtrust`)

Worktree: `~/.cache/ksav-crew/w-gtrust` (Girsa code under `girsa/`).
Writer-only run: no `cargo build`/`check`/`clippy`/`test`, no `npm test`, no `tsc`.
`cargo fmt --check` is clean. Tests were written alongside and are **unrun**.

## Audit first — what was already there

- **I1 (page proof status and book aggregate):** already in the tree from
  `b5dd3e1d` — `girsa_app::proof` (`ProofLevels` in
  `personal/proof-levels.json`, `page`, `set_level`, `book`), `ProofPage` /
  `ProofBook` in `view.rs`, `proof_page` / `set_proof_level` commands, the book
  page's `proof` field, and the scan header picker. **Not rebuilt.** The missing
  half was the badge on shelf/tab/search rows (the PLAN for `b5dd3e1d` itself
  says those were not built).
- **A4 / A5 / I5 (a sefer's own page and its credits):** already complete from
  `a7747665` — `girsa_app::book::Credit::lines` generates source, edition,
  provenance and licence from `Work`; `book_about` builds `BookView`;
  `book_details` / `book_note` commands; the print sheet
  (`girsa_app::printing::header`) and the `.docx`/`.txt` export header
  (`girsa_export::header`) use the same generator. **No rebuild and no
  behaviour change**; the commit below only adds the missing regression fence.
- **A8 (duplicate warning and book status):** the import warning existed as
  `Shelf::looks_like_duplicate`, but compared **titles only**; the status column
  did not exist. Extended and added.

## Commits

1. **`ed5c26a7` — `proof: a scan's proof badge reaches the shelf, tab and search rows (#67 I1)`**
   - `girsa_app::proof::ProofLevels::badge(slug, pages)` and
     `proof::badge(shelf, levels, slug)`: the aggregate for a scan the reader
     has marked at least one page of; `None` for text works, unmarked scans,
     unknown slugs and damaged sefers. Reads a scan's page count only when the
     reader has recorded a proof level for it, so listing a shelf does not open
     every scan.
   - `Card.proof: Option<ProofBook>` (shelf rows, recent, name search and tab
     `titles`) and `HitRow.proof: Option<ProofBook>` (search results) in
     `crates/girsa-app/src/view.rs`; `api.ts` interfaces updated to match
     (wire-test field names).
   - Shell wiring in `app/src-tauri/src/commands/shelf.rs` and
     `commands/search.rs` (search rows ask once per sefer per page of results).
   - Tests written: `proof.rs` unit tests for `ProofLevels::badge` and for a
     real two-page PDF added through `read_mine`/`add_mine`.

2. **`2e0957e5` — `credit: pin the sefer's own record on its page and on the printed sheet (#67 A4-A5, I5)`**
   - No engine rebuild: A4/A5/I5 were already implemented. Added
     `crates/girsa-app/tests/a_sefer_says_where_it_came_from.rs` pinning that
     `book_about`'s credits and `printing::header` both carry the fixture
     record's source/edition/provenance, that an absent licence is not
     invented, and that a record with terms (the in-memory Shulchan Arukh)
     puts edition, provenance and licence on the panel and the sheet.

3. **`0f4e6038` — `status: a sefer's status column and a content duplicate check on import (#67 A8)`**
   - `Shelf::looks_like_duplicate` now takes `&ImportedWork` and warns on the
     normalised title as before, **or** on the same file size **and** the same
     first segment with words (normalised, whitespace removed). Same size with
     a different opening is not a match; an unread scan (no words) is left to
     its title. Adapter updated to pass the imported work, not just its `Work`.
   - New `girsa_app::status::of(shelf, slug, index_path)` and
     `view::BookStatus { indexed, ocr_partial, corrected }`:
     - `indexed`: a text work whenever an index exists; a scan only when every
       page has been read; false when there is no index.
     - `ocr_partial`: a scan with some pages read and some not (from
       `girsa_scan::Words` / `Job`, never a page-number guess).
     - `corrected`: `shelf.fixes().touches(slug)` or a corrected scan page.
   - `Card.status`, `HitRow.status`, `BookView.status`; shell wiring fills them
     in `commands/shelf.rs` (`card_with`, `book_details`) and
     `commands/search.rs` (`with_row_facts`); `api.ts` interfaces updated.
   - `girsa_scan::Words::fixes_count()` added for the scan half of `corrected`,
     with an assertion in the existing words test.
   - Tests written: `status.rs` unit tests (text work indexed only with an
     index and corrected only when fixed; real two-page PDF scan: unread →
     partial → corrected), duplicate tests for title and for same-size/same-
     opening vs same-size/different-opening, and an adapter test
     (`a_shelf_row_and_the_book_page_carry_the_sefer_status`).

## What is not built / honest limits

- **No test or build was run** beyond `cargo fmt --check` (writer-only rule).
  In particular the new `status.rs` / `proof.rs` tests and the adapter test
  are unverified by a compiler.
- **I1 shipped proof in the corpus layer:** not added. Girsa has no shipped
  proof levels in the corpus, only the reader's layer; inventing corpus proof
  data would be guessed data.
- **A8 status is derived, not stored** — it recomputes from the index path,
  page readings and corrections; a rebuild/OCR/fix changes it with nothing in
  the catalogue to migrate. For a text work `indexed` means *an index exists*
  (the index has no per-work presence query exposed here); a note newer than
  the index is the existing layer-gap sentence, not a per-row distinction.
- **A8 hidden-without-removal** (site's hide toggle) was not added; only the
  status column and the duplicate warning asked for in the task.
- **A4/A5 place of printing / file size** not added: `Work` has no place field
  and neither the corpus nor the reader's files record it here; no guessed
  fields. The panel's existing identity (author, era, date, categories),
  edition, provenance, licence, counts, OCR/proof status and credits stand.

## UI each item needs (collected for one design pass)

- **I1:** Render the existing `proofBadge`/`proofMarks` helper (`app/src/proof.ts`)
  when `card.proof` (shelf rows, recent, tab strip) or `hit.proof` (search
  result rows) is non-null: ✓ all pages checked, ✓✓ all pages read, or the
  percentage; omit the badge when null (text works and unmarked scans). The
  book page and scan header already draw it.
- **A4 / A5 / I5:** No new UI needed — `bookview.ts` already draws identity,
  edition, provenance, licence, counts, proof/OCR status, note and the
  Sources & credits section from `book.credits`; the print sheet already draws
  the generated credit lines. If the design wants the site's literal
  "licence on the last page" beyond the verdict's print sheet, that is a print
  layout question, not engine data.
- **A8:** Add a status column/label to the shelf row (and optionally search
  row/book page) from `status`: show `waiting for OCR` when a scan has
  `!indexed && !ocr_partial`, `OCR partial` when `ocr_partial`, `indexed` when
  `indexed`, and a `corrected` marker when `corrected` (these are independent
  facts, so `corrected` can sit beside the other state). The import duplicate
  warning already renders `Dropped.duplicates` in the window; when a match came
  from size+opening rather than the title, the same warning wording works but
  the UI may say which field matched if it wants to be specific.
