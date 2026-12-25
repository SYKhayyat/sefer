// Where the people of the register were, drawn as a grid of coordinates (#46).
//
// The map is the one surface the corpus does not carry data for: the register
// knows who and when, and `places.json` — editorial data, with its edition and
// source — is the only place a coordinate comes from. This module does no
// geography of its own. It collects the points the shelf's file gave both
// numbers for, and says plainly why the map is empty or short when it is:
// *there is no file*, *the file was refused* and *the file places nobody here*
// are three different answers and none of them is an empty place.
//
// The projection is equirectangular, the simple one: longitude is x across the
// width, latitude is y down from the top. No base map is drawn because the
// shelf carries none, and inventing a coastline would be the map writing a
// fact nobody gave it. The grid is latitude and longitude lines, and that is
// all.

import type { CommentatorsView } from "./api.ts";
import { person } from "./names.ts";
import { fill, say } from "./say.ts";

/** One person the shelf's places file puts on the map. */
export interface MapPoint {
  key: string;
  name: string;
  place: string;
  latitude: number;
  longitude: number;
  source: string;
}

/** What the shelf's places file can and cannot put on the map. */
export interface MapStanding {
  people: number;
  /** People whose place answer is `told` with both coordinates. */
  plotted: number;
  /** People whose place answer is `told` at all. */
  placed: number;
  /** Placed, with a name, and no coordinate to draw. */
  toldNoCoordinates: number;
  /** No places file in this shelf. */
  noFile: number;
  /** The file was there and was refused; the first reason given. */
  unread: string | null;
  /** The file was read and names none of the people shown. */
  silent: number;
}

/** The people on the map, in the register's own order. */
export function mapPoints(view: CommentatorsView): MapPoint[] {
  const points: MapPoint[] = [];
  for (const row of view.people) {
    const place = row.place;
    if (place.state !== "told" || !place.coordinates) continue;
    points.push({
      key: row.key,
      name: person(row.name, row.en_name),
      place: place.place,
      latitude: place.coordinates.latitude,
      longitude: place.coordinates.longitude,
      source: place.source,
    });
  }
  return points;
}

/** Count the answers for one view, once, so the summary and the plot agree. */
export function mapStanding(view: CommentatorsView): MapStanding {
  const standing: MapStanding = {
    people: view.people.length,
    plotted: 0,
    placed: 0,
    toldNoCoordinates: 0,
    noFile: 0,
    unread: null,
    silent: 0,
  };
  for (const row of view.people) {
    const place = row.place;
    switch (place.state) {
      case "no_file":
        standing.noFile += 1;
        break;
      case "unread":
        standing.unread ??= place.why;
        break;
      case "silent":
        standing.silent += 1;
        break;
      case "told":
        standing.placed += 1;
        if (place.coordinates) standing.plotted += 1;
        else standing.toldNoCoordinates += 1;
        break;
    }
  }
  return standing;
}

/** What the foot of the map says about the points it could and could not draw. */
export function mapSummary(view: CommentatorsView): string {
  const standing = mapStanding(view);
  if (standing.people === 0) return "";
  if (standing.noFile === standing.people) return say("mapNoFile");
  if (standing.unread !== null) return fill("mapUnread", { why: standing.unread });
  const parts: string[] = [];
  if (standing.plotted > 0) parts.push(fill("mapPlotted", { count: standing.plotted }));
  if (standing.toldNoCoordinates > 0) {
    parts.push(fill("mapNoCoordinates", { count: standing.toldNoCoordinates }));
  }
  if (standing.placed === 0 && standing.silent > 0) parts.push(say("mapSilent"));
  return parts.join(" · ");
}

/** Longitude in degrees to x on the 360-wide projection. */
export function mapX(longitude: number): number {
  return longitude + 180;
}

/** Latitude in degrees to y on the 180-tall projection (north at the top). */
export function mapY(latitude: number): number {
  return 90 - latitude;
}

/** One line under a point: who, where, and where that came from. */
export function mapLine(point: MapPoint): string {
  return `${point.name} — ${point.place} · ${point.source}`;
}
