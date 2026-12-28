// "All notes selected" in a notes list (#152).
//
// Each row of the list is an editor of its own, and no DOM selection spans
// editors, so selecting every note is a state of the list. This is where the
// code that acts on a selection (the insertion path) finds it, without
// importing the renderer.

export interface AllNotes {
  /**
   * Wrap every note in a command spelled with its caret marker (`#bold[|]`),
   * or take the wrapping off when every note already has it. False when the
   * snippet is not a plain wrapper.
   */
  format(spelled: string): boolean;
  /** Stop having all notes selected. */
  clear(): void;
}

let current: AllNotes | null = null;

export const allNotesSelected = (): AllNotes | null => current;

export function setAllNotes(next: AllNotes | null): void {
  current = next;
}

/** The two halves of a command that wraps one body, or null. */
export function wrapParts(spelled: string): { open: string; close: string } | null {
  const m = /^(#[^\s[\]()|#]+(?:\([^()|]*\))?\[)\|\]$/u.exec(spelled);
  return m ? { open: m[1], close: "]" } : null;
}

/** Whether `body` is exactly one `open … close` call around its whole text. */
export function isWrapped(body: string, open: string, close: string): boolean {
  if (body.length < open.length + close.length || !body.startsWith(open) || !body.endsWith(close)) return false;
  // The bracket that `open` ends with must be the one `close` closes:
  // `#b[x] y #b[z]` starts and ends right and is two calls.
  let depth = 1;
  for (let i = open.length; i < body.length; i++) {
    if (body[i] === "\\") i++;
    else if (body[i] === "[") depth++;
    else if (body[i] === "]" && --depth === 0) return i === body.length - close.length;
  }
  return false;
}
