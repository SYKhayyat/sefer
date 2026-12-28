// Turning a page's OCR word boxes into the plain text a reader can copy.
//
// The boxes are in reading order from the engine; the only layout fact the text
// still needs is where one line ends, which their vertical position carries.
// A line break is decided by the top edge moving more than a small fraction of
// the page — enough to survive the tiny skew between boxes on one line, small
// enough to catch the gap between lines.

import type { PageSuspect, WordBox } from "./api.ts";

/** Vertical drift, as a fraction of the page, that still belongs to one line. */
export const LINE_GAP = 0.012;

/** The words of one page, one line per line, spaces between words. */
export function pageText(words: readonly WordBox[]): string {
  let out = "";
  let top: number | null = null;
  for (const word of words) {
    const text = word.text.trim();
    if (!text) continue;
    if (out !== "") {
      out += top !== null && Math.abs(word.top - top) <= LINE_GAP ? " " : "\n";
    }
    out += text;
    top = word.top;
  }
  return out.trim();
}

/** The queue's candidates still waiting on one word of the page. A decided row
 * is the reader's answer and is not offered again. */
export function pendingSuspects(candidates: readonly PageSuspect[], word: number): PageSuspect[] {
  return candidates.filter((one) => one.word === word && one.decided === null);
}

/** A rectangle on the page, in the same fractions of the page as a word box. */
export interface Region {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

/** The OCR words that fall inside a rectangle, in the engine's reading order.
 *
 * A word belongs to the region when its box overlaps it at all: a reader
 * dragging around a line clips the edge of a letter, not a word. */
export function wordsInRegion<T extends Region>(
  words: readonly T[],
  rect: Region,
): T[] {
  return words.filter(
    (word) =>
      word.right > rect.left &&
      word.left < rect.right &&
      word.bottom > rect.top &&
      word.top < rect.bottom,
  );
}

/** The part of a page's OCR words that falls inside a rectangle, as page text.
 *
 * The words stay in the engine's reading order and use the same line grouping
 * as the whole page, so a region reads the same way the page does. */
export function regionText(words: readonly WordBox[], rect: Region): string {
  return pageText(wordsInRegion(words, rect));
}
