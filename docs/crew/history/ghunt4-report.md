# ghunt4 — bugs found and fixed in sefer-crates

Worktree: `~/.cache/ksav-crew/w-ghunt4`, branch `work/ghunt4`, base `55ed6805`.
No `cargo build/check/clippy/test`, `npm test`, `tsc` or other build was run (writer-only task).
What ran: `rustfmt --edition 2021 --check` on all five edited files (clean), `git status` (clean).
Every test below is written and **unrun**. Nothing was compiled. No UI was changed.

Earlier pi reports were read first; none of these six is in `crates-report.md`
(sefer-crates #1–4), `gpacket-report.md` or the ghunt/ghunt2/ghunt3 notes.

## Commits (6, one per bug, each with an unrun test)

1. `2a9905e9` **post: a URL whose first bytes are Hebrew panics `deep_link` instead of being refused**
   `sefer-crates/crates/girsa-post/src/link.rs` — the scheme check was
   `url[..scheme.len()].eq_ignore_ascii_case(scheme)`. A URL handler is an entry point the
   whole machine reaches, and when the URL does not have a character boundary at byte 5
   (`"אבגדהוז"` is seven two-byte characters) that slice panics. The prefix and the rest
   are now taken through `str::get(..)`, so a prefix that is not a whole number of
   characters is refused with `None` like any other unrecognised scheme.
   Test (unrun, `link::tests`): `a_link_that_is_not_ascii_is_refused_rather_than_panicking`.

2. `e99ef820` **ref: a bare range completed against the reader's place loses its end**
   `sefer-crates/crates/girsa-ref/src/resolve.rs` — `resolve_reading`'s no-title branch
   destructured `parse_span` as `(partial, _)`, so a citation like `סעיף ה-ז` typed while
   standing in Orach Chayim `121:3` came back as the point `121:5` instead of the span
   `121:5-6`. It now builds `Ref::span` when a `to` is present (completing only the start
   against the context, as the title branch already does).
   Test (unrun, `resolve::tests`):
   `a_partial_span_completed_against_the_reader_keeps_its_end`.

3. `c81e8022` **settings: saving a Ksav theme wipes Girsa's other `look` fields**
   `sefer-crates/crates/ksav-settings/src/lib.rs` — `ReaderSession::apply` checked for an
   existing `look.theme` and, finding none, replaced the whole `look` object with an empty
   one before inserting `theme`. A session with `"look": {"line_height": 200, "font": "David"}`
   and no theme (an older Girsa session, or one written before `theme` existed) lost every
   other `look` field on the next Ksav save. It now only creates a fresh object when
   `look` is absent or not an object.
   Test (unrun, `boot_tests`):
   `a_look_block_without_a_theme_keeps_its_other_fields_when_one_is_written`.

4. `ec2ebf67` **ksav read: a stray closing bracket in a setting underflows the nesting count**
   `sefer-crates/crates/girsa-ksav/src/read.rs` — `setting()` decremented `depth` for every
   `)` or `]` without checking that one was open; a half-typed document such as
   `#טבלה(עמודות: 2])` panicked in a debug build (and wrapped to `usize::MAX` in release),
   violating `read`'s "never fails; this runs over files a person is in the middle of
   typing". A closer at depth 0 now ends the setting.
   Test (unrun, `read::tests`): `a_stray_closing_bracket_in_a_setting_does_not_panic`.

5. `5592bc36` **ksav read: a table without `עמודות` put header and body into one row**
   `sefer-crates/crates/girsa-ksav/src/read.rs` — `table`'s comment stated that a row ends
   when the column count says so *or when the kind of cell changes*, but only the column
   count was implemented. `#טבלה(כותרת_תא[א], כותרת_תא[ב], תא[1], תא[2])` came back as one
   four-cell row marked as a header. A cell whose `header` flag differs from the row's now
   flushes the row first.
   Test (unrun, `read::tests`):
   `a_table_without_columns_still_starts_a_new_row_when_the_cells_change_kind`.

6. `11859b84` **hebrew: `GershayimDropped` only dropped the ASCII pair**
   `sefer-crates/crates/girsa-hebrew/src/variants.rs` — the rung filtered
   `CANONICAL_GERESH`/`CANONICAL_GERSHAYIM` (`'`/`"`) only. A word carrying the marks the
   corpus actually prints (`U+05F3`/`U+05F4`, `גמ׳`, `שו״ע`) or the curly quotes a word
   processor produces (`שו”ע`) got no offer from the rung at all. It now filters with
   `is_geresh`/`is_gershayim`.
   Test (unrun, `variants::tests`):
   `gershayim_written_the_way_the_corpus_writes_them_are_dropped_too`.

## Found, not fixed (for the record)

* `ksav-settings` `ReaderSession::apply` replaces the whole `writer` object from the typed
  `Writer`, so a field written into `writer` by a newer Girsa/Ksav is dropped on an older
  Ksav save — the doc-comment's promise that unknown fields survive a Ksav save holds at
  the root (Girsa's `workspace`, `text_size`, …) but not inside `writer`. A faithful fix
  needs a merge keyed on the known camelCase field list; left for a decision rather than a
  hand-written duplicate of the schema here.
* `girsa-ref/src/resolve.rs` splits `ברכות ב, א` into two levels `2:1`; `girsa_ref::daf`
  documents `ב, א` as the comma spelling of `2a`. The comma is ambiguous with the
  multi-level form Otzaria also uses (`במדבר, י, ב, א`), so changing it needs a rule for
  when a comma is the amud and when it is a level separator.
* `girsa-post/src/link.rs` `decode` accepts a `+` sign in a percent escape (`%+1`) through
  `u8::from_str_radix`, decoding a control byte instead of leaving a literal `%`; it is a
  corrupted-link edge rather than a real citation.

## UI needed

None. No user interface was changed, and none of the six fixes needs a button, screen or
control.

## Checks run / not run

* Run: `rustfmt --edition 2021 --check` on all five edited files (clean); `git status` clean.
* Not run: any `cargo` command, tests, `npm test`, `tsc` — per the writer-only rules. All six
  tests above are unrun and may need a compile fix when the batch build runs.
