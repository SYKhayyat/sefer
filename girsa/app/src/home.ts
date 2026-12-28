// What the home surface picks out of the data the window already has (B1).
//
// The surface itself is DOM in `main.ts`; the two choices worth holding still
// are which recent seforim to show and which daily learning rows exist.

import type { Card, Limud, Luach, Weekly } from "./api.ts";

/** Recent seforim, once each, newest first, capped for the home cards. */
export function homeRecent(cards: readonly Card[], limit = 5): Card[] {
  const seen = new Set<string>();
  const out: Card[] = [];
  for (const card of cards) {
    if (seen.has(card.slug)) continue;
    seen.add(card.slug);
    if (out.length >= Math.max(0, limit)) break;
    out.push(card);
  }
  return out;
}

/** The five-minute loop, in the order it is taught on the home and first-run
 * surfaces (B1, B8). */
export const HOME_LOOP = ["homeStepSearch", "homeStepRashi", "homeStepKsav"] as const;

/** Three searches a first-time reader can run with one click (B1). They are
 * words from the text, not titles, which is the loop's first step. */
export const HOME_EXAMPLES = ["homeExampleShema", "homeExampleSafek", "homeExampleBracha"] as const;

/** Today's tracks from the luach, without inventing any when it has none. */
export function homeLearning(luach: Luach | null): Limud[] {
  return luach ? luach.today.slice(0, 3) : [];
}

/** How the weekly parasha card says its names and its date (H4). */
export function parashaCard(
  weekly: Weekly | null,
  language: string,
): { names: string; date: string; first: Weekly["parts"][number] } | null {
  if (!weekly || weekly.parts.length === 0) return null;
  const first = weekly.parts[0];
  if (!first) return null;
  const names = weekly.parts
    .map((part) => (language === "hebrew" ? part.said : part.en))
    .join(" · ");
  const date =
    language === "hebrew"
      ? weekly.hebrew
      : `${weekly.civil.year}/${weekly.civil.month}/${weekly.civil.day}`;
  return { names, date, first };
}
