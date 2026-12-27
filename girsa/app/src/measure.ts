// What the shiurim converter says, in the window's own words (G7).
//
// The arithmetic and the two published anchors are `girsa_app::measure` — this
// module is the mapping only: no DOM, so the panel's reading of an answer can
// be checked without a webview, the same way `lexicon.ts` keeps its sentences
// apart from the panel that draws them.
//
// Two readings, always. The converter never chooses a posek for the reader, so
// neither does the panel: every conversion is shown under both names, with the
// source each rests on and the caveat the answer carries.

import type { MeasureAnswer } from "./api.ts";

/** One reading as the panel draws it: whose, what it came to, and its source. */
export interface MeasureLine {
  /** `R. Chaim Naeh` or `Chazon Ish`. */
  called: string;
  /** The converted amounts, each in the unit's own Hebrew name. */
  text: string;
  /** The published source the anchors come from. */
  source: string;
}

/** What the panel says for one answer. */
export interface MeasureSaid {
  lines: MeasureLine[];
  /** Published conversions, not a pesak — the answer's own sentence. */
  caveat: string;
}

/** An amount as a reader reads it: at most four decimal places, no trailing
 * zeros — `48`, `86.4`, `8.2944`, never `48.0000`. */
export function formatAmount(amount: number): string {
  if (!Number.isFinite(amount)) return "";
  const rounded = Math.round(amount * 10_000) / 10_000;
  return String(rounded);
}

/** Say one conversion under both readings. */
export function measureSaid(answer: MeasureAnswer): MeasureSaid {
  return {
    caveat: answer.caveat,
    lines: answer.readings.map((reading) => ({
      called: reading.called,
      text: reading.converted
        .map((row) => `${formatAmount(row.amount)} ${row.hebrew}`)
        .join(" · "),
      source: reading.source,
    })),
  };
}
