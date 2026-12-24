## #459 FIXED
commit: 3781d7c1  test: windowmenu.test.mjs (9 passed) + previewreload --deep (KSAV_POPULATION=all, 15 docs, 78 passed, 0 retries)  left: a retry did not recur in the deep run, so which race fired is still unobserved; fileMenu now logs #status and data-folded on the first failed press (and counts a retried click once).
## #372 ALREADY-FIXED
commit: 97f253a7  test: generated.mjs (editor-generated, 28 checks; npm run fuzz for 400)  left: nothing
## #371 ALREADY-FIXED
commit: 729bb4b5  test: mutants.mjs (editor-mutants, declared mutants over the gate fences)  left: nothing
## #365 ALREADY-FIXED
commit: d5afbabe  test: corpus.mjs (editor-corpus; 16 rows in engines.mjs, SOURCES.md, 2 MB budget, KSAV_CORPUS_DIR)  left: nothing
## #370 FIXED
commit: 8e5dde35  test: cargo test --test headings both_tex_writers_refuse_an_unknown_heading_knob (1 passed); engines.mjs knob unknown (6 passed), knob lines (5 passed), marker on 3-doc corpus (9 passed) and avodah-zarah (3 passed)  left: nothing; the full 15-document three-engine run is left to CI/nightly (verified the touched rules on the small corpus + avodah-zarah with the built binary)
