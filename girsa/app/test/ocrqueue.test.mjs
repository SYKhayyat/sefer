// The OCR queue's arithmetic (G9): which scan is next, how far all of them have
// got, and the pages-per-minute rate. These are the three numbers the panel
// prints; the runner that produces them is driven by pdf.js and the shell.

import { check } from "./harness.mjs";
import { nextToRead, pagesPerMinute, queueTotals } from "../.tmp-test/ocrqueue.mjs";

export function run() {
  check("no pages finished means no rate yet", pagesPerMinute(0, 60_000), null);
  check("no elapsed time means no rate", pagesPerMinute(3, 0), null);
  check("negative time is not a rate", pagesPerMinute(3, -1000), null);
  check("a page a minute is one", pagesPerMinute(1, 60_000), 1);
  check("four pages in half a minute is eight a minute", pagesPerMinute(4, 30_000), 8);

  const rows = [
    { slug: "a", title: "A", pages: 10, read: 10, next: null },
    { slug: "b", title: "B", pages: 10, read: 4, next: 5 },
    { slug: "c", title: "C", pages: 20, read: 0, next: 1 },
  ];
  check("the next scan is the first one with a page left", nextToRead(rows)?.slug, "b");
  check(
    "a finished shelf has no next scan",
    nextToRead([rows[0]]),
    null,
  );
  check(
    "the totals count every scan's pages",
    queueTotals(rows),
    { read: 14, pages: 40, percent: 35 },
  );
  check("an empty queue is not a division by zero", queueTotals([]), {
    read: 0,
    pages: 0,
    percent: 0,
  });
}
