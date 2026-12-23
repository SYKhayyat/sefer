# One-window survey — merge step 4

**2026-12-22 · branch `merge-window-survey`, read at `6ae6655a`.**

This is the survey the merge plan asks for at step 4: *one window, pane,
scrolling and keymap layer; a library buffer and a writing buffer side by side*.
It changes no code. It counts what is duplicated, groups the window and scroll
bugs both histories carry by root cause, says which implementation to keep for
each concern, gives a migration in testable steps, and lists the UI questions
that only the owner can answer.

**What was read.** Source of both frontends and both app crates with `wc -l`
line counts; the merge plan at `/home/shaul/ksav/decisions/2026-12-22-merge-plan.md`;
the decision records and plans named in §6; and `git log` / `git show` over both
histories (Girsa's via the second parent of the import commit `1468d4b3`).
No build, test, browser, or command was run. Sizes are line counts at this
checkout. Where a guess is made it says **(guess)**.

**Names used here.** *Ksav* is the root tree (`ksav/app/src`, 79,489 lines of
TS/CSS). *Girsa* is `girsa/app/src` (33,367 lines of TS/CSS) plus its app crate
`girsa/crates/girsa-app/src` (30,864 lines of Rust). A **library buffer** is a
sefer being read; a **writing buffer** is a Ksav document being written. That
reading of the owner's phrase is confirmed by Q1 in §5, not assumed silently.

---

## 1 · Every duplicated concern

The two windows solve the same nine concerns twice, in different languages and
with different storage. Each entry gives the files and lines on both sides and
rough size.

### 1.1 Panes, windows, tabs, layouts, docks

| | Ksav | Girsa |
| --- | --- | --- |
| Model | `ksav/app/src/views.ts:1-425` (view = scope × mode, link, layers); `panes.ts:132` `Leaf` (view, link, scrollTop, zoom), `:159` `Split`, `:169` `PaneNode`, `:316` `split`, `:367` `closePane`, `:680` `partners` (788 lines) | `girsa/crates/girsa-app/src/workspace.rs:68` `Layout`, `:265` `Pane`, `:356` `Tab`, `:438` `Workspace`, `:613` `split`, `:762` `move_pane`, `:824` `close`, `:878` `close_tab`, `:941` `set_follows` (1,853 lines) |
| State | `panestate.ts:121-165` tree, focus, zoom, active; `:198` live `EditorView` map (556 lines). Persisted in localStorage through `settings.ts:68,80,87` | Session file through `session.rs:33` `Session` (1,178 lines) |
| Render / drag | `panehost.ts:83` `renderPanes`, `:194` `renderNode`, `:205` `renderLeaf`, `:516` `applyPaneZoom` (734); `paneview.ts:85` `makePaneView` (280); `panedrag.ts:85` `wirePaneDrag`, `:238` `splitterFor` (327); `panemenu.ts:52` (220) | `girsa/app/src/layout.ts:50` `build`, `:66` `walk`, `:141` drag with pointer capture and arrow keys (205); the split tree is Rust's and `layout.ts` only draws it |
| Tabs / arrangements | `tabs.ts:44` `Tab`, `:125` `stripVisible`, `:140` `add`, `:256` `moveAcross` (323); `tabstrip.ts:161` `buildTabStrip`, `:384` `selectTab` (475); `layouts.ts:78` `layoutFor`, `:102` `layoutOf`, `:149` named layouts (226); `paneplaces.ts:113` remember/`:128` recall (189); `layoutpicker.ts:104` (228) | Tab strip drawn in `main.ts:1766` `tabBar` (3,733 lines in main.ts); `tabs.ts:6` `TAB_OVERFLOW`, `:25` `closeOthersOrder` (25 lines); named desks `desksview.ts` (242) |
| Docks / side panels | `settings.ts:98` `panelPlacement: "float" \| "pane"`; `panels.ts:68` kinds modal/drawer/strip/popup, `:195` find drawer (1,025); `rowlists.ts:73-90` explains float-or-pane | `dock.ts:50` `wideAs`, `:75` `docked`, `:101` `room`, `:111` `dock`, `:118` `undock` (164); `shelf.ts:150`, `search.ts:147`, `yoursview.ts`, etc. call `dock()` |
| Writing buffer | A source pane in the CodeMirror tree (`panes.ts:132`, `paneview.ts:85`); one document rendered into every source pane by `panestate.ts:261` `showInEveryPane` | `writing.ts:24` `WritingView`, a textarea **drawer along the foot**, explicitly *not a pane* (`writing.ts:1-7`); 301 lines |
| Library browser | Not a pane; notes/girsa integration calls the sibling service (`girsa.ts`) | `shelf.ts:150` `ShelfView`, 824 lines, docks as a column (`dock()`) |

**Duplication.** Both hold a split tree, tabs, per-pane follow links, named
arrangements and saved places; Ksav in TypeScript/localStorage, Girsa in
Rust/session.json. Neither can stand as-is for the merged window: Ksav renders
**one document at a time** and refuses a move that would mix two
(`tabs.ts:230-268`, `tabstrip.ts:83-92`), while Girsa has no writing pane at all
and its writing buffer is a drawer. This is the structural fact behind the
owner's request for a library buffer and a writing buffer side by side.

### 1.2 Scrolling and linked follow

| | Ksav | Girsa |
| --- | --- | --- |
| Cross-pane driver | `panescroll.ts:133` `wirePaneScroll` (scroll floor, echo ledger, dead zone), `:205` `bookLinkedScroll` (one rAF booking, chains), `:266` `settleExactly`, `:393` `glideTo`, `:432` `syncLinkedScroll`, `:779` `followedPreviews`, `:826` `followCaretInPreview` (949 lines) | `main.ts:1561` `whenMoved` (per-leader `Latest`; asks `api.moved`); `main.ts:1390` `scrollLink`; `follow.ts:1-40`; Rust placement `workspace.rs:900` `moved`, `beside.rs` (924 lines, exact Ref→segment placement with `Place::At/NoPlace/Unrelated`) |
| Line-buffer window | None (Ksav's preview is SVG pages windowed by an IntersectionObserver in `preview.ts`; source is CodeMirror's own viewport) | `pane.ts:15-32` `WINDOW=400`, `STEP=300`, `KEEP`; `:48` `Navigation` ticket; `:89` `grown`; `:116` `added`; `:520` `PaneView`; `:1030` `measure`; `:1080` `paint`; `:1243` `extend`; `:1311` `holdingPlace`; `:1392` `scrolled`; `:1478` `fraction`; `:1492` `goToFraction` (2,242 lines) |
| Coordinate map | `scrollmap.ts:95` `printedPrefix` (printing characters, comments weigh 0), `:197` `fractionAtLine`, `:291` `spotOfLine`, `:338` `endOfScroller`, `:357` `glideEase`, `:456` `interpolateAcrossLine` (460 lines) | `pane.ts:1478` `fraction` is line index / total lines; `goToFraction` is the explicit "roughly" fallback; exact following is Rust's `beside::moved` |
| Floating surfaces | `scrollpolicy.ts:85` `installScrollPolicy` — one wheel conversion + speed, `overscroll-behavior: contain` (105 lines) | No equivalent found; native webview scroll on panels |
| Remembered places | `paneplaces.ts:67` load, `:101` save, `:113` remember, `:128` recall, `:141` clamp (189 lines); tested in `paneplaces.test.mjs` | Position kept per sefer in `Session`; `pane.ts:1517` `goTo`, `:1566` `goToId`; ticket in `:48` `Navigation` |

**Duplication.** Both implement linked scrolling, per-pane remembered place,
and a scrollable large document. Ksav's policy is local (printed-character map,
echo ledger, eased settle, end clamp); Girsa's is server-answered
(corpus-declared relation → exact segment; unrelated → labelled proportional
fallback). Both have separately paid for echo loops, stale answers, unbounded
DOM and forced layout (§2).

### 1.3 Keymap

