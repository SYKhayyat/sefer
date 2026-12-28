// What the font and size boxes do at a bare caret.
//
// They used to always insert an empty `#…[…|…]` at the caret, even in the
// middle of a word. There is one sensible reading of a style chosen while the
// caret touches a word: set that whole word. Everywhere else — an empty line,
// between two spaces — the empty command stays, so the next thing typed is in
// the chosen style; if the writer moves away without typing, the empty command
// is removed rather than left behind.
//
// The rules here are pure where they can be: a range, a value, a pending empty
// command. The ribbon only wires them to the two controls.

import { EditorView } from "@codemirror/view";
import { Transaction, type Extension } from "@codemirror/state";
import type { Wrapper } from "./pressed";
import { pointsArg, quotedArg } from "./pressed";
import type { Scan } from "./spans";
import { bothSpellings } from "./engine.gen";

export interface WordRange {
  from: number;
  to: number;
}

/** A word's characters: the same set `spans.ts` uses for the word at an edit. */
const WORD_CHAR = /[\p{L}\p{M}\p{N}_-]/u;

const FONT_NAMES = bothSpellings("גופן_שונה");
const SIZE_NAMES = bothSpellings("גודל_גופן");

/**
 * The word the caret is inside or at the edge of, or null.
 *
 * At the edge means exactly that: a caret just before the first letter or just
 * after the last is touching that word. Between two spaces (or on an empty line)
 * it touches nothing.
 */
export function wordAt(text: string, pos: number): WordRange | null {
  let from = pos;
  while (from > 0 && WORD_CHAR.test(text[from - 1] ?? "")) from--;
  let to = pos;
  while (to < text.length && WORD_CHAR.test(text[to] ?? "")) to++;
  return from < to ? { from, to } : null;
}

/**
 * `wordAt`, but never inside markup that is not prose.
 *
 * A command's own name or argument list can consist of word characters —
 * `#גודל_גופן` is all Hebrew letters — and wrapping that in a font command
 * would corrupt source rather than style a word. Comments, raw blocks and
 * string literals are left alone for the same reason.
 */
export function styleWordAt(scan: Scan, pos: number): WordRange | null {
  const word = wordAt(scan.text, pos);
  if (!word) return null;
  for (const n of scan.nodes) {
    if (word.from >= n.from && word.to <= n.nameTo) return null;
    if (n.args && word.from >= n.args.from && word.to <= n.args.to) return null;
  }
  const quiet = [...scan.comments, ...scan.raws, ...scan.strings];
  if (quiet.some((r) => word.from >= r.from && word.to <= r.to)) return null;
  return word;
}

/** The font in force at the caret, as the font box reads it. */
export function fontValueAt(calls: readonly Wrapper[]): string {
  const w = calls.find((c) => FONT_NAMES.includes(c.name));
  return w ? quotedArg(w.args) ?? "" : "";
}

/** The point size in force at the caret, as the size box reads it. */
export function sizeValueAt(calls: readonly Wrapper[]): number | null {
  const w = calls.find((c) => SIZE_NAMES.includes(c.name));
  return w ? pointsArg(w.args) : null;
}

// -------------------------------------------------------- empty-style cleanup

interface PendingEmpty {
  from: number;
  to: number;
  text: string;
}

/**
 * One inserted empty style command per editor, waiting to be abandoned.
 *
 * Not a document field: it exists only between the insertion and the writer's
 * next gesture, and a reload or a different pane has nothing to remember.
 */
const pendingEmpty = new WeakMap<object, PendingEmpty>();

/** The pending empty command for this editor, if one is waiting to be abandoned. */
export function pendingEmptyStyle(view: object): PendingEmpty | null {
  const p = pendingEmpty.get(view);
  return p ? { ...p } : null;
}

/**
 * Remember the empty command `insertSnippet` just wrote at `from`.
 *
 * Called after the insertion has landed. The range is measured by the document
 * length change and checked to be an empty body ending at the caret, so a
 * writer who already typed inside it is not recorded as pending removal.
 */
export function rememberInsertedEmptyStyle(view: EditorView, from: number, beforeLength: number): void {
  const after = view.state.doc;
  const delta = after.length - beforeLength;
  if (delta <= 0) return;
  const to = from + delta;
  if (to > after.length || view.state.sliceDoc(to - 2, to) !== "[]") return;
  if (view.state.selection.main.empty && view.state.selection.main.head === to - 1) {
    pendingEmpty.set(view, { from, to, text: view.state.sliceDoc(from, to) });
  }
}

/**
 * Remove an empty style command the writer has moved away from.
 *
 * The insertion itself is left as it was, so typing straight after choosing a
 * style still types inside `#…[|]`. Only a command that is still empty and no
 * longer holds the caret is taken out. The deletion is queued out of the update
 * listener, because CodeMirror does not allow a listener to dispatch during the
 * update it is being told about.
 */
export function emptyStyleCleanup(): Extension {
  return EditorView.updateListener.of((u) => {
    const p = pendingEmpty.get(u.view);
    if (!p) return;
    if (u.docChanged) {
      const from = u.changes.mapPos(p.from, -1);
      const to = u.changes.mapPos(p.to, 1);
      if (u.state.sliceDoc(from, to) !== p.text) {
        pendingEmpty.delete(u.view);
        return;
      }
      p.from = from;
      p.to = to;
    }
    const sel = u.state.selection.main;
    if (sel.empty && sel.head === p.to - 1) return;
    pendingEmpty.delete(u.view);
    const { from, to, text } = p;
    const view = u.view;
    queueMicrotask(() => {
      if (view.state.sliceDoc(from, to) !== text) return;
      const now = view.state.selection.main;
      if (now.empty && now.head === to - 1) return;
      view.dispatch({
        changes: { from, to, insert: "" },
        annotations: Transaction.addToHistory.of(false),
      });
    });
  });
}
