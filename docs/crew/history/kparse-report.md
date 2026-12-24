# kparse report

Worktree: `~/.cache/ksav-crew/w-kparse`, branch `work/kparse`.

All fixes are in the shared lexer `ksav/lex/src/lib.rs` (the one lexer the engine's `scan` service, the incremental document scan, and `lexwasm` all compile). No UI changes.

## Bugs fixed (one commit each)

1. `438fd58a` — **Nested block comments were not nested.**
   The lexer used `find("*/")`, so Typst's `/* outer /* inner */ still comment */` ended at the inner closer. Everything after it — including brackets the writer commented out — was scanned as live markup. Replaced with a depth-counting scanner (`block_comment_end`) matching Typst's lexer; unterminated nested comments now run to EOF as one unterminated comment.
   Tests: nested comment hides inner brackets; unclosed nested comment reaches the end.

2. `bc1151e7` — **Raw text closing-run rule and the empty two-backtick raw.**
   Typst treats two adjacent backticks as an empty `Raw` (both delimiters, no body). The lexer searched for a later pair and could swallow the rest of the document, including a following `]`. The old `raw_end` also skipped a closing run followed by another backtick and consumed the *end* rather than the *start* of a longer closing run, and compared a whole run at every byte (quadratic in a long backtick run). Rewritten to Typst's rule: `run == 2` is immediate, otherwise the first `run` consecutive backticks close the block; linear scan.
   Tests: `#f[``]` closes its group; inline raw with adjacent backticks; 3-backtick block closed by 4 backticks.

3. `e70d144b` — **A colon before `//` suppressed a real comment.**
   The lexer approximated Typst's `http://` link lexing with “previous byte is not `:`”, so `הערה:// לא [x]` (in markup) and code like `#f(a://b)` did not start a comment, and brackets inside the “comment” became delimiters. Now only a `http:` / `https:` prefix in Content suppresses the comment; code always treats `//` as a comment. `http://example.com` still produces no comment.
   Tests: comment after colon in markup hides `[x]`; comment after colon in code leaves the call unclosed; `http://` link is not a comment.

4. `191a8626` — **`\u{...}` was split into an escape plus a brace group.**
   A content escape skipped only the next scalar (`u`), so `\u{5B}` left `{` and `}` as structural delimiters. Now `\u{hex}` is consumed as one escape token, matching Typst; an unclosed escape does not panic or eat past its hex run.
   Tests: `\u{5B}` adds no braces; unclosed `\u{5B` still closes the following bracket.

5. `bdf56d45` — **A string after `#` in markup was not lexed as code.**
   `#` puts the next token in code in Typst, so `#"a]b"` is a string literal. The lexer only handled `#name`, `#(` and `#{`; it treated `#"a]b"` as prose and the `]` closed the surrounding content block early. Added the `#"'"` branch, using a shared `string_span` helper (also removes the duplicated code string scanner).
   Test: `#f[#"a]b" x]` has one string range and the outer group closes at the final bracket.

6. `8d0ffc69` — **Only LF ended line comments and `#let` lines.**
   Typst's newline set includes `\r`, vertical tab, form feed, NEL, U+2028 and U+2029. On CRLF the comment range wrongly included `\r` and `#let` stayed in code past the `\n` at the wrong UTF-16 position. Added `newline_len` and used it for line comments and keyword frames (line comments now stop before the newline).
   Tests: CRLF comment excludes `\r`; U+2028 ends a comment; `#let` closes at `\r` and the next line is content again.

## Verification

Per the task rules I did **not** run cargo, cargo test, clippy or any build. `rustfmt --edition 2021` was run on the edited file (it parses the Rust, so syntax is sound). The new tests are unrun; the later batch build will compile them. I checked the pinned `scan-oracle.json` corpus for the affected patterns (nested `/*`, `://`, `//` after colon, top-level double-backtick raws, CR/Unicode newlines, `\u{`, `#"`): none of the 4,503 fixture documents contain them, so the parity fixture is not expected to change.

## UI needed

None. These are lexer correctness fixes; no new controls or screens.

## Notes / not done

- Left deliberately: Typst allows many more Unicode identifier characters than the fast ASCII+Hebrew name rule; changing that also touches `app/src/spans.ts` and is not needed for the fixed failures above.
- Math (`$…$`) remains outside the scanner by design (the parse oracle skips it).
- Commit history is one commit per bug; no pushes, no tool files committed.
