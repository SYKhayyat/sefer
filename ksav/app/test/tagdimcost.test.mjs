// What dimming outside the tag costs on a caret move and on a keystroke.
//
// The dimming is on by default and it redraws on every keystroke and every
// caret move, so its price is paid more often than anything else in the editor.
// It answered each one by copying the whole document out of the editor into a
// string of its own, finding the scan by comparing that string with the text of
// every scan held, and then walking every bracket in the document once per line
// on screen: 649,491 characters copied and a million brackets looked at to dim
// fifty lines, per arrow key, with the caret in a footnote of a sefer.
//
// Counted, as `changecost.test.mjs` counts and for its reason: what is copied
// out of the document, and what is read out of the scan's frame list. A caret
// move may do neither; a keystroke may copy the document once — the copy the
// scan is made from, which everything shares — and read the frames a bounded
// number of times.
//
// **What the counts cannot see** is work on a list already taken out of the
// scan: the walk over every bracket per visible line was exactly that. So a run
// of caret moves is also timed against a scan of the same document in the same
// process, the way `changecost.test.mjs` does it.
//
// The other half holds the answer still: the nesting is checked against its
// definition written out the long way, at every position of a few hundred
// documents of bracket soup — unclosed tags, strays, strings and statements
// included, because the short way leans on frames nesting and that is the
// lexer's promise, not this file's.

import { check, ok } from "./harness.mjs";
import { atMost, counting, countedIn, meter, quickest, withinScans } from "./costs.mjs";
import { EditorState } from "@codemirror/state";
import { nestingAt, tagDimDecorations, wholeTagCount } from "../.tmp-test/tagdim.mjs";
import { proseMode } from "../.tmp-test/ksav-lang.mjs";
import { narrowing } from "../.tmp-test/narrowing.mjs";
import { clearScanCache, scan, scanFromScratch, scanDoc } from "../.tmp-test/spans.mjs";
import { SEFER_810, sefer } from "../tools/seferfixture.mjs";
import { soup, stream } from "./soup.mjs";

/** The dimming's default strength, as `editorstate.ts` hands it over. */
const STRENGTH = 0.55;
/** Lines on screen, generously. */
const ON_SCREEN = 50;

/** What the plugin is handed: a state, and the lines on screen around the caret. */
function screenAround(state) {
  const doc = state.doc;
  const line = doc.lineAt(state.selection.main.head).number;
  const half = ON_SCREEN / 2;
  const from = doc.line(Math.max(1, line - half)).from;
  const to = doc.line(Math.min(doc.lines, line + half - 1)).to;
  return { state, visibleRanges: [{ from, to }], dom: null };
}

/** Tally what is read out of a document's frame list, until `stop()`. */
const framesCounted = (doc) => countedIn(scanDoc(doc), "frames");

/** The definition, the long way: every `[` frame asked whether it holds the place. */
function nestingTheLongWay(text, pos) {
  const tags = scan(text).frames.filter((f) => text[f.open] === "[");
  const holding = (at) => tags.filter((f) => f.open < at && at <= f.close);
  const lineOf = (at) => text.slice(0, Math.max(0, Math.min(at, text.length))).split("\n").length;
  const starts = [0];
  for (let i = 0; i < text.length; i += 1) if (text[i] === "\n") starts.push(i + 1);
  const around = holding(pos);
  const inner = around[around.length - 1];
  return {
    caret: inner ? { from: lineOf(inner.open), to: lineOf(inner.close) } : null,
    caretDepth: around.length,
    depths: starts.map((from) => holding(from).length),
  };
}

/** The same shape, asked the short way. */
function nestingAsAsked(state, pos) {
  const n = nestingAt(state, pos);
  const depths = [];
  for (let line = 1; line <= state.doc.lines; line += 1) depths.push(n.depthAtLine(line));
  return { caret: n.caret, caretDepth: n.caretDepth, depths };
}

