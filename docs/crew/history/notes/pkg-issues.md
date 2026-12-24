# #306 lamdan: The prelude should be a Typst package (@ksav/he), not 10.6k lines concatenated in front of every document

From the lamdan design audit of 2026-12-01. **Lens 2 · Verdict: rewrite.**

## Claim
The Hebrew language is a 10.6k-line Typst file, `typst/ksav.typ`, that is **string-concatenated** in front of every document (`include_str!` in `lang/prelude.rs`). It is not a Typst package. So adding one command means touching four places:
- `ksav.typ`;
- `vocab.rs` COMMANDS;
- the sefarim table;
- the diagnostics derivation.

Line and column numbers in a document are offset by the prelude, which every diagnostic then has to undo. #130 (Typst export inlining the entire prelude) was this same design surfacing in a different place.

## Steelman
A concatenated prelude makes every definition global with no `#import` line. That suits a writer who never wants to see boilerplate, and it avoids package resolution in wasm and offline builds.

## Why it loses
Typst's own `@local`/`@preview` packages already give global-ish ergonomics through one implicit `#import "@ksav/he:x.y": *`, which the engine can inject the same way it injects the prelude now. #67 already made package resolution work. With a package, the language would have a version, could be used from plain Typst, and line numbers would stop shifting.

## Change
Serve `ksav.typ` from the engine's virtual file system as package `@ksav/he`, and replace the concatenation with a single injected import line. The first commit serves the package next to the concatenation behind a flag, and runs the corpus through both.

## Cost
Prelude-offset arithmetic in diagnostics and jump/reveal goes away. Export (#130) turns into a one-line import. The work is medium-sized and can be done incrementally behind the flag.




