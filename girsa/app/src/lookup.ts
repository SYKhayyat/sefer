// G8: turn a selection into a dictionary lookup, or nothing when there is
// nothing selected.
//
// The selection menu carries the two lookups the shelf's dictionaries answer —
// the Aramaic–Hebrew dictionary and rashei tevot. This module is the one
// decision they share, kept out of the DOM so it can be checked without a
// webview: what the reader highlighted, trimmed, and nothing at all when the
// highlight is empty or only whitespace.

import type { DictionaryKind } from "./api.ts";

/** One lookup the selection menu offers: which dictionary, and the word. */
export interface LookupRequest {
  kind: DictionaryKind;
  word: string;
}

/** The highlighted words as a lookup, or null when there is nothing to ask. */
export function lookupRequest(
  kind: DictionaryKind,
  selected: string | null | undefined,
): LookupRequest | null {
  const word = (selected ?? "").trim();
  if (!word) return null;
  return { kind, word };
}
