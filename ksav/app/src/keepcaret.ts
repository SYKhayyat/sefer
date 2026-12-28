// The caret stays in view when the editor box changes size.
//
// A resize is not a move of the caret but it moves the text under it: every
// line reflows, and the scroller keeps its old pixel offset. On a long document
// the caret that was near the bottom of the viewport ends up hundreds of pixels
// below it, and the next keystroke goes off screen. The same reflow happens
// when a pane opens beside the body; `panehost.ts` handles that rebuild because
// its views are new, while this follows the living view across a window
// resize.
//
// Only when the caret was *in* view before the size changed: a reader who
// scrolled away from the caret to look at something else must not be yanked
// back by resizing the window.

import { EditorView } from "@codemirror/view";
import type { ViewUpdate } from "@codemirror/view";

/** Is the caret's rectangle within the visible part of the editor scroller? */
export function caretInView(view: EditorView): boolean {
  // Unit tests hand `runtime.setView` a view object with no DOM behind it.
  if (typeof view.coordsAtPos !== "function" || !view.scrollDOM?.getBoundingClientRect) return false;
  const co = view.coordsAtPos(view.state.selection.main.head);
  if (!co) return false;
  const r = view.scrollDOM.getBoundingClientRect();
  return co.bottom > r.top + 1 && co.top < r.bottom - 1;
}

const watched = new WeakSet<EditorView>();
const wasVisible = new WeakMap<EditorView, boolean>();

/**
 * Read where the caret is at the next measure. Layout may not be read while
 * CodeMirror is applying an update, which is when the listener below runs.
 */
function remember(view: EditorView): void {
  view.requestMeasure?.({
    key: wasVisible,
    read: (v) => wasVisible.set(v, caretInView(v)),
  });
}

/** Remember whether this view's caret is in sight, so a resize can tell what moved. */
export function trackCaretInView(view: EditorView): void {
  if (!view || typeof view.coordsAtPos !== "function" || !view.scrollDOM?.addEventListener) return;
  remember(view);
  if (watched.has(view)) return;
  watched.add(view);
  view.scrollDOM.addEventListener(
    "scroll",
    () => {
      wasVisible.set(view, caretInView(view));
    },
    { passive: true },
  );
}

/** Follow the focused view across window resizes. */
export function installKeepCaretOnResize(currentView: () => EditorView | undefined): void {
  window.addEventListener("resize", () => {
    const view = currentView();
    if (!view) return;
    const now = caretInView(view);
    if (wasVisible.get(view) && !now) {
      view.dispatch({ effects: EditorView.scrollIntoView(view.state.selection.main.head) });
    }
    wasVisible.set(view, caretInView(view));
  });
}

/** A view update keeps the remembered answer current after a selection move. */
export const trackCaret = EditorView.updateListener.of((u: ViewUpdate) => {
  if (u.selectionSet || u.docChanged) trackCaretInView(u.view);
});
