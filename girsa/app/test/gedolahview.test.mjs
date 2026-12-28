// The chooser: which shelf a tick list starts on, what is ticked, and that a
// tick changes one box rather than the whole set.
//
// Issue #44. Rust decides the list (`girsa_app::gedolah::available`), the
// shelves the sefer stands on and every kept profile (`kept_profiles`). What is
// left for the window is three small things a reader can see being wrong:
//
//  1. the chooser starts on a shelf that keeps something, where there is one —
//     a reader who came to change a kept set lands on it, not on the sefer's
//     own empty shelf above it;
//  2. a tick on a class the shelf keeps already comes up ticked;
//  3. ticking one box does not lose the others.

import { check, ok } from "./harness.mjs";
import { groupTick, grouped, keptKeys, profileNames, rows, startShelf, toggled } from "../.tmp-test/gedolahview.mjs";
import { speakInterface } from "../.tmp-test/say.mjs";

const shelf = (key, title, kept = false) => ({ key, title, kept });
const one = (name, en_name = null, group = "mefarshim") => ({
  class: name,
  name,
  en_name,
  works: [name],
  group,
});
const kept = (cls, name, en_name = null) => ({ class: cls, name, en_name });

/** Berakhot, on a shelf that keeps Rashi and Tosafot, with the Ran chosen for
 * the masechta below it. */
const PROFILES = [
  {
    key: "Talmud/Bavli",
    title: "בבלי",
    classes: [kept("רשי", "רש\"י", "Rashi"), kept("תוספות", "תוספות", "Tosafot")],
  },
];

const VIEW = {
  base: "bavli/berakhot",
  shelves: [
    shelf("Talmud/Bavli/Berakhot", "ברכות"),
    shelf("Talmud/Bavli", "בבלי", true),
    shelf("Talmud", "תלמוד"),
  ],
  classes: [one("רשי", "Rashi"), one("תוספות", "Tosafot"), one("יהונתן אייבשיץ")],
};

export function run() {
  speakInterface("hebrew");

  // ------------------------------------------------------- which shelf, first
  check(
    "the chooser starts on the shelf that keeps something, not on the sefer's own",
    startShelf(VIEW, PROFILES),
    "Talmud/Bavli",
  );
  const tanakh = { key: "Tanakh", title: "תנ״ך", classes: [kept("רשי", "רש\"י")] };
  check(
    "a shelf this sefer does not stand on is never where it starts",
    startShelf(VIEW, [tanakh, ...PROFILES]),
    "Talmud/Bavli",
  );
  check(
    "and with only that one kept, it starts on the sefer's own",
    startShelf(VIEW, [tanakh]),
    "Talmud/Bavli/Berakhot",
  );
  check(
    "the nearest shelf that keeps something wins over one above it",
    startShelf(VIEW, [{ ...tanakh, key: "Talmud" }, ...PROFILES]),
    "Talmud/Bavli",
  );
  check(
    "with nothing kept it starts on the sefer's own shelf",
    startShelf(VIEW, []),
    "Talmud/Bavli/Berakhot",
  );
  check(
    "and with no shelf above the sefer there is no shelf to start on",
    startShelf({ ...VIEW, shelves: [] }, []),
    null,
  );

  // ----------------------------------------------------------------- what is ticked
  check(
    "a shelf that keeps two shows both ticked",
    keptKeys(PROFILES, "Talmud/Bavli"),
    ["רשי", "תוספות"],
  );
  check("a shelf that keeps nothing shows nothing ticked", keptKeys(PROFILES, "Talmud"), []);
  check("a shelf that has gone keeps nothing", keptKeys(PROFILES, "gone"), []);

  const ran = { ...PROFILES[0], classes: [...PROFILES[0].classes, kept("ר\"ן", "ר\"ן")] };
  check(
    "a kept class with nothing on this sefer still has a box, after the ones that do",
    rows(VIEW, [ran], "Talmud/Bavli").map((row) => [row.class, row.here]),
    [["רשי", true], ["תוספות", true], ["יהונתן אייבשיץ", true], ["ר\"ן", false]],
  );
  check("a shelf that keeps nothing adds no box", rows(VIEW, [ran], "Talmud").length, 3);

  // --------------------------------------------------------------- the headings
  const mixed = {
    ...VIEW,
    classes: [one("רשי"), one("אונקלוס", "Onkelos", "targum"), one("תוספות")],
  };
  check(
    "targum is listed first, the rest keep their order, and empty headings are left out",
    grouped(rows(mixed, [ran], "Talmud/Bavli")).map((g) => [g.group, g.rows.map((r) => r.class)]),
    [
      ["targum", ["אונקלוס"]],
      ["mefarshim", ["רשי", "תוספות"]],
      ["absent", ["ר\"ן"]],
    ],
  );
  check("a heading with every row ticked", groupTick(["a", "b"], ["a", "b"]), "all");
  check("with some", groupTick(["a"], ["a", "b"]), "some");
  check("with none", groupTick(["c"], ["a", "b"]), "none");

  // ----------------------------------------------------------------- one box
  check("ticking a third adds it", toggled(["רשי"], "תוספות", true), ["רשי", "תוספות"]);
  check("unticking one leaves the other", toggled(["רשי", "תוספות"], "רשי", false), ["תוספות"]);
  check(
    "ticking one already ticked does not double it",
    toggled(["רשי", "תוספות"], "רשי", true),
    ["רשי", "תוספות"],
  );
  check("unticking the only one leaves nothing", toggled(["רשי"], "רשי", false), []);

  // ------------------------------------------------------------------ the names
  check(
    "a kept class is named in Hebrew in a Hebrew window",
    profileNames(PROFILES[0].classes),
    ["רש\"י", "תוספות"],
  );
  ok(
    "and a class the catalogue names only in Hebrew is not left blank",
    profileNames([kept("יהונתן אייבשיץ", "יהונתן אייבשיץ")]).every((name) => name.trim().length > 0),
  );
}
