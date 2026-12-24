## #126 ALREADY-FIXED
commit: a5538976 (with 63155dfd, c694dbd7)  test: writer.test.mjs  left: nothing — superseded by the FRONTENDS decision record: writer mode makes scaffolding atomic and source mode is raw by definition; the semantic sourceMotions setting was deleted in step 9a.
## #118 ALREADY-FIXED
commit: e17fe4e2..a02d53ad  test: views.test.mjs, boxlayers.test.mjs (notesbox-writer.test.mjs needs dist/browser)  left: nothing — implemented as writer mode, derived body+notes boxes, marker click follows the note (a02d53ad).
## #253 FIXED
commit: c6ca21ae  test: writer.test.mjs, prose.test.mjs, drawcost.test.mjs, notesboxcost.test.mjs, compartments.test.mjs  left: nothing
## #251 FIXED
commit: d1254585  test: boxlayers.test.mjs, views.test.mjs, keyhint.test.mjs, help.test.mjs, placement.test.mjs (card output unchanged)  left: nothing
## #164 FIXED
commit: dde50d4e  test: keylayout.test.mjs  left: nothing — the pay condition is not met (no binding needs a character key outside the editor); the remaining by-record split (bare or Shift-only character keys) is now fenced in keylayout.test.mjs and recorded in the ledger.
