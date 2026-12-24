# texesc report — issue #329, one escaped writer for both TeX backends

Worktree: `~/.cache/ksav-crew/w-texesc` (branch `work/ds9-texesc`, base `b3228974`)

## Verdict

The conversion the task asks for was **already in this branch's base**: commit
`13e51f1a` `fix(tex): the writers' output takes only escaped TeX (#329)` (the
merged twin of `7719962e` from `work/ds3-writers`; `pi/writers-report.md`
records it as FIXED). Both TeX writers and their three helper modules already
build their output through `model/tex.rs`'s `Tex`/`Out`/`tex!`, so `write!(out,
…)` and interpolating a document `&str` no longer compile.

So this session did not redo the 54 conversions. It:

1. audited the writers against the current tree and found **one site the
   conversion left with the wrong engine's escaper** — `context.rs::paper`
   handed an unknown paper name to `Tex::latex` (LaTeX's `\}` in a ConTeXt
   document) — and fixed it with a test;
2. added the **fence** the task asks for, as a repo-wide prohibition rule in
   `ksav/app/test/prohibitions.test.mjs`.

No UI changes; the UI needs nothing from this task.

## Site inventory (current tree, file:line)

`Out` has no `fmt::Write` and takes only `Tex` or a `'static` string, so every
`lit` below is a literal the writer owns. The families, by writer:

### LaTeX writer — `ksav/engine/src/model/latex.rs`

| family | lines | goes through |
|---|---|---|
| document skeleton (`\documentclass`, `\begin{document}` … `\end{document}`, line map) | 89–112, 185 | `Out::lit` / `append` / `into_string` |
| geometry options, `\usepackage[series=…]{ksav}` | 187–234 | `tex!` with numbers and `Tex::latex` for a paper name (192) |
| document's own `#לטך` bodies | 235 (`own_tex`) | `Out::own_tex`, the named door |
| `\ksavsetup` (lang, font, sizes, flags) + line numbering | 238–274 | `tex!` with `text` (LaTeX escaper) on lang/font |
| `\ksavheading{level}{keys}` | 275–277, 488 | `tex!` with `heading::keys` (a `Tex`) |
| `\ksavlook` lines | 278, 1440 | `paint::looks(&FORMS)` returning `Tex` |
| `\hypersetup` title/author | 279–288 | `tex!` with `text` |
| `\ksavchannel{letter}{name}{placement}{arrangement}{kind}` | 290–305 | `tex!`; name through `text`, placement/kind `'static` keys |
| kept regions: `\ksavsheet`, `\ksavregiontitle{…}` | 440–457 | `lit` + flow + `\ksavendnotes{bin}` (`Tex` bin from `channels::bin`) |
| `\ksavrefused{what}{why}` | 460–469, 480 | `tex!` with `text` |
| `\ksavcall{name}[named]{positional}` | 476–608 | `tex!`; command name via `Tex::key(name, text)`, setting names via `Tex::key` (551–566), values via `argument` (569–608: numbers as pieces, strings/colours/aligns through `text`, list/map structure static) |
| block dispatch, channel `% ערוץ` comment, `\ksavanchor` | 619–681 (comment 654–661, anchor 674) | `tex!` with `Tex::comment`, `Tex::label` |
| parallel pages/pairs (`\begin{pages}` / `\pstart` / `\ksavanchor`) | 683–712 | `tex!` + `Tex::label` |
| heading heads, `\ksavheadingwith`, `\ksavheadline`, `\ksavheadnumber` | 715–742 | `tex!`; head names `'static`, number text via `text`/`heading::small_caps` |
| `longtable` table, `\multicolumn`, `\textbf` | 756–793 | `tex!` with numbers and cell flows |
| `\edtext{}{\lemma{…}\Xfootnote[opts]{…}}` | 816–854 | `tex!` with `Tex` parts |
| inline text, quote marks, comments, marks, anchors, refs, images | 856–947 (comment 877–882, labels 917/920, image file 932, foreign `own_tex` 939) | `tex!`; `Tex::comment`, `Tex::label`, `Tex::file`, `own_tex` |
| notes: `\footnoteX…`, `\ksavendnote`, `\ksavside` | 949–1050 | `tex!` with `Tex` parts |
| font map `\ksavfontfile{family}{file}{opts}` | 1123–1207 | `Tex` + `tex!`; family through `text`, files through `Tex::file` |
| image file name | 1275–1312, 1306 | plain/hashed name for `Tex::file` (one raw `format!`) |
| looks/colour forms given to `paint` | 1434–1449 | `Tex::length`, `Tex::latex`, `tex!` |

### ConTeXt writer — `ksav/engine/src/model/context.rs`

