// What the writer's input rules offer to code that must not import them.
//
// `writerinput.ts` reads the drawn view, so it sits above `ksav-lang.ts`, which
// in turn reaches `insertion.ts`. This module imports nothing of the app's, so
// the insertion path can ask the editor for those rules without closing a loop.

import { Facet } from "@codemirror/state";
import type { EditorState, TransactionSpec } from "@codemirror/state";

export interface WriterRules {
  /** The formatting switch a snippet asks for, or null when it is not one. */
  switchOf(snippet: string): string | null;
  /** Turn that switch over at the selection. */
  toggle(state: EditorState, name: string): TransactionSpec | null;
}

/** Present exactly where the writer's input rules apply. */
export const writerRules = Facet.define<WriterRules, WriterRules | null>({ combine: (v) => v[0] ?? null });
