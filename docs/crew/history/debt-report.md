## #316 PARTIAL
commit: 511a112f  test: documentation.test.mjs  left: AI_ISSUE_ROUTING.md deleted and junk/moved.mjs already gone; still open: packaging/ is the documented local Docker Linux installer path beside release.yml (not dead; removal needs owner), app/tools/imports.mjs is the gate's cycle fence (replacing with madge/dpdm needs a new dependency decision), gate.test.mjs is a live guard that needs a split/trim decision, and wasmbuild.mjs is stale in the issue (CI, deploy, wasm-smoke and README all call it, not only a lint rule).
## #323 PARTIAL
commit: 420a0f62  test: texinstall::the_installer_downloads_only_over_https  left: the curl argv now has one builder tested for --proto and --proto-redir on both downloads; pinning the TeX Live release and the installer digest still needs the owner to choose which dated/historic TeX Live repository Ksav installs.
## #312 FIXED
commit: e80f3e9e  test: pagesvg::the_engine_emits_flat_glyphs_not_a_symbol_table, girsaabsence.test.mjs, deep_link  left: nothing
## #313 FIXED
commit: 7a71c231  test: docfile::service_tests, emacs.test.mjs, ksav-tests.el offline  left: nothing
## #314 FIXED
commit: 213c5940  test: documentation.test.mjs  left: nothing (the main.ts wiring-hub note carried no verdict in the issue)
## #310 FIXED
commit: a0a5d89e  test: services.test.mjs, server::the_desktop_leaves_the_deadline_to_the_engine_dispatch, dispatch::tests  left: nothing
## #318 NEEDS-OWNER
commit: none  test: none  left: item 1's claim is stale (model/ is called by main.rs, build.rs, tex.rs, config.rs, wire.rs and five integration tests, not only tests/model.rs; hiding it needs an API-boundary decision), item 2 explicitly asks the owner about serve's static UI, item 3 conflicts with decisions/2026-10-13-i18n-data-lives-apart.md and needs owner approval for a single-source i18n rewrite, and item 4 is an opt-out policy choice.

## #313 regressions FIXED
commit: af353ea0  test: docfile::service_tests::writing_a_body_keeps_the_files_key_order (cargo --lib, target-ds), ksav-mode-asks-the-engine-only-for-text-that-opens-with-a-brace (emacs -Q --batch)  left: nothing (ksav--unwrap asks the engine only when the trimmed text starts with "{", the engine still decides by the magic; write_back keeps the file key order at every depth via a local ordered value because serde_json preserve_order is workspace-wide and would change every reply)