export function run() {
  // ------------------------------------------------ the counters count
  {
    const doc = EditorState.create({ doc: "#הערה[א]\nב" }).doc;
    const m = meter();
    doc.toString();
    m.stop();
    check("the meter sees a document copied out", m.tally.chars, doc.length);

    const seen = { reads: 0 };
    counting(["א", "ב", "ג"], seen).filter(() => true);
    check("and a list walked once is read once", seen.reads, 3);
  }

  const inNote = SEFER_810.indexOf("עיין שם באריכות", SEFER_810.length >> 1) + 8;
  ok("the fixture has a footnote to stand in", inNote > SEFER_810.length >> 1);
  const standingAt = (at) => EditorState.create({ doc: SEFER_810, selection: { anchor: at } });

  // ------------------------------------------------ a caret move
  //
  // The document is already scanned, as it is in the editor by the time a caret
  // moves in it, and already drawn once.
  {
    let state = standingAt(inNote);
    scanDoc(state.doc);
    const frames = framesCounted(state.doc);
    const m = meter();
    let drawn;
    try {
      check("the caret stands one tag deep", nestingAt(state, inNote).caretDepth, 1);
      drawn = tagDimDecorations(screenAround(state), STRENGTH);
      const first = { chars: m.tally.chars, reads: frames.seen.reads };
      check("and every other line on screen is dimmed", drawn.size, ON_SCREEN - 1);
      check("the first draw copies none of a document already scanned", first.chars, 0);
      atMost("and reads the scan's frames at most twice over", first.reads / frames.length, 2, "passes");

      const moves = 20;
      const lookedUp = m.tally.lookups;
      for (let i = 0; i < moves; i += 1) {
        state = state.update({ selection: { anchor: inNote + (i % 2) } }).state;
        drawn = tagDimDecorations(screenAround(state), STRENGTH);
      }
      check("a caret move copies none of the document", m.tally.chars - first.chars, 0);
      check("and reads none of the scan's frames", frames.seen.reads - first.reads, 0);
      check("and it still dims", drawn.size, ON_SCREEN - 1);
      // The lines on screen are looked up to be drawn, and so is this file's
      // own `screenAround`; what is held is that the number follows the screen
      // and not the document's 18,144 lines.
      const perMove = (m.tally.lookups - lookedUp) / moves;
      atMost("and looks up a few lines per line on screen", perMove / ON_SCREEN, 4, "lookups a line");
    } finally {
      m.stop();
      frames.stop();
    }
  }

  // ------------------------------------------------ a keystroke
  //
  // A keystroke makes a new document, and one copy of it is owed: the string the
  // scan is made from, which every consumer shares. Whoever asks first pays it.
  for (const first of ["the scan", "the dimming"]) {
    let state = standingAt(inNote);
    scanDoc(state.doc);
    state = state.update({ changes: { from: inNote, insert: "א" }, selection: { anchor: inNote + 1 } }).state;
    const m = meter();
    try {
      if (first === "the scan") scanDoc(state.doc);
      tagDimDecorations(screenAround(state), STRENGTH);
      scanDoc(state.doc);
    } finally {
      m.stop();
    }
    check(`a keystroke copies the document once, when ${first} asks first`, m.tally.chars, state.doc.length);
  }

  {
    // A keystroke carries the tag index: the tags before the stretch are kept,
    // the stretch's are read from the new scan and the tail moves as pieces.
    // Counted: the whole index is not built from every frame again (that was
    // one materialization of the frame list and two array passes a keystroke).
    let state = standingAt(inNote);
    scanDoc(state.doc);
    tagDimDecorations(screenAround(state), STRENGTH);
    const built = wholeTagCount();
    state = state.update({ changes: { from: inNote, insert: "ב" }, selection: { anchor: inNote + 1 } }).state;
    tagDimDecorations(screenAround(state), STRENGTH);
    check("a keystroke does not rebuild the tag index from every frame", wholeTagCount() - built, 0);
    const carried = nestingAt(state, inNote + 1);
    const lines = [];
    for (let n = Math.max(1, carried.caret.from - 2); n <= Math.min(state.doc.lines, carried.caret.to + 2); n++) lines.push(n);
    const wantLines = lines.map((n) => carried.depthAtLine(n));
    clearScanCache();
    const fresh = nestingAt(state, inNote + 1);
    check("and the carried nesting is the one built from nothing", [carried.caret, carried.caretDepth, wantLines], [fresh.caret, fresh.caretDepth, lines.map((n) => fresh.depthAtLine(n))]);
  }

  // A chain of random edits: after each, the nesting the carried tag index
  // answers is the one a scan built from nothing answers.
  {
    let wrong = null;
    for (let seed = 1; seed <= 2 && !wrong; seed += 1) {
      let s = seed >>> 0;
      const next = () => {
        s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
        return s >>> 8;
      };
      const base = sefer(12);
      let state = EditorState.create({
        doc: base,
        selection: { anchor: base.length >> 1 },
        extensions: [narrowing, proseMode],
      });
      const pieces = ["א", "מילה ", "\n\n", "#הדגשה[מודגש]", "#הערה[עיין שם]", "#הערה[חיצונית #הערה[פנימית] עוד]", " # הערה\n"];
      for (let step = 0; step < 20 && !wrong; step += 1) {
        const len = state.doc.length;
        const from = next() % len;
        const cut = next() % 3 === 0 ? Math.min(len - from, next() % 4) : 0;
        const insert = next() % 4 === 0 ? "" : pieces[next() % pieces.length];
        const at = Math.min(from + insert.length, len - cut + insert.length);
        state = state.update({ changes: { from, to: from + cut, insert }, selection: { anchor: at } }).state;
        const after = state.doc.length;
        const places = [at, 0, after >> 2, after >> 1, (after * 3) >> 2];
        const asked = [];
        for (const pos of places) {
          const n = nestingAt(state, pos);
          asked.push([n.caret, n.caretDepth, n.depthAtLine(Math.max(1, state.doc.lineAt(pos).number))]);
        }
        clearScanCache();
        const fresh = [];
        for (const pos of places) {
          const n = nestingAt(state, pos);
          fresh.push([n.caret, n.caretDepth, n.depthAtLine(Math.max(1, state.doc.lineAt(pos).number))]);
        }
        if (JSON.stringify(asked) !== JSON.stringify(fresh)) wrong = { seed, step, asked, fresh };
      }
    }
    check("the carried tag nesting answers the same after random edits as a fresh build", wrong, null);
  }

  // ------------------------------------------------ what the counts cannot see
  //
  // A different text every round for the scan, because a scan is remembered by
  // its text. An honest hundred moves are a fifth of one scan; walking the
  // brackets once per line on screen made them twenty.
  {
    let state = standingAt(inNote);
    scanDoc(state.doc);
    tagDimDecorations(screenAround(state), STRENGTH);
    const oneScan = quickest(() => scanFromScratch(SEFER_810));
    const hundredMoves = quickest(() => {
      for (let i = 0; i < 100; i += 1) {
        state = state.update({ selection: { anchor: inNote + (i % 2) } }).state;
        tagDimDecorations(screenAround(state), STRENGTH);
      }
    });
    withinScans("a hundred caret moves inside a footnote cost less than one scan of the sefer", hundredMoves, oneScan, 1);
  }

  // ------------------------------------------------ and the nesting is the nesting
  {
    const next = stream(85);
    let wrong = null;
    let asked = 0;
    const met = { deep: 0, unclosed: 0, statements: 0 };
    for (let d = 0; d < 300; d += 1) {
      const text = soup(next, 8 + Math.floor(next() * 40));
      const s = scan(text);
      if (s.frames.some((f) => f.close === text.length && text[f.open] === "[")) met.unclosed += 1;
      if (s.frames.some((f) => text[f.open] === "#")) met.statements += 1;
      const state = EditorState.create({ doc: text });
      for (let pos = 0; pos <= text.length; pos += 1) {
        const got = nestingAsAsked(state, pos);
        const want = nestingTheLongWay(text, pos);
        asked += 1;
        if (want.caretDepth >= 3) met.deep += 1;
        if (!wrong && JSON.stringify(got) !== JSON.stringify(want)) wrong = { text, pos, got, want };
      }
    }
    check(
      "the soup held deep nesting, unclosed tags and statements",
      { deep: met.deep > 100, unclosed: met.unclosed > 30, statements: met.statements > 30 },
      { deep: true, unclosed: true, statements: true },
    );
    ok("thousands of places were asked about", asked > 5000);
    check("and each one's nesting is the definition's", wrong, null);
  }
}
