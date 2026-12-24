Issues for this session, in order: 329 277. Full text of each:

# #329 both TeX writers build output by hand in 54 places, so escaping is a convention a new field forgets — not a property
The backends stack adds two TeX writers — `model/latex.rs` (1,085 lines) and `model/context.rs` (766) — and both build their output with `write!`/`format!` by hand: **54 emission sites in `latex.rs` alone**. Escaping is a *convention* at each site, not a property of the type being written. `text()` (`latex.rs:645`) is correct and is used at most of them; nothing makes the next one use it.

## What that already costs

| site | document field | reaches TeX as |
|---|---|---|
| `latex.rs:148-152` | `font`, `lang` | raw — #322 |
| `context.rs:152` | `font` | raw — #322 |
| `latex.rs:446` | a channel's name | `% ערוץ {name} = series {letter}` — a comment, so safe *until the name holds a line break* |
| `latex.rs:779`, `context.rs:623` | a font file's family name | guarded against `\ { } % #` (latex) and `\ { } % # [ ]` (context), neither against a newline |

The channel one is the clearest: the name is printed inside a `%` comment, which is the one place a writer would reasonably think escaping is unnecessary — and it is unnecessary for every character except the one that ends the comment. Whether Typst's lexer admits a raw line break inside a string literal is the one link I did not verify; either way the code is a `\n` away from emitting live TeX, and only a `\n` away because `in_a_string` (`escape.rs:96`) escapes backslashes and quotes but not newlines.

Three guards exist for this class and none of them is a rule: `sanitize_paper` (`config.rs:578`, whose own comment calls it "the injection guard"), the brace list in `latex.rs:779`, a *different* brace list in `context.rs:623`, and `text()` everywhere else. That is four hand-written answers to "is this string safe to interpolate", in one stack.

## Why it exists

A document is a Typst syntax tree, and rendering it as TeX means turning a typed model into a text format with its own escaping rules — so each emission site is a place where "this value is a String from the document" has to be *remembered*. Remembering is what fails: `font` and `lang` were added to `\ksavsetup` after the escaping convention was established, and neither the compiler nor any test asked the question. The Typst path never has this problem because `typst_str` (`lower.rs`) escapes at the point a value becomes a literal, and `unit_tests.rs:1105` feeds it hostile strings.

## Fix

Make the answer a type rather than a habit:

1. A `Tex(String)` newtype, constructible only by `text()`, `label()`, `length()`, `image_file()` and the numeric formatters; a site that wants to interpolate a document `&str` has to name the escaping it chose. `write!` then cannot be handed a raw field by accident.
2. Or, one step less invasive: `Writer::comment(&str)`, `Writer::arg(&str)`, `Writer::verbatim(&str)` as the only ways into `self.out`, with the last one requiring a reason.
3. **A hostile-document test**: build a document whose every string field — title, author, font, lang, channel names, region names, anchor names, image names, own-command argument values — carries `}\input{/etc/passwd}\ksavsetup{font={` and assert the emitted TeX has balanced braces and no `\input` from a field. The corpus already has a hostile-input harness (#205, #214) for the Typst path; this is the same test one engine over.

#322 is the concrete instance; this is the reason there will be more of them.


--- comment:
Partly done on main (96469a1f): the control-character holes are closed. Left: the title's claim, that escaping is a convention rather than a property of the writers.

# #277 Parallel texts in sync (reledpar) need chunk anchors between two documents
BACKENDS.md step 6c (parallel texts in sync) is blocked on a model question. This issue records it and proposes an answer.

## The question

FRONTENDS.md Q11 makes texts that share a page without markers (#43: top and bottom halves, text and translation) **separate documents**. reledpar needs more than that: it pairs the two texts **chunk by chunk** (`\pstart…\pend` on the left matched with the n-th one on the right) and keeps each pair on the same spread or column pair.

So the model needs to say which chunk of document A goes with which chunk of document B.

## Proposal

- **A chunk is a block, and it can be named.** A sync anchor is a block-level `#עוגן("id")`, or the n-th top-level block when there are no anchors. This is the same identity question as a pinned note (FRONTENDS.md Q3, a hidden `מזהה:`), so it can reuse that mechanism.
- **The pairing lives in the leading document:** `#מקביל("translation.ksav", פריסה: "עמודים" | "טורים", עיגון: "עוגנים" | "בלוקים")`.
  - `פריסה` is the layout: "עמודים" is facing pages (`\Pages`) and "טורים" is facing columns (`\Columns`).
  - `עיגון` is the anchoring: "עוגנים" pairs by named anchors and "בלוקים" pairs by block order.
- **Engines.**
  - LaTeX: reledpar, with `\beginnumbering…\endnumbering` in `\begin{pages}`/`\begin{pairs}`, and one `\pstart` per chunk on each side (6b already writes the body as `\pstart` chunks).
  - Typst: side-by-side flows with no sync (an approximation, stated in the report) until #43's page compositor can align chunks.
- **Capability:** `Feature::Parallel { layout, anchoring }`. On LaTeX it is native, and on Typst it is approximate.

## Open points

- Whether anchors survive edits made outside Ksav. Named anchors do; block order does not, and that is the reason to prefer anchors.
- Whether notes on the right-hand text share the left text's series, or keep their own (reledpar supports both).

Related: #184, #43, #80.


