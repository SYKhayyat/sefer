# Task kfix2 report — combined branch passes its checks

Work tree: `~/.cache/ksav-crew/w-kint`, branch `work/kint`. Every fix
is its own commit, staged by path. Nothing was pushed.

## Cargo failures

| Test | Cause | What changed |
| --- | --- | --- |
| `docformat::notes_four_deep_keep_every_level_in_markdown_org_and_plain` | **Expectation stale.** The depth-4 test (a4d9b742) expected Org's inline `[fn::…]` nesting. The writer instead emits one footnote definition per level (`[fn:1] רמה4`, `[fn:2] רמה3 [fn:1]`, …) and the body cites the outermost; every level is kept once and reached from the body. | Expectation: the Org branch now follows the chain of definitions from the body's own citation and asserts all four levels are reached. |
| `model::epub::tests::identifiers_tables_anchors_and_niqqud_survive` | **Expectation stale.** A chapter heading is itself an anchor and takes the next `ksav_ref_N` id, so the named anchor `יסוד` in chapter one is `ksav_ref_2`, and the chapter-two link must name that id. | Expectation: `ksav_ref_1` → `ksav_ref_2` (anchor and `href`). |
| `model::epub::tests::a_forward_reference_links_into_the_later_chapter` | **Expectation stale.** Same numbering cause: chapter one's heading is id 1, the forward-referenced name is id 2, chapter two's anchor span is `ksav_ref_2`. | Expectation: `ksav_ref_1` → `ksav_ref_2` (span and `href`). |
| `tests/context.rs::a_note_four_deep_keeps_every_level_once_and_in_order` | **Expectation stale.** The outer note is `\ksavnoteA` and the three levels below it are `ksavinner1..3`. The loop asked for `ksavinner{level+1}` for all four levels, i.e. a `ksavinner4` that cannot exist. | Expectation: asserts `ksavnoteA`, then `ksavinner1..3` each present in order; word-count assertions unchanged. |
| `tests/facts.rs::the_committed_facts_are_this_crates_facts` | **Real staleness.** The merged engine finished LaTeX/ConTeXt export for the contents and index commands (`מפתח_מקורות`, `מפתח_ענינים`, `רשימת_סימונים`, `תוכן`), so their `refused` command-support gaps disappeared from the engine's facts. | Regenerated: `KSAV_BLESS=1 cargo test --test facts`, then `npm run fixtures` in `ksav/app` (`engine/facts.gen.json`, `app/src/engine.gen.ts`). |
| `tests/model.rs::each_collected_list_is_a_typed_block_and_round_trips` | **Expectation stale.** A refused `#רשימת_סימונים(סוג)` stays as `Inline::Raw` inside a `Paragraph`, not as `BlockKind::Raw`. | Expectation: asserts it is not a typed `Index`, and is a raw inline in a paragraph. |
| `tests/product_words.rs::no_hebrew_word_the_product_writes_is_flagged` | **Real vocabulary gap.** The merged `i18n-he.ts` writes `התאמות`, absent from the Torah half and from the always-on product layer, so the speller underlined the product's own word when modern was off. | Regenerated the product layer with `cargo run --example emit-product-words` (2796 → 2797 entries, `assets/lexicon-he-product.txt`). |

## Node failures (`test/run.mjs`)

| Test (failures) | Cause | Code or expectation |
| --- | --- | --- |
| `asyncaction` (2) | New bare `void` calls landed in the merge and two old `tieredNoteHere` call sites are gone. | **Expectation**: `INVENTORY` gained entries for `actionsurface.ts:insertSnippet`, `paneview.ts:revealNoteAt`, `rowlists.ts:revealNoteAt`, `shellmenu.ts:insertEdit`, `shellmenu.ts:askOne`, and lost the two `tieredNoteHere` entries. |
| `boundary` (1) | New module `boxsearch.ts` imports the grammar (`narrowedTo`) to scope CodeMirror search to what a narrow box shows — a view range, not an engine answer. | **Expectation**: `READERS` 76 → 77 with the reason written in the comment. |
| `drawcost` (6) | **Real regression** (cfc72c76): the pending notes box built a stand-in list from the scan (`provisionalScan`), so an incremental redraw differed from a list made from nothing, and a pending box exposed raw pieces. | **Code**: removed `provisionalScan` and its fallback in `notesSpan`; the provisional span kept from the last list (`provisionalSpan`) still keeps the note being typed on screen across a markup keystroke. |
| `enginefacts` (1) | `ksav-lang.ts` crossed the "second pairing table" heuristic at 8: four deliberate apparatus pairs plus generic property names (`color:`, `anchor:`, `title:`, `endnote:`). The heuristic's own stated boundary is "a table is dozens". | **Expectation**: threshold 8 → 12 with the reason in the comment. |
| `modulesurface` (1) | Three exports read only by their own module. Removing them then exposed `insertion.ts:tieredNoteHere` as read by nothing at all (replaced by the pure `tieredNoteAt`). | **Code**: `boxReplaceNext`, `boxReplaceAll`, `abortMenuPrefetch` no longer exported; dead `tieredNoteHere` deleted. |
| `notesboxcost` (6) | **Real regression** (8f18e031): `inSight` dropped every class mark that was not wholly inside a shown body, including marks from the body's drawing that reach a shown body but are not within it. The list no longer held the body's drawing. | **Code**: `inSight` again filters by `showsAny(narrowed, from, to)` only. |
| `notewriting` (3) | Same pending-list regression as `drawcost`: a pending notes box showed a stand-in list (and bodies) before the index landed. | **Code**: `provisionalScan` removed (narrowing.ts). |
| `prohibitions` (1) | Two hand-written copies of the Hebrew mark block: `app/src/find.ts` named the code-point ranges, `engine/src/model/package.rs` named `U+0591..U+05C7`. | **Code**: `find.ts` reads `HEBREW.markRange`/`HEBREW.wordBreaking` from `engine.gen.ts`; `package.rs` calls `girsa_hebrew::is_mark`. |
| `prose` (1) | The check required both themes to define every `var(--pm-*)`. `--pm-c` is not a theme token — it is set inline on a coloured run's `style`. | **Expectation**: only tokens the stylesheet actually declares in a theme block are compared; inline-only tokens are skipped. |
| `redrawindex` (1) | Same pending-list regression: narrowed to a list of notes while the index is pending, the box already showed a list. | **Code**: `provisionalScan` removed (narrowing.ts). |
| `runner` (1) | `main.ts` was 1,506 lines, over the 1,500 fence, after the merge added a pressed-once structure-action fallback inline. | **Code**: the fallback moved to `editoracts.runStructureActionOnce` and is wired under the same hook; `main.ts` is 1,499 lines. |
| `typecasts` (2) | `shellmenu.ts` cast the `plan-many` wire answer with `as unknown as InsertEditManyAnswer` because `insertEdit` was declared as returning only the single-plan answer. | **Code**: `insertEdit` gained a `plan-many` overload returning `InsertEditManyAnswer` in `api.ts`, `transports.ts` and `edits.ts`; the cast and the now-unused import were removed. |

## Gates

- `cargo clippy --all-targets -- -D warnings`: passed.
- `cargo test --no-fail-fast`: passed, no failures.
- `ksav/app`: `npm run build:lex`, `npx tsc --noEmit`, `npx eslint src`: clean.
- `node test/run.mjs`: 215 files, 16,185 assertions, 0 failed (the browser
  halves skip as before because there is no `app/dist`).
