import { readFileSync } from "node:fs";
import { check } from "./harness.mjs";
import { HOME_LOOP, homeLearning, homeRecent } from "../.tmp-test/home.mjs";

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
}
