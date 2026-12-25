// What a dictionary lookup says, in the window's own words (#22 items 1–2).
//
// # Four answers, and only one of them is about the word
//
// `girsa_corpus::dictionary::Answer` carries four states: *no file on this
// shelf*, *the file was refused*, *the file says nothing under this word* and
// *the file says this*. A panel that drew the last as an empty list and the
// other three as nothing would tell a reader *no such word* about a shelf that
// has no dictionary at all. So each state keeps its own sentence, and the
// senses keep the source and edition they came from.
//
// This module is the mapping only: no DOM, so the four sentences are checked
// without a webview, the same way `navbox.ts` keeps its intent function apart.

import type { DictionaryAnswer } from "./api.ts";
import { fill, say } from "./say.ts";

/** One sense as the panel draws it: the words, and where they came from. */
export interface LexiconLine {
  headword: string;
  meaning: string;
  source: string;
}

/** What the panel says: one sentence, and the senses when there are any. */
export interface LexiconSaid {
  said: string;
  entries: LexiconLine[];
}

/** Say one answer. Every state has its own words; none is an empty meaning. */
export function lexiconSaid(answer: DictionaryAnswer): LexiconSaid {
  switch (answer.state) {
    case "told":
      return {
        said: fill("dictionaryTold", {
          count: answer.entries.length,
          version: answer.version,
        }),
        entries: answer.entries.map((entry) => ({
          headword: entry.headword,
          meaning: entry.meaning,
          source: entry.source,
        })),
      };
    case "silent":
      return {
        said: fill("dictionarySilent", {
          version: answer.version,
          headwords: answer.headwords,
          entries: answer.entries,
        }),
        entries: [],
      };
    case "unread":
      return { said: fill("dictionaryUnread", { why: answer.why }), entries: [] };
    case "no_file":
      return { said: say("dictionaryNoFile"), entries: [] };
  }
}