| family | lines | goes through |
|---|---|---|
| document skeleton (`\starttext` … `\stoptext`, columns, line map) | 79–111 | `Out::lit` / `put` / `append` |
| setup: environment, `\input ksav-fonts.tex`, own `#קונטקסט` bodies | 159–171 (own_tex 170) | `lit`, `tex!`, `Out::own_tex` |
| papersize; `paper()` | 172–190, 334–341 | `tex!` with `text` (ConTeXt escaper) — fixed this session, was `Tex::latex` |
| layout, margins, page numbering | 191–236 | `tex!` with numbers and `Tex::fixed` |
| language, direction, alignment | 238–250 | `lit` / `tex!` with `'static` keywords |
| `\ksavfont{font}{size}`, `\ksavmeasure` | 255–263 | `tex!` with `text(&setup.font)` |
| `\ksavheading`, `\ksavlook`, Hebrew numbering | 264–271 | `tex!` + `paint::looks` |
| `\setupinteraction` title/author | 272–279 | `tex!` with `text` |
| note series: `\definenote`, `\setupnote`, `\setupnotation` | 284–323 | `tex!`; numbers/letters or `series_settings` (`Tex`) |
| `% ערוץ` comment in setup and body | 309, 671 | `tex!` with `Tex::comment` |
| kept regions: `\ksavsheet`, `\ksavregiontitle`, `\ksavendnotes` | 428–445 | `lit`/`tex!` + `Tex` bin |
| `\ksavrefused{what}{why}` | 448–459, 468 | `tex!` with `text` |
| `\ksavcall{name}[named]{positional}` | 464–592 | `tex!`; `Tex::key` for command/setting names, values via `argument` (555–592) |
| heading heads, `\ksavheadingwith`, `\ksavheadline`, `\ksavheadnumber` | 606–637 | `tex!` |
| block dispatch, anchors, list, parallel pair, tabulate | 639–733 | `tex!` with `Tex::label`, `'static` keywords |
| `\ksavlemma` | 746–757 | `tex!` with `text` |
| notes: `\ksavendnote`, `\ksavnote`, `\note[ref]`, `\setnotetext` | 760–812 | `tex!` |
| inline text, quotes, comments, marks, anchors, refs, images, foreign | 814–883 (comments 830–835, labels 865/868, image 871, foreign own_tex 878) | `tex!` with `Tex::comment`/`label`/`file`/`own_tex` |
| font map: typescript, synonyms, typeface, `ksavfamily:` | 968–1063 | `Tex` + `tex!`; family through `text`, files through `Tex::file` |
| font fallbacks (`\definefontfallback … target=0x…`) | 1067–1112 | `tex!` with `Tex::file`, `Tex::hex` |

### Helpers shared by both writers

| module | lines | what it returns |
|---|---|---|
| `model/heading.rs` | `keys` 241–278, `small_caps` 437–453 | `Tex` through `tex!`, values escaped with the caller's `text` |
| `model/paint.rs` | `setting` 192–227, `looks` 230–245, `hex` 101–108 | `Tex`; setting/class keys via `Tex::key`; `hex` is the one raw `format!` (a colour value, not TeX) |
| `model/channels.rs` | `bin` 143–146, `bins_of` 149–155 | `Tex` from a series letter and an index |
| `model/tex.rs` | whole file | `Tex` constructors, `Out`, `Piece`, `tex!` (the escaped writer itself) |

`model/tex.rs` is the one module that legitimately uses `format!`/`write!`/
`push_str`: that is where `Tex::length`, `Tex::fixed`, `Tex::hex`, the label
builder and the two escapers live.

## Commits this session

- `4524954a` `fix(tex): a paper name is escaped with its own engine's escaper (#329)`
  - `ksav/engine/src/model/context.rs:334` `paper()`: `tex![Tex::latex(&lower.to_ascii_uppercase())]`
    → `text(&lower.to_ascii_uppercase())` (the ConTeXt escaper). `Tex::latex`
    emits `\}` and `\textbackslash{…}`, which are LaTeX's, not ConTeXt's; the
    pre-#329 code emitted the name raw, so a brace in a paper name closed the
    `\setuppapersize` group.
  - `ksav/engine/tests/tex_escaping.rs` new test
    `a_paper_name_is_escaped_for_the_engine_it_is_written_for`: a document with
    `paper: "a4}b"`; LaTeX must write `a4\}bpaper`, ConTeXt must write
    `A4\letterrightbrace{}B` and must not carry `A4\}B`.

- `0e0b9560` `fix(ci): a raw string builder in the TeX writers has to be named (#329)`
  - one rule in `ksav/app/test/prohibitions.test.mjs` (runs under
    `node test/run.mjs`, the `editor-suite` gate). It sweeps the five writer
    modules (`model/latex.rs`, `context.rs`, `heading.rs`, `paint.rs`,
    `channels.rs`) for `format!`, `write!`, `writeln!`, `.push_str(` and
    `.own_tex(`, and passes only the exact lines that are left:
      - `format!("font-{hash:016x}.{ext}")` — a font file name,
      - `format!("img-{hash:016x}.{ext}")` — an image file name,
      - `format!("#{r:02x}{g:02x}{b:02x}")` — a colour hex value,
      - `p.own_tex(source.trim_matches('\n'));` — the preamble loop over the
        document's own escape blocks,
      - `Inline::Foreign(f) if f.engine == Engine::Latex => self.out.own_tex(&f.source),`,
      - `Inline::Foreign(f) if f.engine == Engine::Context => self.out.own_tex(&f.source),`.
    The test module is cut at `mod tests {` (it holds one `format!` in a test
    assertion, not output). A new raw builder in any of the five modules fails
    the rule until it is named in that list. `model/tex.rs` is deliberately not
    in the sweep.

