// The one decision the links panel makes about its own rows.
//
// > *"all of it — i don't know what i'm looking at."* And: *"why are there
// > repeats. i just don't get it."*
//
// There were no repeats. On one se'if of Yoreh De'ah the Kaf HaChayim writes
// ס״ק א׳ through ס״ק ע״ח, so the panel drew seventy-eight rows carrying the same
// eight words and a different number — 280 rows from 61 seforim, and what
// repeated down the column was the **sefer's name**.
//
// What the panel decides is how to gather them, and it is the kind of thing
// that is wrong in a way nobody files: gather by title and two different
// seforim with one name merge; sort while gathering and the order the engine
// answered in is quietly replaced by an alphabet.

import { readFileSync } from "node:fs";

import { check, ok } from "./harness.mjs";
import {
  byClass,
  classSaid,
  drawnOpen,
  grouped,
  onlyClass,
  openAllOf,
  peekLines,
  pinSpan,
  placeSaid,
  provenance,
  whoCitesSaid,
  wordsOf,
} from "../.tmp-test/linksview.mjs";
import { trouble } from "../.tmp-test/trouble.mjs";
import { say } from "../.tmp-test/say.mjs";

/** A row, with only the fields the grouper reads. */
function link(work, title, said) {
  return { work, title, said, at: `${work}#1` };
}

