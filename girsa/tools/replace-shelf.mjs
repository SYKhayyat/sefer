// Putting a freshly written shelf where an older one stands, without losing
// anything the reader has (#184, #210).
//
// The new shelf is written beside the old one. Files the reader added to the
// old one are copied into the new one, and the old folder is renamed aside
// whole, never deleted.

import {
  cpSync,
  existsSync,
  lstatSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  renameSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { join } from "node:path";

/** What the script itself wrote, so the next run can tell its files from the reader's. */
const RECORD = ".written-by-girsa.json";

/** `base`, or `base-2`, `base-3`…: the first of them nothing is using. */
export function unused(base) {
  for (let n = 1; ; n += 1) {
    const path = n === 1 ? base : `${base}-${n}`;
    // `lstat`, not `existsSync`: a link pointing nowhere still occupies a name.
    if (!lstatSync(path, { throwIfNoEntry: false })) return path;
  }
}

/** Every file under `dir`, as `/`-separated paths relative to it. */
function filesUnder(dir, prefix = "") {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const rel = `${prefix}${entry.name}`;
    return entry.isDirectory() ? filesUnder(join(dir, entry.name), `${rel}/`) : [rel];
  });
}

/** Whether two folders hold the same files, byte for byte, and nothing else. */
function sameTree(a, b) {
  if (!lstatSync(a).isDirectory()) return false;
  const left = readdirSync(a).sort();
  const right = readdirSync(b).sort();
  if (left.length !== right.length || left.some((name, i) => name !== right[i])) return false;
  return left.every((name) => {
    const [x, y] = [join(a, name), join(b, name)];
    const [p, q] = [lstatSync(x), lstatSync(y)];
    if (p.isDirectory() && q.isDirectory()) return sameTree(x, y);
    return p.isFile() && q.isFile() && p.size === q.size && readFileSync(x).equals(readFileSync(y));
  });
}

/**
 * Copy into `fresh` what is in `old` and was not written by the script. With no
 * record (a shelf from before there was one) everything the new shelf lacks is
 * taken to be the reader's: carrying a stale file is better than hiding theirs.
 */
function carryOver(old, fresh, written, rel = "") {
  for (const entry of readdirSync(join(old, rel), { withFileTypes: true })) {
    const path = `${rel}${entry.name}`;
    const into = join(fresh, path);
    const there = lstatSync(into, { throwIfNoEntry: false });
    if (entry.isDirectory()) {
      if (there && !there.isDirectory()) continue;
      const theirs = filesUnder(join(old, path), `${path}/`);
      // A folder holding only what an earlier run wrote is not the reader's.
      if (!there && theirs.length > 0 && theirs.every((file) => written.has(file))) continue;
      mkdirSync(into, { recursive: true });
      carryOver(old, fresh, written, `${path}/`);
    } else if (!there && !written.has(path)) {
      cpSync(join(old, path), into, { verbatimSymlinks: true });
    }
  }
}

/** Move the finished shelf at `fresh` to `target`. */
export function replaceShelf(fresh, target) {
  writeFileSync(join(fresh, RECORD), `${JSON.stringify(filesUnder(fresh).sort())}\n`, "utf8");
  const standing = lstatSync(target, { throwIfNoEntry: false });
  if (!standing) {
    renameSync(fresh, target);
    return;
  }
  if (existsSync(target) && lstatSync(target).isDirectory()) {
    const record = join(target, RECORD);
    const written = new Set(existsSync(record) ? JSON.parse(readFileSync(record, "utf8")) : []);
    written.add(RECORD);
    carryOver(target, fresh, written);
  }
  if (sameTree(target, fresh)) {
    // Only ever this run's own copy, identical to what is already standing.
    rmSync(fresh, { recursive: true });
    return;
  }
  const stamp = new Date().toISOString().slice(0, 19).replaceAll(":", "-");
  const aside = unused(`${target}.before-${stamp}`);
  renameSync(target, aside);
  renameSync(fresh, target);
  console.log(
    `${target} was already there and differs from the new shelf. ` +
      `Files you added were copied into the new one. Nothing was deleted; ` +
      `the old folder is now at\n    ${aside}\n` +
      `Remove it when you no longer want it.\n`,
  );
}