## Byte-identical output, and the named exceptions

Everything in the conversion (`13e51f1a`) is byte-identical for ordinary
documents — its own report records the LaTeX/Context golden tests unchanged —
except where the old code failed to escape or normalized a control character:

1. **Paper name, both writers** — old code wrote `setup.paper` raw after
   lower/uppercasing (`latex.rs` `geometry.push(format!("{}paper", …))`,
   `context.rs` `\setuppapersize[…]`). Now escaped with each engine's escaper.
   Test: this session's `a_paper_name_is_escaped_for_the_engine_it_is_written_for`.
   Note the reachable surface: settings JSON runs `sanitize_paper` first
   (`config.rs:677`), so the hostile case is reachable only through a directly
   built `DocConfig` (engine API/CLI/tests), which is what the test uses.
2. **A comment's control characters** (`Inline::Comment`) — old code pushed
   each comment line raw; `Tex::comment` maps every control character
   (including a tab) to a space. Line breaks were already split by `.lines()`,
   so this only changes the byte for another control character inside a
   comment. Covered by `model::tex`'s unit test `a_comment_is_one_line`.
3. **Setting names, command names, look classes with TeX specials** — old code
   wrote `opt.name`, the prelude's look class and the setting key by hand;
   `Tex::key` now escapes a name that is not a plain key (`key_ok`). All keys
   in `ksav.sty`/`ksav-env.tex` and the prelude pass `key_ok`, so real output
   is unchanged; a document-invented name carrying `,`, `:`, `|`, `#`, etc. is
   escaped now instead of injected.
4. **Look values** — old `paint::looks` wrote the look class and setting values
   raw; now `text`/`Tex::key` escaped. Same-for-same on the prelude's values.
5. **Font family names in the font map** — old code wrote `family` raw but
   only after `family_name_ok` (which forbids TeX specials); now `text(family)`
   also escapes ligature characters LaTeX would otherwise turn (`'`, `"`,
   `--`, `∞`, bidi controls), so such a family name is escaped instead of
   misprinted. No bundled family has one; no test pins the difference.
6. **Image and font file names** — old code wrote them raw; `Tex::file` names
   the door (a `debug_assert` that the name is plain). `image_file`/
   `font_files` produce only plain or hashed names, so bytes are identical.

## The fence (what it does and does not claim)

`prohibitions.test.mjs` gains one rule: *"the TeX writers build output only
through the escaped Tex writer (issue 329)"*, `where` = the five writer modules,
`probe` = line scan after comment stripping (the harness's `strip`) and test
module cut. It is the source-text half; the type half is `Out`/`Tex` in
`model/tex.rs`.

Honest limits, also written in the rule's comment: the probe bans
`format!`/`write!`/`writeln!`/`.push_str(` and pins every `.own_tex(` call,
but it does not see a `String` built with `.push(char)`/`+` (the `own_tex`
argument lines are pinned verbatim, so changing one is caught), and it does not
police *which* escaper a `Tex::…` constructor call uses — that is the paper
bug, which the new behaviour test covers. That is why I added the explicit
`context.rs` behaviour test rather than trying to encode escaper choice in the
probe.

## What is unbuilt / unrun / unsure

- **Unrun, as the task requires**: no `cargo build`, `cargo check`, `cargo
  test`, `cargo clippy`, `npm test` or `tsc` was run.
  - `cargo fmt --check` was run on `ksav/engine` and passes (it reformatted
    one line of my test, which is included in `4524954a`).
  - `node --check ksav/app/test/prohibitions.test.mjs` passes (syntax only).
  - The probe logic was exercised offline with a throwaway Node script against
    the five real writer files (all clean: only the three allowed `format!`
    lines and the four `own_tex` lines match) and against a synthetic body with
    a new `format!`/`push_str`/`own_tex`/`writeln!` (all reported).
- **Unbuilt**: the new Rust test and the new prohibition rule.
- **Unsure**:
  - `context.rs` `paper()` previously used `Tex::latex` in the base conversion;
    changing it to `text` (`Tex::context`) is right for ordinary names (all
    known names return static `letter`/`legal` or the uppercased name, which
    has no specials) and fixes the escaping for unknown names. I could not
    compile to confirm the exact byte sequence of the hostile-paper test; it
    follows directly from `latex_escape`/`context_escape` in `model/tex.rs`
    and the two `paper` functions.
  - The fence reads source text and is only as good as its `strip` step; if a
    future writer adds a `format!` inside a line that the harness's `strip`
    removes as a comment (e.g. after a `#` followed by space), the probe would
    not see it. No such line exists today.
  - The base conversion's full site-by-site byte-equivalence was not re-proved
    here (its report says the golden tests passed); this session verified by
    reading the old (`13e51f1a~1`) and new code for the families above and by
    the audit listing.

## UI needed

None. This is writer-only; no frontend or wire shape changed.
