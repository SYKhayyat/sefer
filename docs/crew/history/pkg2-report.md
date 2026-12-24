FIXED

Commits (branch work/ds3-pkg):
- 8af0fc66 fix(engine): paths typed in a prelude command resolve against the writer's document (#306)
- ccae5a41 fix(engine): an explicit deref clippy rejects in the prelude-span match
  (merge of origin/work/overnight resolved in 629c6bc5, keeping both decision rows)

What was wrong
Typst resolves a relative path against the file the call is written in. Since
the prelude became @ksav/he, the call `image(נתיב)` inside #תמונה is written in
the package's ksav.typ, so "logo.png" resolved under packages/ksav/he/1.0.0/
instead of the writer's document.

Fix
- `DocumentFiles` (engine/src/assets.rs) serves the document's files at both the
  project root (as before) and the @ksav/he package root, for binaries (image,
  read, json, csv, toml, yaml, xml, bibliography) and sources (include, import).
  Only @ksav/he is mapped; bundled @preview packages keep their own root. Bytes
  reuse the request's Arc (no extra copy).
- engine_for (layout.rs) uses DocumentFiles in place of the old static file
  resolver, after PreludePackage and the sibling prelude source and before the
  package resolvers, so the prelude still cannot be shadowed.
- typst/ksav.typ: #תמונה no longer treats a writer-resolved `path(...)` value as
  a blank/string placeholder; accepted by image() and passed through unchanged.
- Exports already resolve beside the document (self-contained inlines the
  prelude; compact hand-over is sibling ksav.typ beside the .typ); tests now
  cover both export arrangements too.

Tests added in engine/tests/assets.rs (one per command family, plus export):
- a_prelude_image_path_resolves_against_the_writers_document (nested path)
- an_image_given_a_writer_resolved_path_renders (path() value)
- a_read_path_resolves_against_the_writers_document
- a_json_path_resolves_against_the_writers_document
- a_bibliography_path_resolves_against_the_writers_document
- an_include_path_resolves_against_the_writers_document
- an_image_path_resolves_beside_the_exported_typ (self-contained and compact)
Existing failing tests an_image_sent_with_the_request_renders and
an_image_with_a_caption_and_alignment_renders now pass.

Checks run (CARGO_TARGET_DIR=/tmp/claude-1000/s/843171278020/scratchpad/target-ds,
CARGO_BUILD_JOBS=2, nice, PATH=/tmp/texlive-result/bin:$PATH):
- cargo fmt --all
- cargo clippy --all-targets -- -D warnings — clean (fixed one pre-existing
  explicit-auto-deref lint in diagnostics.rs left by #306)
- cargo test --test assets — 31 passed
- cargo test --test facts — 12 passed (facts.gen.json unchanged)
- cargo test --lib — 343 passed

Left / not run
- Full integration suite and app/browser suite not run (per task scope).
- A real installed @ksav/he package outside this engine cannot read project
  files by relative string paths (Typst package sandbox); this fix covers the
  engine-served package and both exported arrangements, and #תמונה now also
  accepts a writer-constructed path("...") value.
