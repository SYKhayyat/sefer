# UI changes waiting for one design pass (owner, 2026-12-22: ask before building any)
- Girsa #21: refresh-library button, progress/failure, "shelf is between two libraries" message.
- Girsa #21: app update from USB (after usb task).
- Girsa #22: dictionary lookup (Aramaic, rashei tevot) from selection; show source/version and the no-file/silent/unread states.
- Girsa #52: biography panel with source and version.
(add from each new report; details in the *-report.md files here)
- Girsa #45: quoted sources drawn as live links; "who quotes this" list.
- Girsa #47: parallels lane / jump to parallel; two-column compare desk.
- Girsa #46: map of commentators (needs real place data first; timeline stays).
- Girsa #21: "Update from a USB stick" button in Settings, folder picker, confirm, result/refusal (usb-report.md).

## #19 search kinds (gsearch-report.md)
- Selector regular / semantic / hybrid, default regular; hybrid shows two separately labelled groups, never merged.
- Semantic unavailable = a refusal with the reason; hybrid fallback notice.
- Decide: link-type filter is ignored by the semantic half (disable or annotate); does page 2 keep the semantic list?
- MCP/CLI `pick` argument not wired yet.

## #50 lanes (glanes-report.md)
- Daf view: variants lane and notes lane toggled separately; show stale/moved/unread states.
- Witness chooser column; translation settings (side by side, add/remove, hide).
- No data yet: witnesses/variants/translations.json have no importer. Old plan suggested dropping #50 (owner decision).

## gfin-report.md
- #47: undo-rejection deleting a drawn link: fixed in engine (93c09fa9, unrun).
- #47: compare-two-columns control on a line.
- #52: biography text with source/version in the people panel.