export function run() {
  // --- gathered by sefer, in the order they arrived --------------------------
  const rows = [
    link("kaf-hachayim", "כף החיים", "ס\"ק א'"),
    link("kaf-hachayim", "כף החיים", "ס\"ק ב'"),
    link("shach", "ש\"ך", "ס\"ק א'"),
    link("kaf-hachayim", "כף החיים", "ס\"ק ג'"),
  ];
  const groups = grouped(rows);
  check("one line per sefer, not one per link", groups.length, 2);
  check("the first sefer is the first one that appeared", groups[0].work, "kaf-hachayim");
  check("a sefer's rows are gathered even when they are not adjacent", groups[0].links.length, 3);
  check("the order the engine answered in survives", groups[1].work, "shach");

  // --- by slug and not by title ---------------------------------------------
  //
  // Two seforim can be called one thing. `כף החיים` is a Sefaria title on more
  // than one work, and merging them would make the panel say one sefer says
  // something it does not.
  const twins = grouped([
    link("kaf-hachayim/yoreh-deah", "כף החיים", "ס\"ק א'"),
    link("kaf-hachayim/orach-chayim", "כף החיים", "ס\"ק א'"),
  ]);
  check("two seforim with one name stay two", twins.length, 2);

  // --- nothing in, nothing out -----------------------------------------------
  check("no links is no groups, not one empty one", grouped([]).length, 0);

  // --- every link survives ----------------------------------------------------
  //
  // The count under the sefer's name is what tells a reader the seventy-eight
  // rows are a run rather than a repetition, so it has to be all of them.
  const many = Array.from({ length: 78 }, (_, n) => link("kaf-hachayim", "כף החיים", `ס"ק ${n}`));
  const one = grouped([...many, link("shach", "ש\"ך", "ס\"ק א'")]);
  check("every row is in a group", one.reduce((n, g) => n + g.links.length, 0), 79);
  check("and the big one is the big one", one[0].links.length, 78);

  // --- what the panel asks for as it is drawn (#14) ---------------------------
  //
  // A sefer with a handful of rows is drawn open and wants its words at once.
  // On a line many seforim speak on that is most of them, so they are asked
  // for in one request: this list. A request for each would be as many
  // requests as there are seforim, for one click on a line. That the panel
  // sends the list once needs a document to see, and is held by
  // `tools/eyes.mjs`.
  const run = (work, count) => Array.from({ length: count }, (_, n) => ({
    work,
    title: work,
    said: String(n + 1),
    at: `${work}#${n + 1}`,
  }));
  const [first, second] = run("b", 2);
  const line = grouped([...run("a", 1), first, ...run("c", 78), second, ...run("d", 4), ...run("e", 5)]);
  check(
    "a sefer with a handful of rows is drawn open, and one with a run of them is not",
    line.map((group) => [group.work, drawnOpen(group)]),
    [["a", true], ["b", true], ["c", false], ["d", true], ["e", false]],
  );
  const open = wordsOf(line.filter(drawnOpen));
  check("the seforim drawn open are one list, in the order they are drawn", open.map(([work]) => work), ["a", "b", "d"]);
  check("each sefer is named once, with places that were not adjacent gathered", open[1], ["b", ["b#1", "b#2"]]);
  check("and every one of a sefer's places is asked for", open[2][1], ["d#1", "d#2", "d#3", "d#4"]);
  check(
    "a sefer opened by hand is a list of that sefer alone, with all its places",
    wordsOf([line[2]]).map(([work, ats]) => [work, ats.length]),
    [["c", 78]],
  );
  check("no seforim is nothing to ask for", wordsOf([]), []);

  // --- corpus class first, then sefer inside it (D2, E3) --------------------
  const mixed = [
    { ...link("rashi", "רש\"י", "א'"), class: "mefarshim" },
    { ...link("berakhot", "ברכות", "ב."), class: "talmud" },
    { ...link("onkelos", "אונקלוס", "א'"), class: "targum" },
    { ...link("rashi-2", "רש\"י ב", "ב'"), class: "mefarshim" },
    { ...link("berakhot", "ברכות", "ב:"), class: "talmud" },
    { ...link("mystery", "נעלם", "א'"), class: "unknown-class" },
  ];
  const classes = byClass(mixed);
  check(
    "classes come in the deliberate order, with an unknown one last",
    classes.map((one) => one.class),
    ["mefarshim", "targum", "talmud", "unknown-class"],
  );
  check("a class counts every link under it", classes.map((one) => one.links), [2, 1, 2, 1]);
  check(
    "a sefer stays whole inside its class",
    classes[0].groups.map((group) => [group.work, group.links.length]),
    [["rashi", 1], ["rashi-2", 1]],
  );
  check("the same sefer is gathered inside its class", classes[2].groups[0].links.length, 2);
  check("a class with no rows is not drawn", byClass([]).length, 0);

  // --- D2: the class heading filters the list, and never empties it --------
  check(
    "filtering to one class keeps only that class",
    onlyClass(classes, "talmud").map((one) => one.class),
    ["talmud"],
  );
  check("no filter is every class", onlyClass(classes, null), classes);
  // A class the line does not have is a stale choice, not a claim that this
  // line has no links: the list comes back whole rather than blank.
  check(
    "a filter naming a class that is not here shows everything instead of nothing",
    onlyClass(classes, "siddur").map((one) => one.class),
    classes.map((one) => one.class),
  );
  check("the kept class is the whole class, with its count", onlyClass(classes, "mefarshim")[0].links, 2);
  // E6/E4: an off-shelf target is kept and grouped, and open-all skips it.
  const outside = { ...link("missing", "נעלם", "א'"), class: "other", outside: true };
  const off = byClass([{ ...link("here", "כאן", "א'"), class: "other", outside: false }, outside]);
  check("an off-shelf target stays in the list", off[0].links, 2);
  check("and is marked outside in its sefer group", off[0].groups.map((g) => [g.work, g.outside]), [["here", false], ["missing", true]]);
  check("open all does not promise a pane it cannot open", openAllOf(off[0]).places, [["here", "here#1"]]);
  check("a known class has a reader's name", classSaid("talmud") === say("linkClassTalmud"), true);
  check("an unknown class falls back to its key", classSaid("unknown-class"), "unknown-class");

  // --- a quotation of something that is not there any more (#45) -------------
  //
  // Two things can be deleted under a link: the place at its other end, and
  // the words of this line the reader pinned it on. Either way the link is
  // still something somebody said, so it stays in the list. What it must not
  // do is read like a link that still leads somewhere.
  const quoted = {
    ...link("shulchan-arukh", "Shulchan Arukh", "Shulchan Arukh 1:3"),
    kind: "quotes",
    was: null,
    gone: false,
    lost: false,
    confidence: 0.9,
    method: "sefaria-seed",
    direction: null,
    span_from: null,
    label: "",
    changed: ["pinned"],
    who: null,
  };
  check("a row cites the place it leads to", placeSaid(quoted), "Shulchan Arukh 1:3");
  const deleted = { ...quoted, gone: true, said: "Shulchan Arukh", address: "" };
  check(
    "a row whose place was deleted names the sefer and says the place is not in it",
    placeSaid(deleted),
    `Shulchan Arukh — ${say("concordanceNoneHere")}`,
  );
  check(
    "a link on the whole line says nothing about words",
    provenance(quoted, []).includes(say("yoursStale")),
    false,
  );
  check(
    "a link pinned on words the line no longer has says they are not in it",
    provenance({ ...quoted, lost: true }, []).includes(say("yoursStale")),
    true,
  );

  // --- who cites this: *none* is said only of documents that were read -------
  //
  // #61. A document the drawer could not read may cite the place, so *none of
  // your documents cite this place* is not true of an answer that left it out.
  // The answer carries what was not read, and this is the one decision the
  // window makes about it.
  const row = { name: "chabura", refs: ["girsa:bavli/berakhot/2a:1"], away: false };
  const unreadable = {
    what: "from-another-editor",
    why: "/layer/ksav/from-another-editor.ksav: stream did not contain valid UTF-8",
  };
  check(
    "no rows from documents that were all read is none",
    whoCitesSaid({ by: [], unread: [] }),
    { none: true, unread: null },
  );
  check(
    "no rows beside a document that was not read is not none",
    whoCitesSaid({ by: [], unread: [unreadable] }).none,
    false,
  );
  check(
    "rows are never none, and what was not read is still said beside them",
    whoCitesSaid({ by: [row], unread: [unreadable] }),
    { none: false, unread: unreadable.why },
  );
  check(
    "each refusal has a line of its own",
    whoCitesSaid({ by: [], unread: [unreadable, { what: "b", why: "second" }] }).unread,
    `${unreadable.why}\nsecond`,
  );
  // A document may be called anything, and `trouble` takes what stands before
  // the first colon for a code. One called `offline` that will not read is not
  // the network being down.
  const named = whoCitesSaid({
    by: [],
    unread: [{ what: "offline", why: "/layer/ksav/offline.ksav: permission denied" }],
  });
  check(
    "a document's name is not read as a refusal's code",
    trouble(named.unread, "read_links").said,
    trouble("/layer/ksav/x.ksav: permission denied", "read_links").said,
  );

  // --- D3: open all, capped and deduplicated --------------------------------
  const cls = byClass([
    link("rashi", "רש״י", "א'"),
    link("rashi", "רש״י", "ב'"),
    link("tosafot", "תוספות", "א'"),
  ])[0];
  const opened = openAllOf(cls, 2);
  check("open all names each sefer once, at its first place", opened.places, [
    ["rashi", "rashi#1"],
    ["tosafot", "tosafot#1"],
  ]);
  check("open all says how many it did not open", opened.skipped, 0);
  const big = byClass(
    Array.from({ length: 11 }, (_, n) => link(`sefer-${n}`, `ספר ${n}`, "א'")),
  )[0];
  const capped = openAllOf(big);
  check("open all has a cap", capped.places.length, 8);
  check("and the skipped count is real", capped.skipped, 3);

  // --- D5: peek lines, at most six ------------------------------------------
  check("peek takes the first non-empty lines", peekLines("\n one \n\n two\nthree"), ["one", "two", "three"]);
  check(
    "peek is at most six lines",
    peekLines(Array.from({ length: 10 }, (_, n) => String(n + 1)).join("\n")).length,
    6,
  );
  check("peek of nothing is nothing", peekLines("  \n ").length, 0);

  // --- a pin belongs to the words on the line the panel shows ----------------
  //
  // A pinned panel stays on one line while the reader moves and highlights in
  // another. Pinning used the focused pane's highlight without asking which
  // line it was on, so another line's character offsets were stored as the
  // words of this one. The span is only taken when the reader is standing on
  // the panel's own line, and the highlight is not even read otherwise.
  let read = 0;
  const span = () => {
    read += 1;
    return [2, 6];
  };
  check("a highlight on the panel's own line is the pin's span", pinSpan("a#1", "a#1", span), [2, 6]);
  read = 0;
  check("a highlight on another line is not", pinSpan("a#1", "a#2", span), null);
  check("and the other line's selection is not even read", read, 0);
  check("no line at all is no pin", pinSpan(null, "a#1", span), null);
  check("and no highlight is no pin", pinSpan("a#1", "a#1", () => null), null);

  // --- coming back to the line before a follow settles cancels the follow ----
  //
  // `follow` returned before cancelling the timer when the reported line was
  // already `this.at`. Scrolling A -> B -> A inside the settle window left B's
  // timer running, and it fired and moved the panel to B while the reader was
  // back on A.
  const source = readFileSync(new URL("../src/linksview.ts", import.meta.url), "utf8");
  const followAt = source.indexOf("  follow(at: string | null): void {");
  const followBody = followAt >= 0 ? source.slice(followAt, source.indexOf("  /** What the pin reads", followAt)) : "";
  ok("the follow method is where this guard looks", followBody.length > 0);
  ok(
    "a report of the line already shown cancels a pending follow",
    /if \(at === this\.at\) \{\s*this\.cancelFollow\(\);\s*return;\s*\}/.test(followBody),
  );
}