| | Ksav | Girsa |
| --- | --- | --- |
| Table | `bindings.ts:28` `DEFAULT_KEYS` (~90 action entries), `:431` `KEY_ALIASES`, `:445` `RENAMED_ACTIONS`, `:454` `keybindingsFrom`, `:489` `whoHolds`, `:558` `eventToKey`, `:606` `actionOnChord`, `:675` `keyHint` (679 lines) | `girsa/crates/girsa-app/src/keys.rs:53` `ACTIONS`, `:141` `Press::said`, `:202` `Bound`, `:216` `Bound::of` (a reader's binding displaces the default), `:239` `what`, `:249` `table` (414 lines) |
| Window side | `compartments.ts:178` `buildShortcutKeymap`; `main.ts:881` keydown resolver; `keyhint.ts:30` `keybindings`; `settingsdrawer.ts:1015` `captureShortcut` | `keys.ts:37` `said` (4 lines, same spelling as Rust), `:54` `whatKey`; `main.ts:3106` `shortcut`; `settingsview.ts:636` `shortcutRow`, `:683` `bind` (listens for a real press) |
| Editor modes | `keymodes.ts` 496 lines: real Vim/Emacs packages; while a mode is active Ksav installs **no** bindings (`keymodes.ts:28-45`); every action remains reachable as `:cmd` / `M-x` | none |
| Tests | `keylayout.test.mjs` walks keydowns through CodeMirror and the window resolver; `bindings` fence forbids two actions on one chord | `keys.test.mjs` (145 lines) walks every shipped default through both spellers |
| Storage | `settings.keybindings` in localStorage (`settings.ts:594`) | `Session` in Rust; a reader's binding displaces the default |

**Duplication.** Two tables and two *spellings* of a press. Ksav spells it for
CodeMirror's character-first matching, with `fixShiftLetter` and `codeToKey`
(`bindings.ts:545,569`); Girsa spells `event.key` only. The cross-check tests
exist on both sides because the split is real. Ksav's is the one that reaches a
CodeMirror editor and has the layout rules (and the open #164 residue).

### 1.4 Command palette

| | Ksav | Girsa |
| --- | --- | --- |
| Palette | `palette.ts:24` `openPalette`, `:55` `paletteKey`, `:130` `paletteActions`, `:148` `renderPaletteList` (154 lines); `panelrows.ts:611` `paletteActionsAt`, `:638` `paletteList` (686 lines); rows from the action registry (`actionsurface.ts`) and the content registry (`commands.ts`) | **No command palette.** Closest surfaces: `picker.ts:53` `Picker` (sefer chooser, 732 lines) and `navbox.ts:124` `NavBox` (one go-to box, 249 lines). Commands live in the toolbar (`toolbar.ts`, 108 lines), `keys.rs`, and the Tauri command surface |

**Duplication.** Not duplicated: one side has it, the other never built it.
It is listed because merge step 3 creates one command surface and step 4 needs
one doorway for both buffers' commands.

### 1.5 Settings

| | Ksav | Girsa |
| --- | --- | --- |
| Store and clamp | `settings.ts:45` `Settings` (about 70 fields, from page setup to scroll speed to macros), `:670` `DEFAULTS`, `:896` `loadSettings`, `:946` live object, `:999` `saveSettings`, `:1354` `SettingsWiring`, `:1378` `setSetting` (1,427 lines); localStorage key; migration for dead `layout`/`previewSide` at `:917-923`; write-failure banner `:976-1010` | `session.rs:33` `Session`, `:452` `Look` (theme, paper, fonts, leading, measure, ruler, addresses, contrast, still, link counts), `:563` `Look::sane`, `:646` `Session::load` (quarantines an unreadable file at `:676`), `:709` `Session::sane` (clamps on load), `:724` `Session::save` (atomic rename) (1,178 lines) |
| Panel | `settingsdrawer.ts:582` `buildSettingsDrawer` (1,085 lines); `shellsettings.ts` (149) for ribbon | `settingsview.ts:98` `SettingsView`, `:204` `draw`, `:501` number, `:572` choice, `:600` fontRow, `:636` shortcutRow, `:695` `look`, `:725` `applyLook` (753 lines) |

**Duplication.** Two stores, two clamp locations, two panels. Girsa's rule is
one place (`Session::sane`, on load and on write); Ksav's is a browser store
shared with `ksav.library` and `ksav.recovery` under a ~5 MB origin quota
(`settings.ts:957-975` comment). Ksav's panel is larger and richer; Girsa's
delegates every clamp to Rust.

### 1.6 Interface language (i18n)

| | Ksav | Girsa |
| --- | --- | --- |
| Tables | `i18n.ts:24` `DICTS`, `:48` `t`, `:52` `tf`, `:55` `isRtlUi` (57); `i18n-en.ts` 1,930; `i18n-he.ts` 1,990 — 3,977 lines of dictionaries, keys by dotted name | `say.ts:41` one `WORDS` table, each row `[he, en]`; `:2389` `say`, `:2424` `sayIn`, `:2495` `fill`, `:2513` `fillIn` (2,524 lines); `say.test.mjs` (273 lines) fails on a blank column or a bare Hebrew string outside the table |
| Switch | `data-i18n` / `data-i18n-placeholder` attributes plus `rerenderChrome`; `layout.ts:79` `applyUiDir`; tested by `browserlang` | `say.ts:2293` `speakInterface` (flips `is-english-ui`, `lang`, root `dir`), `:2317` `interfaceLanguage`, `:2345` `switchInterfaceTo` (writes the cache, remembers settings, reloads); one function so cache and reload cannot disagree |
| Call sites | ~2,986 `t(` / `tf(` occurrences | ~1,022 `say(` / `fill(` occurrences |

**Duplication.** Same job, two data shapes and two switch mechanisms. Girsa's
single table makes a missing translation a type error and its test reads every
module; Ksav's split dictionaries can fall through to English (`i18n.ts:48-50`)
and its panels carry a second list of translated attributes. Girsa paid for the
cache/reload ordering bug (`919c906d`); Ksav paid for panels built in another
language.

### 1.7 RTL and text direction

| | Ksav | Girsa |
| --- | --- | --- |
| Two answers | `direction.ts:37` `rootDir(rtlUi)` (interface) and `:48` `textDir(configDir)` (document); `layout.ts:79` `applyUiDir` puts the interface's direction on the root; text surfaces take the document's (editor content attr and `preview.ts`) | `say.ts:2313` puts interface language's direction on the root and toggles `is-english-ui`; `styles.css:5634-5661` pins 13 corpus selectors back to `direction: rtl` under an English interface; Rust `session.rs:378` `Language::rtl` |
| Mixed Hebrew/English inside a document | `bidi.ts` 546 lines: `:117` `naturalDirection`, `:154` `resolveLineDirections` (inherit blank lines from opener/previous/document), `:317` `lineDecorations` (`EditorView.perLineTextDirection`), `:387` `isolateDecorations` (Unicode isolates around syntax), `:481` `bidiSupport`; tests in `bidi.test.mjs` | No per-line direction or isolation work in `girsa/app/src`; only `styles.css:6328` `unicode-bidi: plaintext` and comments. `layout.ts:8-14` relies on `direction: rtl` for flex order |
| Pane order | `styles.css:376-379` keeps `main` and split boxes physical LTR so "preview on the right" is the right of the screen; comment at `:370-375,538-545` | `layout.ts:8-14`: with `direction: rtl` the **first child is rightmost**; drag assumes first child on the right (`layout.ts:155-160`) even under `is-english-ui` (`.panes` is pinned RTL) |

**Duplication.** Both separate interface and text direction, differently.
Ksav's model handles an English paragraph inside a Hebrew document and four
UI/document combinations; Girsa's is a root flag plus a maintained selector
list. The pane-order convention also differs (physical LTR vs reading-order
RTL), which is an owner question (§5 Q5).

### 1.8 Search boxes

| | Ksav | Girsa |
| --- | --- | --- |
| Model | `find.ts:40` `SearchScope = "source" \| "preview" \| "both"`, `:42` `FindOptions`, `:113` `findIn` — literal substring matching, source lines and printed page lines; 220 lines. No modes, facets or semantic lane | `search.ts:147` `SearchView`, `:325` `askAgain`, `:532` `run` (through `Latest`), `:586` chips, `:604` `drawHead`, `:992` `drawHits`, `:1129` `drawRail`, facets (1,274); `findhere.ts:69` `countSaid`, `:111` `scopePanels` (pane or tab), `:127` `FindHere`, `:342` `look` (469); `chips.ts:88` `chipRow` (384); `navbox.ts:124` `NavBox` (249); Rust crate `girsa/crates/girsa-search` totals 14,567 lines |
| UI | Built in `layout.ts:180-226` (`#find-query`, `#find-scope`, `#find-list`); rendered by `rowlists.ts:168` `renderFindPane`; rows `panelrows.ts:454` `findList`; opened by `actionsurface.ts:531` `startFind` | `SearchView` (docked/overlay panel), `FindHere` (Ctrl+F bar inside one sefer, pane/tab scope), `NavBox` (Ctrl+G one place, not a search), `Picker` (Ctrl+O sefer chooser) |
| State guard | synchronous local | `Latest` in `search.ts:194`, `findhere.ts:171`; `setTimeout` settle 160 ms |

**Duplication.** Ksav searches the open document literally (source/preview);
Girsa searches the corpus with modes, chips, facets, scope and a shared chip
row in both shelf search and find-here. Merge plan step 5 says **every** search
box offers regular, semantic and hybrid with grouped hybrid results; only
Girsa's model can carry that without a second engine boundary.

### 1.9 Theming and reading look

| | Ksav | Girsa |
| --- | --- | --- |
| Theme values | `settings.ts:56` `theme: "light" \| "dark"`; `layout.ts:57` `applyTheme` writes `document.documentElement.dataset.theme`; `styles.css:58` `:root` tokens, `:134` dark overrides (2,302 lines) | `session.rs:390` `Theme` = system/light/dark, `:410` `Paper` = theme/light/sepia/night, `:431` `Contrast` = normal/high; `styles.css:16` tokens, `:60` light, `:73` dark, `:85` system media query, `:102/115/128` paper tints, `:143` high contrast (6,459 lines); `toolbar.ts:85` `THEME_ROUND`, `:90` `themeSaid`; `settingsview.ts:725` `applyLook` writes dataset + CSS vars |
| Editor theme | `compartments.ts:69` `themeCompartment`, `:72` `editorTheme` builds a CodeMirror `EditorView.theme` separately from CSS | No editor; all look in CSS variables |
| Document styling | `styles.ts` 1,420 + `customstyles.ts` 200 + `stylecontrols.ts` 371 + `stylespanel.ts` 1,262 = 3,253 lines of **content** styles (fold/heading/callout args in the Typst source), not app chrome | No equivalent content style editor; `Look` sets reading fonts, leading, measure |

**Duplication.** App theming is two systems: Ksav has two answers and duplicates
colours into a CodeMirror theme; Girsa has three answers plus paper tints and
high contrast, all clamped and persisted in Rust. Ksav's `styles.ts` family is a
different concern (document content), not a duplicate of app theme.

---

## 2 · Window-management and scrolling bugs, grouped by root cause

Every item below is from a commit message, a decision record, or a plan in
these trees. **Status** is what the current code at `6ae6655a` says, not what
an older cluster document says (several of those are stale; see §2.6).

### 2.1 Two copies of one value, and nothing that makes them agree

The largest family. A value lives in two places, each copy is right in
isolation, and no test holds them equal.

| Commit | What happened | Root cause | Status |
| --- | --- | --- | --- |
| `76c9fd89` (Girsa, 2026-08-12) | Nine of twenty bugs had one shape: panel list in two places, docked panel inset physical vs reading gap logical, five sorts, language strings in twenty modules. A panel `hidden=false` on a node nobody rendered | two lists / two coordinate systems / two opinions | fixed in Girsa; `dock.ts:1-23` records the rule (one set, class derived) |
| `d81f38ad` (Ksav #170) | A setting reached only `runtime.view`; the other pane kept the old look (typewriter 360 px vs 4 px) | application setting applied to focused pane | fixed by `panestate.toEveryPane`; decision `2026-11-13-a-setting-is-not-a-pane.md` |
| `37c5c7b8` (Ksav #122) | Root direction came from the **document**, so an English UI with a Hebrew sefer mirrored the whole window and pane tree | two different direction questions, one element | fixed; `direction.ts:37,48`; tested by browser `browserlang` |
| `48636067` (Girsa) | Reading size clamped in three places (one in TypeScript); `Look::sane` only on `set_look`, never on load; split ratio clamp lived in `layout.ts` while Rust accepted 0 | one rule in three places across two languages | fixed; `Session::sane` on load (`session.rs:646,709`), shares cross to window |
| `919c906d` (Girsa) | After switching to English the window came back one language behind, in both directions | language cache written **after** the constructors that read it | fixed; write and reload are one function (`say.ts:2345`) |
| `ebf74b7f` (Ksav) | The one checkbox named *synced scrolling* could not turn synced scrolling off; four behaviours behind one flag, one click had no flag | one value answering several questions | fixed; four flags each gate their own function |
| `916d1bed`, `97a1db26` (Ksav #352) | A document's arrangement lost when opening it; then a tab switch restored the document's remembered arrangement over the tab's | arrangement owned by two objects (document and tab) | fixed; document layout and tab tree separated, tests `arrangement`, `layouts` |
| `eb5d4844` (Ksav #139) | Moving a source pane into a populated tab made every pane show the moved pane's document | the window renders **one document into every source pane** (`panestate.ts:261`), while a pane also names a document | fixed by an explicit refusal in `tabs.moveAcross` (`tabs.ts:256`, `tabstrip.ts:83-92`). **Still a design limit**: blocks library + writing side by side; not a bug to patch |
| `c92389ac` (Girsa) | `Beside::between` was built per scroll event (reads two 3.4 MB shards each time) though its comment said once per open pair; session rewritten twice per scroll | a value that could not be held (borrowed type) + no owner | fixed; `Joined` cache (`beside.rs`) and throttled `save_scroll` |
| `08540bcd` (Ksav #197) | Linked preview stopped following whenever the window had two previews | queried the DOM (`querySelectorAll('.preview-host')`, `length===1`) instead of the pane tree | fixed; `panescroll.ts:779` asks the tree; `caretfollow.test.mjs` |
| `8c27fa3e` (Ksav #460) | Link displayed as shared scrolling and scroll travelled back up to the leader; click looked for `#preview` that no longer existed | link modelled as a pair instead of one-way follower | fixed; one leader or none, click reveals in every preview |
| `818ddc0f` (Girsa) | Docked search/bookcase held the keyboard for the whole window; Ctrl+C after clicking a result did nothing | panel table gave `keyboard:"all"` to panels that become columns beside the text | fixed; `away/on/typing` caret and a test over every module that calls `dock()` |
| `c7df0248` (Girsa) | A pane moved between tabs carried its place but a `follows` pointing into the old tab was kept | two facts about an arrangement in two places | fixed; `move_pane` in Rust (`workspace.rs:762`) drops both directions of follow |

### 2.2 Event timing, feedback loops and stale answers

| Commit | What happened | Root cause | Status |
| --- | --- | --- | --- |
| `1c6bc095` (Ksav, 2026-08-17) | Linked scroll mirrored itself: 40 wheel notches asked 2000 px and moved 1086 px, 67 events, worst frame 591 ms | a boolean set before `scrollTop =` and cleared after it; scroll events fire at frame time so the guard was already false | fixed; driver floor + exact echo ledger + one rAF booking (`panescroll.ts:55-130,133,205`) |
| `3572835e` (Girsa, audit M9-M15) | Older `moved` answer dragged followers back; stale scan marks landed on next page; `goToFraction` stayed blank when the fetch filled the window | async answer with no ticket (last to arrive wins) | fixed; per-leader `Latest`, ticket on scan draw, repaint after fetch (`pane.ts:48` Navigation) |
| `8d307366` (Girsa #98) | Table-of-contents click did not navigate (older lookup answered last; in-flight extend fetch hid target) | same race + destination not retried past an in-flight window fetch | fixed; Navigation tickets and retry in `goToId` (`pane.ts:1566`) |
| `15cebb39` (Girsa, 2026-08-18) | The docked search panel stalled scrolling: `find` held the one state mutex while `sefer_lines` (called on every scroll) waited | one lock over unrelated reads | fixed; search behind `Arc<Bar>`, shelf behind `RwLock`; measured 12 `sefer_lines` answering 6–18 ms during a 108 ms search |
| `46d1a2cf` (Girsa #95) | Scrolling slow on a large work; a scroll frame forced layout and dirtied the header every crossed line | measurement and DOM writes per scroll frame | fixed; `measure` once per DOM change, `scrolled()` reads no layout, reports at 80 ms plus a trailing settle (`pane.ts:1030,1392`), fenced in `pane.test.mjs` |
| `0f6955fd` (Ksav) | Separator drag laggy then stuck; resize cursor stayed | `pointerup` went to the element under the pointer, not the bar; every move resized and re-laid out pages | fixed; pointer capture, end on `pointerup`/`pointercancel`/`blur`, one write per frame; browser test drives `page.mouse` |
| `24f3937f` (Ksav #137) | A 542 px jump 1–2 s after scrolling stopped; never reached the preview's bottom going down | exact settle arrived as one late assignment; downward anchor landed on a blank line; pixel proportion not clamped at ends | fixed; settle reads compiled `spotOfLine`, glides 200 ms, `firstInkLine` walks past blank, `endOfScroller` clamps both ends |
| `714fc84d` (Ksav #311) | A stale page request/jump from an earlier compile answered after a newer one | no compile generation on page answers | fixed; stale answers refused |
| `f6bc55a7` (Ksav #119) | Caret follow walked toward next printed line as the caret moved horizontally; short docs pinned to bottom | character offset within a line used as a vertical fraction | fixed; `withinBlock` uses visual y of caret (`panescroll.ts:826` comment) |

### 2.3 Work proportional to state held rather than to what changed (and unbounded accumulation)

| Commit | What happened | Root cause | Status |
| --- | --- | --- | --- |
| `7e8849b2` (Girsa, 2026-08-13) | Pane drew 400 lines and after 240 edges held 17,418 (52,618 nodes); every paint walked every line ever drawn; upward scroll fought browser scroll anchoring | window grew, nothing shrank; explicit correction plus browser heuristic | fixed; `grown` pulls the far end in (`pane.ts:89`), `.pane-body { overflow-anchor: none }`; test runs 240 edges over real 17,418 |
| `b17865e8` (Girsa, 2026-08-12) | Pane drew 400 lines but was handed all 17,418 as 7.7 MB JSON per open; scrolling edges fetched and appended duplicates | renderer's window not the wire's; burst fetch race | fixed; `open_sefer` sends a window, `sefer_lines` serves edges, `sefer_index_of` for jumps; `fetching` collapses to one request, `extending` to one append |
| `6600d50c` (Girsa #15) | Each 300-line edge repainted the whole ~1000-line window and asked `querySelector` per mark | work proportional to held window; per-mark DOM lookup | fixed; `added` returns just the edge (`pane.ts:116`), `byLine` maps marks once (`:258`); measured 72,400 row visits against 243,900 |
| `1c6bc095` (Ksav, same day as the scroll fix) | Preview hydrated a 358 KB SVG with `innerHTML` inside the IntersectionObserver callback (496 ms/page); Typst emitted 2,254 `<use>` per page; prose decorations rebuilt whole document per arrow key (80–180 ms on 520 KB) | heavy work inside frame callback; `<use>` shadow trees; per-keystroke full pass | fixed: idle hydration + cap 40, glyph flatten 496→20 ms, deferred reveal 14–30 ms. **Still open**: 14–30 ms/caret move on 520 KB is still not one frame (`decisions/2026-08-17-the-scroll-that-fought-itself.md:272-275`) |
| `86db846d` (Ksav, 2026-08-12) | Source/preview sync drifted proportionally to how many comments the document had | scrollbar pixels are not printed pixels | fixed; `scrollmap.ts:95` counts printing characters (`proseRegions`), prefix sum per scroll |
| `b5c29be4` (Ksav, 2026-08-18) | Preview only moved when anchor crossed a line boundary | per-line fraction, no interpolation | fixed; `interpolateAcrossLine` (`scrollmap.ts:456`), later corrected to visual y (`f6bc55a7`) |
| `a29c5bed` (Ksav #120) | Small touchpad gesture moved a third of the Settings drawer, and the document behind scrolled at edges | webview delta scale + scroll chaining | fixed; `scrollpolicy.ts:85` native delta conversion + writer speed; `overscroll-behavior: contain` |
| `fc2ac1c9` (Ksav) | Typewriter scrolling could not move the caret line at all | only padding below the text; parking line needs padding above (negative offset clamped) | fixed; equal padding top/bottom, caret line anchored by fraction (`focus.ts:93-178`) |

### 2.4 Ownership and lifetime of a pane's place

| Commit | What happened | Root cause | Status |
| --- | --- | --- | --- |
| `e369043f`, decision `2026-08-16-three-panes-one-caret.md` (Ksav) | Switching document and returning put all three panes at the focused pane's caret | open set stores one state per document; a pane's place is per pane per document | fixed; `paneplaces.ts` keyed pane+doc, clamped, swept on close/arrangement; preview restored after pages drawn |
| `1024c8b4` (Ksav #433) | A reload put every box back at the top; preview places stale | places only in memory / restored before pages existed | fixed; `ksav.panePlaces` localStorage flushed on switch, scroll, pagehide, beforeunload; preview restored after `drawPagesEverywhere` |
| `51dab57b` (Ksav) | No way to zoom one pane (or its split) without closing others | zoom modelled as rebuilding the tree | fixed; zoom is classes over live DOM, preserves editors, scroll, folds, undo |
| `7a61f00f`, `d0a9e87a` (Girsa) | Only the mefarshim door could split a tab; the tab strip vanished at one tab, taking the only close control | feature built as side effect of one door; one rule (`tabs.length > 1`) hid the strip | fixed; `here` destination and Ctrl+Enter in picker; strip draws at one tab and setting `tabStrip` in Ksav (`tabs.ts:125`) |
| `37e8e0f3` (Girsa) | Minimise undid itself; panels spoke the previous language after switch; browser fixture drew different shelf order | click bubbled; constructors ran before language known; fixture grouped differently from real shelf | fixed; `event.target === sheet`, language cache + reload, fixture calls `works_on` |
| `0f6955fd` / `1c6bc095` (Ksav) | Pane strip was two buttons; HTML5 drag never fired in Tauri | HTML5 drag disabled by WebView2 `dragDropEnabled`; drag not a pointer gesture | fixed; pointer-events drag, drop middle = swap, edge = move/split |

### 2.5 The wrong quantity for a scroll position, or no clamp at the ends

| Commit | What was measured wrong | Fix | Status |
| --- | --- | --- | --- |
| `86db846d` | scrollbar pixels ↔ printed pixels | printing-character prefix sum (`scrollmap.ts:95`) | fixed |
| `24f3937f` | blank line as downward anchor; unbounded proportion at ends | `firstInkLine`, `endOfScroller` clamp (`scrollmap.ts:291,338`) | fixed |
| `f6bc55a7` | horizontal character offset as vertical fraction | visual y via `coordsAtPos`/`lineBlockAt` (`panescroll.ts:856-880`) | fixed |
| `916d1bed` (#402) | short document jumped to bottom when caret on last line | `lineTopInPreview` baseline for printed line; fallback clamps (`panescroll.ts:801`) | fixed |
| `d7aea74b` (#403) | Select All threw preview to last page | whole-document selection is not a caret move; guard skips follow (`panescroll.ts:845-850`) | fixed |
| `7e8849b2` | explicit scroll correction plus browser scroll anchoring = double shift | `overflow-anchor: none`, `holdingPlace` (`pane.ts:1311`) | fixed |

### 2.6 Which of these still exist at `6ae6655a`

**Still open, confirmed in the tree/docs:**

1. **The duplication itself.** Every concern in §1 still has two implementations;
   the same classes keep returning (above tables show each class paid for in both
   repositories). This survey is for removing it, not a bug in either app.
2. **Ksav #164, the `e.code` / `e.key` split — partly open.** Letters and digits
   are held by `keylayout.test.mjs`, and `hideLine` moved off `Mod-/`. Still
   listed as not held: punctuation chords on layouts that move them
   (`hideBlock: "Mod-Shift-/"`, `hiddenBreak: "Mod-Alt-/"` at
   `bindings.ts:109,111`; zoom pair on `=`/`-` at `:413-414`; bracket chords) and
   Alt chords off a US layout (`bindings.ts:525-539`; `PLAN.md:647`).
3. **Ksav #163 — open only as a measurement.** Multi-preview caret follow is
   implemented (`panescroll.ts:779`, `caretfollow.test.mjs`), two previews keep
   their own page across edits (`preview.ts` place/keep), but **no built-in
   arrangement has two linked previews, so the settle and preview window with two
   are not measured in the assembled app** (`PLAN.md:646`).
4. **Ksav 520 KB caret cost.** 14–30 ms per caret move on a 520 KB document,
   improved from 80–180 ms, still three to six times one frame; the residue is
   CodeMirror's own redraw
   (`decisions/2026-08-17-the-scroll-that-fought-itself.md:272-275`).
5. **Ksav's one-document-per-window limit** (`tabs.ts:230-268`,
   `tabstrip.ts:83-92`, `panestate.ts:261`). Not a bug; a design limit that
   refuses the owner's side-by-side library+writing inside one tab today.
6. **Girsa verification gaps** (not proven bugs): nobody has dragged a sefer
   with a mouse — the HTML5 gesture is unsynthesizable (`not-yet.md:72`); WebKit
   rendering is unseen (`:75`); concordance/kept-mefarshim flows never opened in
   the real shell (`:73-74`).
7. **Girsa owner-blocked window work** (not bugs): #38's product questions and
   #40 native shell wait on a ruling; #44 (kept mefarshim/packet) and #47
   (parallels comparison tab) want a window surface
   (`girsa/docs/PLAN-2026-12-17.md:66-78,329,347`). Ksav's UAT #8, #9, #11, #14
   and Girsa #44/#47 are the work the merge plan says is designed against this
   window, not against either old shell.

**Fixed in code, still listed open in older documents (do not trust those lists
alone):**

- `ISSUE-CLUSTERS.md:134-172` lists #402, #403, #411, #414, #415, #433, #434,
  #447, #450, #350, #351, #352 and more as open; commits `916d1bed`, `d7aea74b`,
  `fab46209`, `1024c8b4`, `3be02015`, `b51004b5` close them, and `PLAN.md:877-879`
  marks #350–#352 done. Verified against current code where cited (§1–§2).
- `girsa/triage.csv:37` lists **#54 corrupt session silently resets workspace**;
  current `session.rs:646-700` moves an unreadable file aside and reports where
  it went. The row is stale.

---

## 3 · Which implementation to keep, and why

One implementation per concern in the combined window. Where the two sides did
different halves of the same concern (a controller and a buffer, a table and a
speller), the kept part is named; that is one layer with an adapter, not two
policies.

| # | Concern | Keep | Reason | What is ported / retired |
| --- | --- | --- | --- | --- |
| 1 | **Panes, windows, tabs, layouts** | **Ksav's view-box model** — `views.ts` (scope × mode), `panes.ts` tree, `panehost.ts` render, `paneview.ts` editor hosting, `panedrag.ts`, `panemenu.ts`, `tabstrip.ts`, `tabs.ts`, `layouts.ts`, `paneplaces.ts`. Keep the state in the merged Rust session rather than `settings.ts` localStorage | It is the only model that separates *what* (a document or view) from *where* (a box) and already hosts editable and read-only views; it has one undo history across views, nested splits both axes, drag/move/swap, region zoom, named layouts and per-pane places. Girsa's `workspace.rs` is sefer-only (`Pane { slug, classes }`) and would need the same generalisation, while losing the editor host. The shell the owner already decided (`2026-11-23-the-shell-is-an-office-ribbon.md`) is Ksav's | Port from Girsa: stable pane ids, ratio bounds and `sane` on load (`workspace.rs:488`), per-pane buffer reference (so a library and a writing document can coexist — lifts #139's refusal at `tabs.ts:256`), Rust session persistence. Keep Girsa `pane.ts` `PaneView` as the **library buffer renderer**. Retire `workspace.rs` as the window authority and `panestate.ts` as a second tree store |
| 2 | **Scrolling and linked follow** | **One controller: Ksav's `panescroll.ts` + `scrollmap.ts` + `scrollpolicy.ts`.** **One line-buffer adapter: Girsa's `PaneView` window arithmetic** (`grown`, `added`, `measure`, `holdingPlace`, `extend`, throttled `reportTop`) | The cross-pane driver is the only implementation with a scroll floor, exact echo ledger, rAF batching, eased exact settle, end clamps and a printed map — every one of which fixed a measured defect (§2.2, §2.3, §2.5). `PaneView` is the only bounded line virtualizer, proven on 17,418 real segments; CodeMirror and the SVG preview are already virtualized by their libraries and need adapters | Port Girsa's pure tests (`pane.test.mjs`: `grown`, `added`, `foldedRows`, `topRowAt`, `cutRuns`, `nextPlace`) and its `overflow-anchor: none` / `holdingPlace` rules onto the library adapter. Keep Rust `workspace.rs:900` `moved` and `beside.rs` as the **answer** for related library panes; route it through the controller, and retire `main.ts:1561` `whenMoved` as a second policy (`goToFraction` survives only as the `Unrelated` fallback inside the library adapter) |
| 3 | **Keymap** | **Ksav's keymap**: `bindings.ts` (`DEFAULT_KEYS`, aliases, `eventToKey`, `actionOnChord`, `keyHint`), `compartments.ts:178` `buildShortcutKeymap`, `keyhint.ts`, `keymodes.ts` | It is the only side whose spelling is held equal to CodeMirror's character-first matching (`keylayout.test.mjs`, `fixShiftLetter`, `codeToKey`) and the only one with full Vim/Emacs takeover plus `:`/`M-x` commands. Girsa's `said()` (`keys.ts:37`, four lines) does not know CodeMirror and its table has ~25 actions against Ksav's ~90; #164 shows what a second reader costs | Port from Girsa: the displacement rule (`keys.rs:202-256`: a reader's binding displaces the default instead of colliding), real-press capture (`capture.ts`), generated card cross-check (`keys.test.mjs`). Store overrides in the merged Rust session. Retire `keys.rs`/`keys.ts` from the combined window (the girsa-only build keeps them per merge step 2) |
| 4 | **Command palette** | **Ksav's palette** — `palette.ts`, `panelrows.ts:611,638` | It exists, has arrow/Home/End/Enter/Escape handling, reports its 30/60 caps, and its rows are already shared with menus and help; Girsa has no palette. One palette is the doorway to the one command surface | Feed rows from the merged command registry (Ksav actions + Girsa commands as services, step 3) and filter by the focused buffer's layers; port Girsa `Latest` for any async row source. Retire nothing on Girsa; add no second catalogue |
| 5 | **Settings** | **Girsa's store and contract**: `session.rs` `Session`/`Look`/`Look::sane`/`Session::sane`, load-time clamp, atomic `session.json` save; **one panel** built on `settingsview.ts`'s rule (rows send, one place clamps, real-press key capture), carrying Ksav's fields | One source of truth, clamped on load and on write, not bound by the browser's ~5 MB localStorage quota; no dead fields or field duplicated on document and app (Ksav's own `settings.ts:17-39` records that lesson). The merged app needs one panel in which both apps' settings are visible | Port every Ksav field from `settings.ts:45-665` into typed Rust structs with defaults/migrations, and Ksav's typed `Field`/`ValueOf` as a generated TS view over them. `shellsettings.ts` ribbon layout becomes part of the same session. Retire `settings.ts` localStorage, `settingsdrawer.ts` as a second panel, and per-panel clamp code |
| 6 | **Interface language (i18n)** | **Girsa's `say.ts`**: one table with both columns in each row, `say`/`fill`, `say.test.mjs` (no blank column, no bare literal outside the table), and `switchInterfaceTo` (cache + reload as one act) | A missing translation is a type error rather than an English fallback (`i18n.ts:48-50`); one switch function closes the write-after-read ordering bug (`919c906d`); the test reads every module. Ksav's two dictionaries and `data-i18n` second list can drift | Port all Ksav strings into the single table; keep thin `t`/`tf` wrappers over it if that shortens the move of ~2,986 call sites (mechanical, guess: the largest single edit in the migration). Retire `i18n-en.ts`/`i18n-he.ts` as separate dictionaries and the `data-i18n` re-translate sweep |
| 7 | **RTL and text direction** | **Ksav's `direction.ts` + `bidi.ts`**: interface direction on the root, document direction on each text surface, per-line base direction with blank-line inheritance, syntax isolates, caret tested | It is the only side that handles Hebrew/English mixed inside a paragraph, blank lines between Hebrew lines (caret stuck), and syntax isolation; it is tested and was the fix for a measured whole-window mirror (#122). Girsa's CSS list of 13 selectors is a list a new corpus surface can be left out of | Apply the document direction to `PaneView` line elements and keep `dir` on the reading surfaces; replace `styles.css:5634-5661` as the rule (may stay as a belt-and-braces fallback). Answer Q5 (pane order) before changing split orientation |
| 8 | **Search boxes** | **Girsa's search stack**: `SearchView`, `FindHere`, `chips.ts`, `NavBox` (go-to, not search), Rust `girsa-search` | Merge plan step 5 requires every search box to offer regular, semantic and hybrid with separate hybrid groups. Girsa already has the engine-backed modes, chips, facets, scope (pane/tab), shared chip row and `Latest`; Ksav's `find.ts` is literal substring search over source/preview and cannot grow those modes without a second engine boundary | Port Ksav's source/preview scope (and editor local match if wanted) into the same box as a **document scope**; port Ksav's `findIn` pure matching only if the writing document is not indexed. Retire the Ksav find drawer (`layout.ts:180-226`, `rowlists.ts:168` find half) as a second search UI; keep `NavBox` as the go-to box |
| 9 | **Theming and reading look** | **Girsa's theme system**: `session.rs` `Theme`/`Paper`/`Contrast`, the token sets in `styles.css`, `applyLook` (`settingsview.ts:725`), `THEME_ROUND`/`themeSaid` (`toolbar.ts:85,90`) | Three themes (system/light/dark), four paper answers, high contrast, reading fonts/leading/measure — all clamped and persisted in Rust. Ksav has two themes and duplicates its colours into a CodeMirror `EditorView.theme` (`compartments.ts:72`) | Drive the CodeMirror theme from the same CSS variables (one token source) instead of a second palette; port Ksav's editor colour needs into the token set. Keep Ksav's `styles.ts` family as **document content styles**, not app theme |

**The shape that results.** A **buffer** is what a pane shows: a library sefer (Girsa's
`PaneView`), a writing document (Ksav's CodeMirror view, writer/source/preview/outline),
or a derived view. A **box** is where it sits (Ksav's `Leaf`: view, link, place, zoom).
One Rust session owns the tree, tabs, focus, sizes, names and places. One TS window
layer renders it, one scroll controller drives follow across buffers, one keymap
resolves through the focused box's layers, one palette lists what it can run, one
settings store/panel clamps and persists, one bilingual table and switch, one
direction/bidi layer, one theme token set, one search stack. Anything not on this
list is retired, not kept beside it.

---

## 4 · Migration in small steps, each testable

Steps 1–4 are the foundation and change no visible surface until step 3's
feature flag. Steps 5–11 each replace one duplicated concern. Step 12 deletes
the old shells only after their tests have moved. Every step carries its own
gate; no step is "done" because it compiles.

**0 · Owner answers first.** Ask §5 Q1–Q19 (at least Q1, Q2, Q3, Q4, Q5, Q13,
Q14, Q15). No UI step starts before the questions it depends on are answered; the
foundation can be built behind the old shells meanwhile. *(Guess: Q1/Q2/Q3 change
which buffer type each pane writes into; asking first avoids a rewrite.)*

**1 · One session store.** Port Ksav's settings fields and Girsa's `Session` /
`Look` into one Rust schema. Keep Girsa's `load` (quarantine unreadable file and
say where), `sane` on load and write, atomic save. The old Ksav UI reads a boot
snapshot through the same service registry (step 3); the old Girsa UI keeps
reading the same session. **Gate:** every existing Ksav settings blob round-trips
through the new schema with the same effective values; every Ksav
`settings.test.mjs` case (defaults, migration, write failure) and Girsa
`session` tests pass; a bad number in a session file is clamped on load; an
unreadable file is moved aside and reported. No UI change.

**2 · One window-tree authority.** Move the Ksav `panes.ts` pure model
(leaf/split, `split`, `closePane`, `swap`, move, zoom, balance, named layouts,
`paneplaces` places) into the Rust session and make the TS tree a serialized
snapshot plus render helpers. Carry Girsa's stable pane ids and ratio
bounds/sane. **Gate:** the whole of `panesystem.test.mjs`,
`paneplaces.test.mjs`, `arrangement`/`layouts` tests ported and green against
the Rust store; Rust unit tests for split/close/move/swap/balance/ratio clamp;
property test that any sequence of commands leaves one valid tree; a source
fence fails if two modules build a pane tree. Browser test: split, resize,
move, zoom → reload restores the same tree, fractions and places.

**3 · Per-buffer panes: library and writing side by side.** Add a buffer
reference to the leaf (writing document / library sefer / preview / outline);
stop rendering one document into every source pane (`panestate.showInEveryPane`)
and remove `tabs.moveAcross`'s mixed-document refusal; the library buffer
renders through Girsa's `PaneView` and the writing buffer through `paneview`'s
CodeMirror host. **Gate (browser, the owner's sentence):** open a sefer in one
pane and a writing document in another in the same tab; typing in writing does
not touch the library; scrolling one does not move the other unless linked;
reload restores both; a pane can be moved into a populated tab without refusal;
opening a sefer whose data is missing names the failure and does not take the
window down. This is the step that proves the merged window can do the thing the
owner asked for.

**4 · One scroll layer.** Define the buffer scroll adapter (scrollTop, max,
fraction, line/place, written-value bookkeeping) and route both buffers through
Ksav's `panescroll` driver. Keep Girsa's `PaneView` arithmetic inside the
library adapter; keep Rust `Beside`/`moved` as both library panes' placement
answer, not a second TS policy in `whenMoved`; keep `scrollpolicy` for floating
surfaces. **Gate:** all of Ksav `scroll`, `scrollmap`, `caretfollow`,
`panescroll` tests and Girsa `pane.test.mjs` pass on the one layer; synthetic 40
wheel events produce no echo loop and reach the requested pixels; library window
span stops growing after 240 edges; paint count equals `added` rows; editor↔preview
settle glides (not one jump) and reaches both ends; two library panes align by
Rust `Place::At`, say `NoPlace` and stay put on a line with no comment, and use
the labelled proportional fallback only when `Unrelated`; a source guard refuses
layout reads inside `scrolled()`.

**5 · One keymap.** Keep Ksav's `bindings.ts`/`buildShortcutKeymap`/`keymodes`
as the resolver; store the reader's override map in the Rust session; port
Girsa's displacement rule, real-press capture and card cross-check. **Gate:**
`keylayout.test.mjs` and a ported `keys.test.mjs` green; every action has one
default or a deliberate unbound row; no two actions share a chord; a rebind
displaces the default and survives reload; the same keydown is spelled the same
in the editor and the window on the layout matrix; while Vim/Emacs is active it
writes nothing into the library buffer and every command is still reachable by
`:`/`M-x`; the shortcut card and every row's key hint come from the table.

**6 · One command palette.** Feed Ksav's palette from the merged command
registry, filtered by the focused box's layer (unavailable for a library buffer
is not listed; writing commands run in the writing buffer). **Gate:** a browser
or DOM test lists both families' commands, hides what is unavailable here, runs
the selected command in the focused buffer, and passes arrow/Home/End/PageUp/PageDown/Enter/Escape;
the palette's key hints follow the one keymap and editing mode; no second list
of command names exists in source.

**7 · One settings panel.** Rebuild one panel on the session schema: reading
look, editor/writing, keys, shell/ribbon, search, general; rows send and Rust
clamps; real-press key capture with Escape and close both disarming. **Gate:**
every field round-trips; a value out of range is clamped only in Rust (source
fence: no clamp in TS); every control has a name and follows `#399` dialog rules;
closing the panel while capturing leaves no armed listener; both languages
work; settings test covers read and write failure. Delete `settingsdrawer.ts`
and `settingsview.ts` as separate panels after parity.

**8 · One bilingual table and language switch.** Convert the merged strings to
one table with both columns; one `say`/`fill` (or thin `t`/`tf` over it); one
`switchInterfaceTo` that preserves tabs, panes, places and settings. **Gate:**
every key has non-empty Hebrew and English; a source sweep rejects a bare UI
literal outside the table; switching language keeps the window, tabs, pane
places and open settings; both directions of switch work (Hebrew→English→Hebrew).

**9 · One direction and bidi layer.** Apply `rootDir`/`textDir`/`bidiSupport` to
both buffer kinds; set `dir` on library line surfaces instead of the selector
list; keep per-line direction and isolates in writing/source. **Gate:** four
combinations (Hebrew/English UI × Hebrew/English document) have root direction =
interface and text direction = document; an English paragraph in a Hebrew
document lays out and carets correctly; a blank line inherits its opener's or
previous line's direction; syntax is isolated without moving the caret; a
browser check reads `dir` off both surfaces. Pane order follows Q5.

**10 · One theme layer.** Make Girsa's CSS token sets the only app palette;
generate the CodeMirror theme from the same variables; port Ksav's editor
colour needs into tokens. **Gate:** computed colours for `system`/`light`/`dark`,
`paper`, `contrast` change both a library pane and a writing pane; no raw colour
literals in the editor theme module; a test asserts both buffers react to the
same `applyLook`; default follows the owner's answer (Q15).

**11 · One search stack.** Keep Girsa's `SearchView`/`FindHere`/`chips`/`navbox`;
add the writing document as a search scope backed by the same engine or the
ported `findIn` matcher; remove Ksav's separate find drawer. **Gate:** the same
chip row appears in library search, find-here and writing-document search; all
modes and hybrid groups are offered; zero results clears old rows; a stale
answer is dropped (`Latest`); Ctrl+F searches the buffer in front of you and
Ctrl+Shift+F searches the library (Q18); pane/tab find scope works; results land
in the right buffer.

**12 · Retire the old shells and close the open items in the one layer.** Delete
Ksav's duplicated settings store/panel, `panescroll` preview-only assumptions and
find drawer; delete Girsa's `workspace` authority, `whenMoved` policy,
`keys.ts`/`keys.rs` combined-window copy, `styles.css` pin list as a rule,
theme token duplicates where superseded. Port `#164`'s remaining punctuation and
Alt chords with a layout matrix and a real keyboard check; add the #163
two-linked-preview assembled measurement; keep the 520 KB caret budget visible;
run a browser walk of all nine concerns. **Gate:** a source fence finds no
second tree/store/table/theme/search implementation in the combined build;
both old app suites' tests are mapped and green on the combined build; the
browser walk covers library+writing side by side, split/close/move/zoom, linked
and unlinked scroll, keymap/rebind, palette, settings, language, theme, search;
the open items in §2.6 are either tested or restated with a date.

---

## 5 · UI questions only the owner can answer

Short questions, plain words. Each has options and a recommendation; the
recommendation is what I would build if the answer were mine. Answers change
what §4 builds, not whether the foundation is worth doing.

**Q1. What is a “library buffer”?**
- One sefer you are reading, opened as a pane. The shelf is only how you pick it.
- The shelf list itself, as a pane.
- Both: a shelf list that opens seforim beside it.

**Recommendation:** one sefer text as the buffer; the shelf stays a chooser/overlay.
That is what “sit side by side” needs, and both apps already treat a sefer as the
unit.

**Q2. Is the writing buffer an ordinary document?**
- A normal `.ksav` document, opened from the library or from a personal buffer list.
- A special lightweight note that is not a document.

**Recommendation:** a normal `.ksav` document. Girsa's drawer writes `.ksav`
files through the same writer (`writing.ts:1-7`); Ksav edits documents; one kind
of file avoids a second save path.

**Q3. When both are open, where do they sit?**
- Side by side: library on the right, writing on the left in a Hebrew window (reading order).
- Side by side the other way round, always physical left/right.
- Writing below the library.
- Writing as a drawer along the foot, as Girsa has it now.

**Recommendation:** side by side, writing on the left in a Hebrew window. That is
the owner's sentence made concrete; a pane also lets it be resized, moved or
closed. (A drawer cannot sit side by side.)

**Q4. What should search, shelf, links, notes and other panels be?**
- Panes in the same split tree, with layout presets that park them beside the text.
- Docked columns that narrow the reading, as Girsa does.
- Floating drawers that cover the text, as Ksav does.

**Recommendation:** all panes in the same tree. One layout mechanism instead of
three, and any panel can then be moved, resized or put beside the writing buffer.

**Q5. In a Hebrew window, when you split a pane across, where does the new pane go?**
- To the left: the first pane stays on the right, the new one is beside it (reading order).
- To the right: panes stay physically left-to-right whatever the interface language.

**Recommendation:** new pane to the left in a Hebrew window (first pane right, as
Girsa's `layout.ts:8-14` does). It matches how a daf is read and what a Hebrew
reader expects; the question stays open for an English window.

**Q6. What comes back after a restart?**
- The window's tabs and arrangements exactly as they were.
- Each document's own last layout, whichever tab it opens in.
- Both: restore the window's tabs, and use a document's own layout when it is opened fresh.

**Recommendation:** both, with that rule. It is what each app already promises
(`session.rs:724`, Ksav's `layouts.layoutOf` command) and loses nothing.

**Q7. When one library pane follows another, what should it do?**
- Related sefer: go to the matching place. No comment there: stay still and say “nothing here”. Unrelated sefer: scroll proportionally and say “roughly”.
- Related sefer: slide to the nearest comment.
- Always scroll proportionally.
- Never move automatically; only a click moves the other pane.

**Recommendation:** the first. It is Girsa's rule (`beside.rs:1-30`; `pane.ts:1517`)
and avoids showing a comment on a different line while the header names the
current one.

**Q8. Is a scroll link one-way or shared?**
- One-way: each pane follows at most one other pane, or none.
- Shared: two linked panes follow each other both ways.

**Recommendation:** one-way, one leader or none. Ksav changed to this on
2026-12-22 (`8c27fa3e`), Girsa already works this way, and it removes the two-pane
echo problem by construction.

**Q9. Should a library buffer follow the writing buffer?**
- No, unlinked by default; the reader may link it if wanted.
- Yes, follow proportionally by default.
- Yes, jump to citations as they are typed.

**Recommendation:** unlinked by default. Two unrelated texts moving each other
is noise; a reader who wants it can pick the writing pane as leader.

**Q10. When Vim or Emacs editing is on, which panes does it take over?**
- Only the buffer you are typing in (writing); window keys keep working.
- The whole window, as Ksav does now; commands stay reachable by `:` / `M-x`.

**Recommendation:** only the writing buffer. A reader may be reading a sefer in
the next pane; `j`/`k` should not be a vim command there, and the window's own
keys (tab, palette, settings) should stay reachable.

**Q11. Should there be one command palette for both buffers?**
- One palette for the window, showing commands for the buffer in front of you.
- One palette for writing and a separate one for library.
- None for the library; keep Ksav's for writing only.

**Recommendation:** one palette, filtered by the focused buffer. One command
surface is merge step 3's whole point; two palettes would be two rules for what
can be found.

**Q12. Should there be one settings panel for both buffers?**
- One panel opened at Ctrl+, with sections: Reading, Writing, Keys, Search, General.
- Two panels, one per app.
- Settings docked as a pane beside the text.

**Recommendation:** one panel over the window, with sections. A setting is still
not a pane (`2026-11-13-a-setting-is-not-a-pane.md`), and one panel is one place
to look.

**Q13. Should window language and sefer/document language stay two settings?**
- Two separate settings: window language and the language of the text/sefer names.
- One setting for both.

**Recommendation:** two, as both apps already have. A reader who learns in
Hebrew may want the buttons in English, and the reverse (`say.ts:1-23`).

**Q14. When the window language changes, may the window redraw in place or reload?**
- Redraw in place, keeping the settings panel open.
- Reload the window; tabs, panes and places come back from the session.

**Recommendation:** redraw in place if the one renderer can do it cleanly;
otherwise reload is safe because the session is in Rust (`say.ts:2345`), and the
reader should not lose the settings panel they are standing in.

**Q15. What should the default theme be, and which choices stay?**
- Follow the system by default, with system / light / dark and the paper tints and high contrast kept.
- Dark by default (Girsa's current look).
- Light by default (Ksav's current look).

**Recommendation:** follow the system, keep all choices. It respects the
reader's machine and the owner already asked for a light mode not to be hidden
(`291af9ba`).

**Q16. Should the reading look — font, line height, column width — apply to the writing buffer too?**
- Library buffer only; writing uses the document's own styles and page setup.
- Both buffers share one reading look.
- Separate reading look and writing look.

**Recommendation:** library buffer only. Girsa's reading look is for a sefer on
screen; the writing document already has its own styles and page setup in Ksav.

**Q17. Should library search and document search be one box or two?**
- One box with a scope switch: this buffer / this sefer / whole library, with the same mode chips.
- Separate boxes: a library search panel and a document find bar.

**Recommendation:** one box with a scope switch. Merge plan step 5 already asks
every search box to offer regular, semantic and hybrid; one box means those
choices cannot differ between them.

**Q18. What should Ctrl+F and Ctrl+Shift+F do?**
- Ctrl+F searches the buffer in front of you; Ctrl+Shift+F searches the whole library.
- Ctrl+F searches the library; Ctrl+Shift+F the buffer.
- Both search the library.

**Recommendation:** Ctrl+F current buffer, Ctrl+Shift+F library. This is what both
apps converged on (Girsa `keys.rs:60-63`; Ksav's find is scoped to the open
document) and what every editor a reader has used does.

**Q19. Should the tab strip be shown when there is only one tab?**
- Always (with a setting to hide it).
- Only when there are two or more tabs (with a setting to always show).
- Never unless asked.

**Recommendation:** always by default, with the setting. Both histories show a
hidden-at-one strip takes away the only close control and hides how to make a
second tab (`d0a9e87a`; Ksav `tabs.ts:125` already defaults to always).

**Already ruled elsewhere, not asked again:** the shell is one Office ribbon
(`2026-11-23-the-shell-is-an-office-ribbon.md`); a pane holds a view (scope ×
mode) and links are one leader (`2026-11-23-frontends-are-views-in-boxes.md`);
settings are not panes (`2026-11-13-a-setting-is-not-a-pane.md`). If any of
these should change for the merged window, say so in the answer.

---

## 6 · What was read, and what was not checked

**Plan and decisions.**

- `/home/shaul/ksav/decisions/2026-12-22-merge-plan.md` (steps 0–5, open issues)
- `decisions/2026-08-14-every-pane-is-the-editor.md`
- `decisions/2026-08-14-one-pane-one-siman.md`
- `decisions/2026-08-16-three-panes-one-caret.md`
- `decisions/2026-08-17-the-scroll-that-fought-itself.md`
- `decisions/2026-08-21-a-layout-engine-with-no-direction.md`
- `decisions/2026-11-13-a-setting-is-not-a-pane.md`
- `decisions/2026-11-23-frontends-are-views-in-boxes.md`
- `decisions/2026-11-23-the-shell-is-an-office-ribbon.md`
- `decisions/2026-11-23-the-shell-is-built-from-placements.md`
- `decisions/2026-11-30-the-table-was-wrong-not-the-keycap.md`

**Plans, audits, handoffs.**

- `PLAN.md` (standing items #163/#164 at :646-647; #350–#352 closed at :877-879)
- `ISSUE-CLUSTERS.md:128-175` (stale in places; see §2.6)
- `FRONTENDS.md`, `HANDOFF-frontends.md`, `docs/ui-architecture.md`
- `girsa/docs/PLAN-2026-12-17.md` (items 30–42, 44–47; owner questions :66-78)
- `girsa/docs/not-yet.md` (:41-77), `girsa/FINDINGS.md` (table; F1–F6 entries
  read), `girsa/triage.csv` (#44/#47/#54)

**Source files read with line counts and cited lines.**

- Ksav frontend: `ksav/app/src/` — `views.ts`, `panes.ts`, `panestate.ts`,
  `panehost.ts`, `paneview.ts`, `panedrag.ts`, `panemenu.ts`, `paneplaces.ts`,
  `panescroll.ts`, `scrollmap.ts`, `scrollpolicy.ts`, `tabstrip.ts`, `tabs.ts`,
  `layouts.ts`, `layoutpicker.ts`, `layout.ts`, `palette.ts`, `panelrows.ts`,
  `panels.ts`, `rowlists.ts`, `find.ts`, `bindings.ts`, `keyhint.ts`, `keymodes.ts`,
  `compartments.ts`, `settings.ts`, `settingsdrawer.ts`, `shellsettings.ts`,
  `i18n.ts`, `i18n-en.ts`, `i18n-he.ts`, `direction.ts`, `bidi.ts`, `styles.ts`,
  `styles.css`, `focus.ts`, `zoom.ts`, `actionsurface.ts`, `placement.ts`,
  `commands.ts`, `girsa.ts`, `preview.ts` (comments), `appheader.ts`/`header.ts`
  (theme refs).
- Ksav tests named: `keylayout.test.mjs`, `caretfollow.test.mjs`,
  `paneplaces.test.mjs`, `panesystem.test.mjs`, `settings.test.mjs`,
  `pane.test.mjs` (referenced from commits/docs; not run).
- Girsa frontend: `girsa/app/src/` — `main.ts`, `pane.ts`, `layout.ts`, `tabs.ts`,
  `dock.ts`, `writing.ts`, `shelf.ts`, `picker.ts`, `navbox.ts`, `search.ts`,
  `findhere.ts`, `chips.ts`, `follow.ts`, `keys.ts`, `say.ts`, `settingsview.ts`,
  `toolbar.ts`, `controls.ts`, `capture.ts`, `styles.css`, `api.ts` (types).
- Girsa Rust: `girsa/crates/girsa-app/src/workspace.rs`, `session.rs`, `keys.rs`,
  `beside.rs`, `shelf.rs` (sizes; structure), and `girsa/crates/girsa-search` size.
- Girsa tests named: `say.test.mjs`, `keys.test.mjs`, `pane.test.mjs`,
  `follow.test.mjs`, `panel.test.mjs` (referenced from commits/docs; not run).

**Commits read in full or in message.** `1c6bc095`, `7e8849b2`, `b17865e8`,
`6600d50c`, `3572835e`, `15cebb39`, `7af4067b`, `46d1a2cf`, `8d307366`,
`ed26d57a`, `b5c29be4`, `24f3937f`, `a29c5bed`, `f6bc55a7`, `c92389ac`,
`86db846d`, `fc2ac1c9`, `ebf74b7f`, `e369043f`, `51dab57b`, `c7df0248`,
`eb5d4844`, `37c5c7b8`, `d81f38ad`, `20eb145e`, `76c9fd89`, `cadab452`,
`8c27fa3e`, `08540bcd`, `916d1bed`, `97a1db26`, `c154dfdc`, `77f61c93`,
`0f6955fd`, `b51004b5`, `1024c8b4`, `818ddc0f`, `7a61f00f`, `d0a9e87a`,
`48636067`, `9d5d7af9`, `5a39f4a6`, `37e8e0f3`, `6ff0ee28`, `919c906d`,
`291af9ba`, `2f5b735d`, `435fd287`, `b9d0852e`, `4e1f03df`.

**Not checked.** No build, test suite, linter, browser, or acceptance run was
performed, because this task is read-and-write only. Status of a fixed bug is
read from its commit message and current code, not re-run. GitHub issue bodies
were not read (no `gh`); issue references come from local plan/cluster/triage
documents and commit messages, some of which are stale as noted. The merge plan
file is outside the checkout. The decision record it links
(`2026-12-22-one-application-three-builds.md`) is not in `decisions/` at this
cut, so it was not read here. Effort estimates in §4 are guesses and marked
where stated.

