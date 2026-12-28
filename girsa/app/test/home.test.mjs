import { readFileSync } from "node:fs";
import { check } from "./harness.mjs";
import { HOME_EXAMPLES, HOME_LOOP, homeLearning, homeRecent, parashaCard } from "../.tmp-test/home.mjs";

const card = (slug) => ({ slug, he_title: slug, en_title: slug });

export function run() {
  const cards = [card("a"), card("b"), card("a"), card("c"), card("d"), card("e"), card("f")];
  check("recent seforim keep the newest order and each sefer once", homeRecent(cards).map((c) => c.slug), [
    "a",
    "b",
    "c",
    "d",
    "e",
  ]);
  check("the home row caps how many cards it draws", homeRecent(cards, 2).map((c) => c.slug), ["a", "b"]);
  check("no recents is an empty row", homeRecent([]), []);
  check("a zero cap draws nothing", homeRecent(cards, 0), []);

  const luach = {
    today: [{ key: "daf-yomi" }, { key: "mishnah-yomis" }, { key: "third" }, { key: "fourth" }],
  };
  check("home shows today's tracks, capped", homeLearning(luach).map((l) => l.key), [
    "daf-yomi",
    "mishnah-yomis",
    "third",
  ]);
  check("no luach is no tracks, not an invented calendar", homeLearning(null), []);

  // B8: the first-run screen teaches the same loop the home surface does.
  check("the five-minute loop is the same three steps everywhere", [...HOME_LOOP], [
    "homeStepSearch",
    "homeStepRashi",
    "homeStepKsav",
  ]);
  const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
  const none = main.slice(main.indexOf("function noCorpus()"), main.indexOf("function noCorpus()") + 2600);
  check("the first-run screen teaches the loop, not only the command", none.includes("HOME_LOOP"), true);

  check("the home surface offers three one-click searches", HOME_EXAMPLES.length, 3);
  check(
    "each example is wired to the search panel",
    main.includes("for (const example of HOME_EXAMPLES)") && main.includes("find.showPhrase(openFound, phrase)"),
    true,
  );

  // H4: the weekly parasha card says the sidra's names and the Shabbat it is
  // read on, in the interface's language, and never invents a card.
  const weekly = {
    civil: { year: 2025, month: 4, day: 26 },
    hebrew: "כ״ח ניסן תשפ״ה",
    weekday: "שבת קודש",
    parts: [
      { said: "אחרי מות", en: "Achrei Mot", reference: "girsa:leviticus/16:1", here: true },
      { said: "קדושים", en: "Kedoshim", reference: "girsa:leviticus/19:1", here: true },
    ],
  };
  const he = parashaCard(weekly, "hebrew");
  check("the parasha card names a joined reading in Hebrew", he.names, "אחרי מות · קדושים");
  check("and dates it by the Hebrew date", he.date, "כ״ח ניסן תשפ״ה");
  check("opens the first verse of the first of the pair", he.first.reference, "girsa:leviticus/16:1");
  const en = parashaCard(weekly, "english");
  check("the same card in English names the English names", en.names, "Achrei Mot · Kedoshim");
  check("and dates it in the civil year", en.date, "2025/4/26");
  check("no weekly is no card, not an invented parasha", parashaCard(null, "hebrew"), null);
  check("a weekly with no parts is no card either", parashaCard({ ...weekly, parts: [] }, "hebrew"), null);
}
