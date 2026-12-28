import { check } from "./harness.mjs";
import { pageText, pendingSuspects, regionText, wordsInRegion } from "../.tmp-test/scantext.mjs";

const box = (text, top, left = 0) => ({
  text,
  top,
  bottom: top + 0.02,
  left,
  right: left + 0.1,
  confidence: 1,
});

export function run() {
  check("one line joins its words with spaces", pageText([box("ברכות", 0.1), box("כג", 0.101)]), "ברכות כג");
  check("a new line starts where the boxes drop", pageText([box("ברכות", 0.1), box("כג", 0.2)]), "ברכות\nכג");
  check("empty words and empty pages produce no stray spaces", pageText([box("", 0.1), box("  ", 0.1)]), "");
  check("an unread page has no text", pageText([]), "");
  check(
    "a small skew on one line is still one line",
    pageText([box("א", 0.1), box("ב", 0.108), box("ג", 0.103)]),
    "א ב ג",
  );
  const words = [
    { ...box("ברכות", 0.1, 0.1), right: 0.3, bottom: 0.14 },
    { ...box("כג", 0.1, 0.4), right: 0.52, bottom: 0.14 },
    { ...box("עמוד", 0.3, 0.1), right: 0.3, bottom: 0.34 },
  ];
  check(
    "a region keeps only the words its rectangle touches",
    regionText(words, { left: 0.05, top: 0.08, right: 0.35, bottom: 0.16 }),
    "ברכות",
  );
  check(
    "a region spanning a line break reads as two lines",
    regionText(words, { left: 0, top: 0, right: 1, bottom: 1 }),
    "ברכות כג\nעמוד",
  );
  check("an empty rectangle in empty space has no text", regionText(words, { left: 0.6, top: 0.1, right: 0.9, bottom: 0.2 }), "");
  const touched = wordsInRegion(words, { left: 0.05, top: 0.08, right: 0.35, bottom: 0.16 });
  check(
    "a region's words are the boxes it touches, in reading order (C9 correct)",
    touched.map((w) => w.text),
    ["ברכות"],
  );
  check(
    "every word of a full-page region is inside it, in order",
    wordsInRegion(words, { left: 0, top: 0, right: 1, bottom: 1 }).map((w) => w.text),
    ["ברכות", "כג", "עמוד"],
  );
  const rows = [
    { id: "a", word: 1, decided: null },
    { id: "b", word: 1, decided: "dismissed" },
    { id: "c", word: 2, decided: null },
    { id: "d", word: null, decided: null },
  ];
  check(
    "only the waiting candidates on the clicked word can be cleared (I2)",
    pendingSuspects(rows, 1).map((row) => row.id),
    ["a"],
  );
}
