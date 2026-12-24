# #22 grab-bag — Girsa, no-third-party-data parts

Branch `work/gmisc`, worktree `~/.cache/ksav-crew/w-gmisc`.

## What was already in HEAD (checked, not redone)

- **Item 4 (measurement converter)** — present in `girsa/crates/girsa-app/src/measure.rs`,
  exposed as MCP tool `shiurim` in `girsa/crates/girsa-mcp/src/tools.rs`, tests in
  `girsa/crates/girsa-app/tests/shiurim_are_told_with_their_source.rs` and
  `girsa/crates/girsa-mcp/tests/shiurim_are_told_with_whose_opinion.rs`. Landed in
  `dc86413e` per the issue comment; both opinions (R. Chaim Naeh, Chazon Ish) and a
  caveat are carried, kezayit omitted.
- **Item 5 (encoding / visual order)** — present in
  `girsa/crates/girsa-corpus/src/import/mine.rs`: windows-1255 (`from_1255`),
  ISO-8859-8 detection and punctuation (`is_iso_8859_8`, `from_8859_8`), DOS Hebrew
  (`is_dos_hebrew`), and visual-order turning (`turn_visual`). Tests at lines
  ~1070–1184 (`windows_1255_letters_and_nikud_come_back_as_themselves`,
  `iso_8859_8_keeps_its_own_punctuation`,
  `turning_visual_order_leaves_numbers_and_latin_forwards`).

No new work was needed for either. Nothing in this session touched them.

## Implemented: item 6 — richer deep-link parameters (`girsa://open`)

The Otzaria docs were not available locally and no network/third-party lookup was
done, so the parameter names from the issue (`index`, `m`, `mode`) were implemented
with Girsa semantics, documented in `sefer-crates/crates/girsa-post/src/link.rs` and
`girsa/spec.md` §10.6.

### Grammar

```
girsa://open?ref=<ref>[&index=N][&m=<text>][&mode=tab|beside|fresh]
```

- `index=N` (zero-based, optional): picks the N-th segment the ref's address names,
  in reading order. Out-of-range is a `NoSuch` refusal at landing (the corpus is the
  only place that knows how many segments the address names), never rounded to the
  last segment.
- `m=<text>` (percent-decoded, `+` as space): words to mark on landing. Located with
  the same fold as find-in-this-sefer (pointing, punctuation/gershayim, collapsed
  spaces), returning the drawn-page character offsets the pane highlights in.
  - With `index`, the mark is looked for only in that segment.
  - Without `index`, the first segment the address names that says the phrase is
    the one landed on.
  - A phrase no segment says leaves the place unmarked; it never moves the landing.
  - A mark whose bytes are not UTF-8 drops the mark and keeps the place (a
    highlight is not the place).
- `mode=` (optional): `tab` (default / current tab), `beside` (a pane beside the
  focused one), `fresh` (a new tab).
- A malformed `index` (non-integer, empty, negative, non-UTF-8) or an unknown
  `mode` refuses the whole link, rather than silently landing on the first segment
  or the default tab. `girsa://search` is unchanged and ignores these parameters.

### Files changed

| File | Change |
|---|---|
| `sefer-crates/crates/girsa-post/src/link.rs` | `Mode` enum; `Errand::Open` now carries `index`, `mark`, `mode`; three-way `Param` (absent/value/malformed) so malformed optional params are not mistaken for absent; docs; 8 new tests |
| `sefer-crates/crates/girsa-post/src/lib.rs` | re-export `Mode` |
| `girsa/crates/girsa-app/src/inside.rs` | new `inside::marked_in` — first occurrence of a phrase in one segment, drawn-page character offsets, same fold as `find`; test |
| `girsa/app/src-tauri/src/post.rs` | `Landing` gains optional `mark` (`{from,to}`) and `mode` (omitted when absent); `Opening` struct; `post::land` resolves index/mark/mode; `show` takes an `Opening`; `opened_url` and `/open` pass it; `cite_open` still uses the default |
| `girsa/app/src-tauri/src/adapter_tests.rs` | adapter test for index 0/1, out-of-range refusal (`NoSuch`), mark choosing the line, mark confined to an indexed line, and `mode` serialization |
| `girsa/app/src/api.ts` | `Asked` gains optional `mark?: {from;to}` and `mode?: "tab"\|"beside"\|"fresh"` |
| `girsa/app/src/main.ts` | `whenAskedFor` maps `mode` onto `openFound`'s `here`/`fresh` and, when `mark` is present, calls the existing `pane.goToWords(id, from, to)` |
| `girsa/spec.md` | §10.6 deep-link sentence documents the three parameters |

### What was run / not run

- Run: `rustfmt --edition 2021` (formatting only, permitted); `rustfmt --check` passed
  on every touched Rust file; `node --experimental-strip-types --check` passed on
  `girsa/app/src/api.ts` and `girsa/app/src/main.ts` (syntax only).
- **Not run (as instructed for this writer-only batch):** `cargo build/check/test/
  clippy`, `tsc`, `npm test`. All Rust tests and the adapter test are written but
  unrun; the TypeScript is parse-checked but not type-checked. The next batch must
  run those gates.

### Commits (one per step, not pushed)

```
30e2bff9 girsa-post: read index, m and mode off a girsa://open link (#22)
85e44dab girsa-app: locate a deep link's m= words inside one segment (#22)
2b59e499 girsa shell: resolve a deep link's index, mark and mode before landing (#22)
a6e45795 girsa window: honour a deep link's mode and mark (#22)
```

`.comtai/` and other tool files were not touched or committed.

## UI needed (collected for the one design pass)

No new buttons or screens were added. Items to settle in the design pass:

1. **Windows Jump List (still open from item 6).** The deep-link grammar now has
   enough to back jump-list tasks (`girsa://open?ref=…&mode=fresh` for recent
   seforim, `girsa://search?…` for a search task), but the Windows shell registration
   (`ICustomDestinationList` / a Tauri plugin) is not implemented: it needs
   Windows-only code and a compilation that this writer-only session cannot run.
   Decide whether a query-less `girsa://search` task should open the search panel
   focused (currently `q` is required and empty `q` is refused).
2. **`?m=` presentation.** The window currently marks the words with the existing
   `goToWords`/`markWord` selection highlight (same as the find bar). If the design
   wants a persistent highlight or a dismissible mark chip for an external link
   instead of a text selection, that is a window design decision.
3. **Dictionaries (items 1–2).** MCP tools for Aramaic–Hebrew and rashei tevot are
   in HEAD (`fa1d096e`); a window surface/entry point for them is the UI needed.
4. **Daf Yomi Yerushalmi (item 3).** Needs the calendar data/ruling; its display in
   the window is pending.
5. **External catalogs (item 7).** Network feature, still needs the §14 network
   ruling and an explicit button.
6. **Measurement converter (item 4).** Exposed over MCP as `shiurim`; no window
   entry point/panel yet.
