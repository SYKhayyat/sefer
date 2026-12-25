// The timeline panel (#46) — what the window says about a row, and what it
// leaves to Rust. The register, its ordering and its dates are tested in
// `girsa_corpus::commentator` and `view::CommentatorsView`; this checks the
// drawn names, the labels and the filter.

import { check } from "./harness.mjs";
import {
  doubtSaid,
  timelineBiography,
  timelineBiographyNote,
  timelineFoot,
  timelineName,
  timelineOn,
  timelinePlace,
  timelineWhen,
} from "../.tmp-test/timelineview.mjs";
import { fill, say, speakInterface } from "../.tmp-test/say.mjs";
import { speak } from "../.tmp-test/names.mjs";

function row(extra = {}) {
  return {
    key: "rashi",
    name: "רש״י",
    also_called: ["רש\"י"],
    en_name: "Rashi",
    era: null,
    years: "1090–1090",
    works: 2,
    on: [
      { slug: "bavli/berakhot", he_title: "ברכות", en_title: "Berakhot" },
      { slug: "torah/genesis", he_title: "בראשית", en_title: "Genesis" },
    ],
    doubted: [],
    biography: { state: "no_file" },
    place: { state: "no_file" },
    ...extra,
  };
}

export function run() {
  speakInterface("hebrew");
  speak("hebrew");
  check("a named person is shown in the seforim's language", timelineName(row()), "רש״י");
  check(
    "a dated person shows the years",
    timelineWhen(row()),
    "1090–1090",
  );
  check("an undated person says no date", timelineWhen(row({ years: null })), say("chainNoDate"));
  check("an era is used when the years are not known", timelineWhen(row({ years: null, era: "ראשונים" })), "ראשונים");

  check(
    "each base sefer is named in the seforim's language",
    timelineOn(row()),
    ["ברכות", "בראשית"],
  );

  // The foot names what the rows cannot place; zero says nothing rather than
  // `0 without an author`.
  check("anonymous and unplaced are counted in the foot", timelineFoot({ people: [], anonymous: 2, unplaced: 3 }), `${fill("timelineAnonymous", { count: 2 })} · ${fill("timelineUnplaced", { count: 3 })}`);
  check("nothing to count is no sentence", timelineFoot({ people: [], anonymous: 0, unplaced: 0 }), "");

  // A place is only said when the shelf's file tells one; an absence is not a place.
  check(
    "a told place is shown with its source",
    timelinePlace(row({ place: { state: "told", name: "x", place: "Troyes", source: "registry A", version: "v" } })),
    "Troyes · registry A",
  );
  check("a missing place file says nothing on a row", timelinePlace(row()), "");
  check("a silence says nothing on a row", timelinePlace(row({ place: { state: "silent", version: "v", people: 3 } })), "");

  const attributed = {
    slug: "attributed-work",
    he_title: "ספר מיוחס",
    en_title: "Attributed Work",
    said: "מיוחס ל",
    to: "רש״י",
  };
  check(
    "a doubted attribution names the work, the phrase and the name it carried",
    doubtSaid(attributed),
    "ספר מיוחס — מיוחס ל רש״י",
  );

  // The biography answer has four states; none of the three nothings may look
  // like an empty biography, and only the words carry a source and an edition.
  check(
    "a told biography is the file's words with its source and edition beside it",
    timelineBiography({
      state: "told",
      name: "Example Person",
      text: "An invented entry.",
      source: "a collection",
      version: "2026-12-23",
    }),
    {
      kind: "told",
      text: "An invented entry.",
      credit: fill("timelineBiographyCredit", {
        source: "a collection",
        version: "2026-12-23",
      }),
    },
  );
  check(
    "a silent file says so with its edition and how many it does speak of",
    timelineBiography({ state: "silent", version: "2026-12-23", people: 2 }),
    {
      kind: "silent",
      text: fill("timelineBiographySilent", { version: "2026-12-23", people: 2 }),
      credit: "",
    },
  );
  check(
    "an unread file says why it was not answered from",
    timelineBiography({ state: "unread", why: "no version" }),
    {
      kind: "unread",
      text: fill("timelineBiographyUnread", { why: "no version" }),
      credit: "",
    },
  );
  check(
    "a missing file is its own answer, not silence about a person",
    timelineBiography({ state: "no_file" }),
    { kind: "no_file", text: say("timelineBiographyNoFile"), credit: "" },
  );

  const noFileRow = row();
  check(
    "a missing file is said once above the rows",
    timelineBiographyNote({ people: [noFileRow], anonymous: 0, unplaced: 0 }),
    say("timelineBiographyNoFile"),
  );
  const unreadRow = row({ biography: { state: "unread", why: "no version" } });
  check(
    "an unread file is said once, with its reason",
    timelineBiographyNote({ people: [unreadRow], anonymous: 0, unplaced: 0 }),
    fill("timelineBiographyUnread", { why: "no version" }),
  );
  const toldRow = row({
    biography: {
      state: "told",
      name: "Example Person",
      text: "An invented entry.",
      source: "a collection",
      version: "1",
    },
  });
  check(
    "a row with a biography leaves the file-wide note empty",
    timelineBiographyNote({ people: [toldRow], anonymous: 0, unplaced: 0 }),
    "",
  );

  speakInterface("english");
  speak("english");
  check("in English the person's English name is shown", timelineName(row()), "Rashi");
  check(
    "the English credit names the source and edition with English words",
    timelineBiography({
      state: "told",
      name: "Example Person",
      text: "x",
      source: "a collection",
      version: "1",
    }).credit,
    "a collection · edition 1",
  );
  check("and the base sefer is English", timelineOn(row()), ["Berakhot", "Genesis"]);
  speakInterface("hebrew");
  speak("hebrew");
}
