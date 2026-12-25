// The commentators' map (#46) — what is drawn and what the window says about
// what cannot be drawn. The coordinates come only from `places.json`; this
// checks the collection, the projection and the honest emptiness summaries.

import { check, ok } from "./harness.mjs";
import {
  mapLine,
  mapPoints,
  mapStanding,
  mapSummary,
  mapX,
  mapY,
} from "../.tmp-test/mapview.mjs";
import { fill, say, speakInterface } from "../.tmp-test/say.mjs";
import { speak } from "../.tmp-test/names.mjs";

function row(extra = {}) {
  return {
    key: "rashi",
    name: "רש״י",
    also_called: [],
    en_name: "Rashi",
    era: null,
    years: "1065–1115",
    works: 2,
    on: [],
    doubted: [],
    biography: { state: "no_file" },
    place: { state: "no_file" },
    ...extra,
  };
}

function told(place, coordinates, source = "a registry") {
  return { state: "told", name: "x", place, coordinates, source, version: "2026-12-22" };
}

export function run() {
  speakInterface("hebrew");
  speak("hebrew");

  const withPoints = {
    people: [
      row({
        key: "rashi",
        place: told("Troyes", { latitude: 48.3, longitude: 4.07 }, "registry A"),
      }),
      row({
        key: "rambam",
        name: "רמב״ם",
        en_name: "Maimonides",
        place: told("Cordoba", { latitude: 37.88, longitude: -4.78 }, "registry B"),
      }),
      row({ key: "unplaced", place: told("Nowhere") }),
    ],
    anonymous: 0,
    unplaced: 0,
  };

  const points = mapPoints(withPoints);
  check("only the told-with-coordinates people are plotted", points.length, 2);
  check("the first point keeps the register's order", points[0].key, "rashi");
  check("the point speaks the sefer's language", points[1].name, "רמב״ם");
  check("the place and its source come from the file", points[0].place, "Troyes");
  ok("a point carries its source", points[0].source === "registry A");

  check("the standing counts what could not be drawn", mapStanding(withPoints), {
    people: 3,
    plotted: 2,
    placed: 3,
    toldNoCoordinates: 1,
    noFile: 0,
    unread: null,
    silent: 0,
  });

  check(
    "the summary says how many are drawn and how many have no coordinate",
    mapSummary(withPoints),
    `${fill("mapPlotted", { count: 2 })} · ${fill("mapNoCoordinates", { count: 1 })}`,
  );

  const noFile = { people: [row(), row({ key: "b" })], anonymous: 0, unplaced: 0 };
  check("no places file is said, not drawn as empty", mapSummary(noFile), say("mapNoFile"));

  const unread = {
    people: [row({ place: { state: "unread", why: "places.json states no version" } })],
    anonymous: 0,
    unplaced: 0,
  };
  ok("a refused file is repeated with its reason", mapSummary(unread).includes("places.json states no version"));

  const silent = {
    people: [row({ place: { state: "silent", version: "v", people: 4 } })],
    anonymous: 0,
    unplaced: 0,
  };
  check("a file that names none of them says so", mapSummary(silent), say("mapSilent"));

  check("longitude becomes x across 360 degrees", mapX(-180), 0);
  check("the prime meridian is the middle", mapX(0), 180);
  check("eastern edge", mapX(180), 360);
  check("north is the top", mapY(90), 0);
  check("south is the bottom", mapY(-90), 180);

  check(
    "a point's line names who, where and the source",
    mapLine(points[0]),
    "רש״י — Troyes · registry A",
  );

  speakInterface("english");
  speak("english");
  check(
    "in English the point is named in English",
    mapPoints(withPoints)[0].name,
    "Rashi",
  );
  check("the summary is English too", mapSummary(noFile), say("mapNoFile"));
  speakInterface("hebrew");
  speak("hebrew");
}