## #44 shemos (shem-report.md)
- Five rule rows (checkbox + replacement) replacing the "Sacred names" select; "Replace on print" from→to table; reset; he/en labels.
- Defaults the writer chose: Adnus אד׳, Shakai ש׳, Tzevakos צב׳. Unpointed אדני/שדי change when the rule is on; אלהים אחרים changes under Elokim.
- view switch (#442/#444, ds5-view): no visible change. If the in-editor Rust scanner is rejected, outline/marks/word count would need "engine answers late, then repaint" (visible; ask).
- one-window survey: 19 questions in w-window/decisions/one-window-survey.md §5 (ask in the UI pass)

## Girsa parallels (gpar, #47)
- "Found automatically" label on machine-found links in the existing link surfaces (about 1 in 5 sampled findings was noise); reader can fix them.

- #480 notes box: a note inside a note is drawn as plain words inside the outer note, with nothing marking where it starts. Should it show a marker or an indent?

- #67 I1: proof badge on shelf, tab and search rows. A8: status column (waiting for OCR / partial / indexed / corrected). See gtrust-report.md.

- #67 F5: Save results button calls folder_hold once (query as title). F1: group head shows group.count, not the page rows. See gfind-report.md.

## From the Girsa window hunt (pi/ghunt2-report.md, "Found but not fixed")
- Unread-citation sentences are raw English inside a Hebrew toast: need Hebrew + English wording.
- Scope panel and suspects drawer swallow refusals: where should the sentence appear?
- Navbox `choose`/`ask` answers fall through: what surface for a multi-sefer choice?
- (#444) A failed editing ask only logs to the console; wants a status-line sentence (wording).

## Note index now in Rust (knotes)
- Should notes surfaces show a pending state while a document opens? (knwire only redraws when the answer lands, no new visuals.)

## Rust queries (kquery2)
- Narrowed notes box while the engine answer is pending: show "…", keep the faded last list, or show all text? Are edits refused meanwhile?
- Styles panel, ribbon style list, context bar: what to show while style answers are pending (blocks moving styles to Rust).

## From gcheck (Girsa): needs UI

- **Search panel**: a picker for `regular` / `semantic` / `hybrid` and a separate rendering of the `semantic` group (`LaneAnswer`) beside the existing regular hits, with `fell_back` shown when present. The Rust/API/wire already carry the fields.
- **Timeline**: draw `CommentatorRow.biography` and `CommentatorRow.place` (with their source/edition states) — the row now carries them but `timelineview.ts` does not render them yet.
- **Lane panel**: surface `LaneState.enabled`, `available`, `vectors_persisted` and `needs_full_reindex` (the state sentence, persisted vectors and reindex list have no controls/display yet).
- **Gedolah**: the engine now exposes `gedolah::available`, `kept_profiles` and `choose` (and `Profiles::keeps`), but there is no screen to pick classes from the shelf list or to list/forget kept shelf profiles without a sefer open.

## From kcaps (nesting)
- List-depth fold chooser offers only depths 1-3 (actionsurface.ts LIST_DEPTHS, main.ts).
- Export warnings (e.g. deferred note cycle) are not shown anywhere in the app.
- Note tiers 8+ work but have no label or button.

## From kdeeph (heading levels)
- Style dropdown, level buttons, fold-to-level and the styles panel list only levels 1-9.
- Editor colouring groups all levels 3+ together (ksav-lang.ts).

## From gquote / kround / ksafe / kview / kfnwys (added 12-23)
- gquote: refresh panel needs an "accept the regenerated text" button and a hint for `מילים:`.
- kround: Markdown, Org and plain-text exports drop the engine's warnings; show them as Word/ODT/EPUB do.
- ksafe: second-window conflict notice: "reload from storage / keep this copy and replace theirs". More in ksafe-report.md.
- kview: deferred definition whose marker is inside another note shows "?" (numbering decision).
- kfnwys: pending notes box shows the empty-list wording; wants its own "loading" sentence.

## From uatlooks / uatnotes / uatdeep (added 12-23)
- Note inside a note: the inner note's words show open in the outer note's box AND again in its own box, with no marker chip. Should the outer box show only a marker? (looks-shots/nested-notes-no-marker.png)
- Parallel text is drawn inline with side bars, not as two columns. Want real columns in the editor?
- Second-level note series label shows the raw name (הערה_ב).
- A column holding notes boxes now scrolls, each box at least 140px high (already changed on work/uatdeep; confirm).
- Exact font size / chosen font are only approximated in the editor (#גודל_גופן, #גופן_שונה).

## From uatnav (added 12-23)
- Select whole tag / tag body shortcuts (Mod-Shift-] and [) are not listed anywhere and Shift+] may not be typeable as bound.
- Keys drawer shows "Ctrl+B" where the palette shows "Mod-b".

## From uatfind (added 12-24)
- Ctrl+F panel does not ignore niqqud (the find drawer now does). Should Ctrl+F use the drawer, or fold niqqud too?
- Edit > Find follows the search scope, Edit > Replace always opens the source panel. Should Replace follow the scope?
- Styles panel: an inherited heading size looks set, and typing appends to it (1401.2em). Clear on focus, or show as placeholder?

- Footnote typed in the body of an empty document: caret now moves into the new notes box. Keep, or stay in the body?
- Bold/italic around an anchor: should it ever show in that note's own box? (now: no)
- Note added inside a level-3+ notes box: focus stays in that level's box (as fixed now), or move to the next level's box?

## #44 Gedolah chooser (gf-44-report.md)
- New drawer **המפרשים למדף / Mefarshim for a shelf** (a column on the leading edge, like Named arrangements): a shelf picker, a tick list of the shelf's own commentary classes for the sefer being read, a *Keep the ticked* button, and a list of every shelf that keeps a set with a *Forget* button. Reached from a new *בחר מפרשים מתוך רשימת המדף* button on the mefarshim strip, or by a new `Ctrl+Shift+P` shortcut (works with no sefer open, where it shows the kept shelves and the "no sefer is open" sentence).
- The strip's tools row gains the new button between the shelf box and *Keep for the shelf*.
- New CSS classes under `.gedolahview*` in `styles.css`; no new colours or fonts.
