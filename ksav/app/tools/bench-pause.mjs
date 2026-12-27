// What the pause after typing stops costs in the built application.
//
//   npx vite build --minify false --outDir /tmp/before      (on the old code)
//   npx vite build --minify false --outDir /tmp/after       (on the new code)
//   KSAV_CHROMIUM=<chrome-headless-shell> node tools/bench-pause.mjs /tmp/before /tmp/after
//
// `bench-keystroke.mjs` times a keystroke. This is the other half of the
// measurement the performance plan asks for (item 8): what runs *after* the
// typing stops. One keystroke is dispatched and the page is left alone long
// enough for every timer a change schedules to fire: the word count at 200 ms,
// the bracket and deferred lints at 600 ms, the spell check at 700 ms and the
// apparatus lint at 1200 ms. A CPU profile is taken over that pause and the
// functions below are read out of it, with everything they call, exactly as
// `bench-keystroke.mjs --profile` reads its numbers.
//
// The built application has no engine in the bundle here. The two services the
// pause waits on that would otherwise fail — `words` for the count and `spell`
// for the squiggles — are answered by this tool's own server with the shape the
// engine returns, so the client half of each pause path runs for real. Nothing
// is asserted; the numbers are printed.
//
// Options:
//   --rounds N     how many times each bundle is run (default 3)
//   --pause N      milliseconds the pause is left to run (default 2000)
//   --sections N   size of the sefer (default 810: 634 KB)
//   --watch a,b    the functions to print (default: the pause's own)
//   --top N        also print the N functions with the most time of their own

import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { existsSync } from "node:fs";
import { extname, join, normalize, resolve } from "node:path";
import { baseOf, browser, settingsBootFixture } from "../test/pageserve.mjs";
import { sefer } from "./seferfixture.mjs";

const args = process.argv.slice(2);
const flag = (name, fallback) => {
  const i = args.indexOf(`--${name}`);
  if (i < 0) return fallback;
  const value = args[i + 1];
  args.splice(i, 2);
  return value;
};
const has = (name) => {
  const i = args.indexOf(`--${name}`);
  if (i < 0) return false;
  args.splice(i, 1);
  return true;
};
const ROUNDS = Number(flag("rounds", 3));
const PAUSE = Number(flag("pause", 2000));
const SECTIONS = Number(flag("sections", 810));
const WATCH = String(
  flag(
    "watch",
    [
      // the count
      "countNow", "tallyOf", "wordsOf",
      // the lints
      "unrendered", "docLangAt", "channelNotesIn", "channelsIn", "problems",
      // the spell check
      "checkableText", "proseRegions", "runSpellCheck",
    ].join(","),
  ),
).split(",");
const TOP = Number(flag("top", 0));
const DISTS = args.map((d) => resolve(d));

if (!DISTS.length) {
  console.error("usage: node tools/bench-pause.mjs <dist> [<dist> ...] [--rounds N] [--pause N] [--top N]");
  process.exit(2);
}
for (const d of DISTS) {
  if (!existsSync(join(d, "index.html"))) {
    console.error(`${d} holds no index.html: build it with \`npx vite build --minify false --outDir ${d}\``);
    process.exit(2);
  }
}

const TYPES = {
  ".html": "text/html", ".js": "text/javascript", ".css": "text/css",
  ".json": "application/json", ".wasm": "application/wasm",
  ".svg": "image/svg+xml", ".png": "image/png", ".woff2": "font/woff2",
};

/** `pageserve.mjs::serve`, of any directory, with the words and spell services stubbed. */
async function serve(dir) {
  const { base } = baseOf(await readFile(join(dir, "index.html"), "utf8"));
  // Responses serialized once: this server is the engine, and an engine does not
  // re-encode the same answer for two askers. The count path is compared on the
  // client's work, not on how the server's event loop happened to queue.
  const answers = new Map();
  const server = createServer(async (req, res) => {
    const url = new URL(req.url, "http://x");
    const path = normalize(decodeURIComponent(url.pathname));
    const rel = (base === "/" ? path : path.replace(new RegExp(`^${base}(?=/|$)`), "")).replace(/\\/g, "/");
    const service = rel.replace(/^\/+/, "");
    if (req.method === "POST" && (service === "words" || service === "spell")) {
      const body = await new Promise((done) => {
        const parts = [];
        req.on("data", (c) => parts.push(c));
        req.on("end", () => done(Buffer.concat(parts).toString("utf8")));
      });
      let request = {};
      try {
        request = JSON.parse(body || "{}");
      } catch {
        /* an unreadable ask gets the empty answer below */
      }
      // The words answer is the plain text. This server has no Typst reader,
      // and what the client's count path costs is the answer's size and the
      // tally over it, which a copy of the source models closely enough.
      const text = typeof request.text === "string" ? request.text : "";
      const from = Number.isInteger(request.from) ? request.from : 0;
      const to = Number.isInteger(request.to) ? request.to : text.length;
      const key = `${service}:${from}:${to}:${request.count === true}:${text.length}`;
      let held = answers.get(key);
      if (!held) {
        const cut = text.slice(from, to);
        let answer;
        if (service === "spell") {
          answer = { misspellings: [], lexicon_size: 2, lexicon_sizes: { he: 1, en: 1 } };
        } else if (request.count) {
          let words = cut ? 1 : 0;
          for (let i = 0; i < cut.length; i++) if (cut.charCodeAt(i) === 0x20) words++;
          answer = { count: { words, chars: cut.length } };
        } else {
          answer = { words: cut };
        }
        held = Buffer.from(JSON.stringify(answer));
        answers.set(key, held);
      }
      res.writeHead(200, { "content-type": "application/json", "content-length": held.length });
      return res.end(held);
    }
    const wantsDocument = (req.headers.accept ?? "").includes("text/html");
    for (const file of [join(dir, rel), ...(wantsDocument ? [join(dir, "index.html")] : [])]) {
      try {
        const body = await readFile(file);
        res.writeHead(200, { "content-type": TYPES[extname(file)] ?? "application/octet-stream" });
        return res.end(body);
      } catch {
        /* try the next candidate */
      }
    }
    res.writeHead(404);
    res.end("not found");
  });
  await new Promise((done) => server.listen(0, "127.0.0.1", done));
  return { server, origin: `http://127.0.0.1:${server.address().port}${base === "/" ? "" : base}/` };
}

/** In the page: the boxes on screen, and the one the typing goes into. */
function boxes() {
  const views = [...document.querySelectorAll(".cm-content")].map((el) => el.cmView?.view).filter(Boolean);
  const body = views.find((v) => !v.dom.closest("[data-scope-part='notes']") && !v.dom.querySelector(".notes-box-head")) ?? views[0];
  return { views, body };
}

/** Where the typing goes: mid-document, in the prose of a paragraph of the body. */
function caretIn(text) {
  let at = text.indexOf("\n\n", text.length >> 1) + 2;
  while (/[#\s)]/.test(text[at])) at = text.indexOf("\n", at) + 1;
  return at + 5;
}

/** One run: open the application on the sefer, type one character, profile the pause. */
async function run(b, dir, text) {
  const { server, origin } = await serve(dir);
  const page = await b.newPage();
  const at = caretIn(text);
  try {
    const boot = await settingsBootFixture();
    await page.addInitScript(
      ([doc, snapshot]) => {
        localStorage.setItem("ksav.onboarded", "1");
        localStorage.setItem("ksav.doc", doc);
        if (!window.__ksavSettings) window.__ksavSettings = snapshot;
      },
      [text, boot],
    );
    await page.addInitScript(() => {
      // JSON.parse is where a plain-text words answer is read on the client;
      // timing it directly tells the count's price apart from the wait for the
      // engine, which a CPU profile cannot.
      const real = JSON.parse;
      window.__json = { ms: 0, chars: 0, n: 0 };
      JSON.parse = function (s, rev) {
        const t0 = performance.now();
        const out = real(s, rev);
        window.__json.ms += performance.now() - t0;
        window.__json.chars += typeof s === "string" ? s.length : 0;
        window.__json.n++;
        return out;
      };
    });
    await page.goto(origin, { waitUntil: "networkidle" });
    await page.waitForSelector(".cm-content", { timeout: 20000 });
    await page.waitForTimeout(2500);
    const opened = await page.evaluate(`(${boxes})().views.map((v) => v.state.doc.length)`);
    if (!opened.length || opened[0] < text.length / 2) throw new Error(`the application did not open the sefer: ${JSON.stringify(opened)}`);
    await page.evaluate(`(() => {
      const { body } = (${boxes})();
      body.focus();
      body.dispatch({ selection: { anchor: ${at} }, scrollIntoView: true });
      window.__bench = { body };
    })()`);
    await page.waitForTimeout(800);
    const cdp = await page.context().newCDPSession(page);
    await cdp.send("Profiler.enable");
    await cdp.send("Profiler.setSamplingInterval", { interval: 50 });
    await cdp.send("Profiler.start");
    await page.evaluate(`(async () => {
      const view = window.__bench.body;
      // When the status bar's count lands after the keystroke: the debounce
      // plus the count's own work, the one part of the pause a wall clock can
      // see without a profile's attribution of waiting to the caller.
      window.__countAt = null;
      const wc = document.getElementById("wordcount");
      if (wc) {
        new MutationObserver(() => {
          if (window.__countAt === null) window.__countAt = performance.now();
        }).observe(wc, { childList: true, characterData: true, subtree: true });
      }
      window.__typedAt = performance.now();
      window.__json = { ms: 0, chars: 0, n: 0 };
      const at = view.state.selection.main.head;
      view.dispatch({ changes: { from: at, insert: "a" }, selection: { anchor: at + 1 }, userEvent: "input.type" });
      await null;
      await null;
    })()`);
    await page.waitForTimeout(PAUSE);
    const profile = (await cdp.send("Profiler.stop")).profile;
    const countMs = await page.evaluate("window.__countAt === null ? null : window.__countAt - window.__typedAt");
    const json = await page.evaluate("window.__json");
    return { profile, countMs, json };
  } finally {
    await page.close().catch(() => {});
    server.close();
  }
}

/** Time per function out of a CPU profile: its own, and with what it calls. */
function tally(profile) {
  const byId = new Map(profile.nodes.map((n) => [n.id, n]));
  const self = new Map();
  const step = profile.timeDeltas;
  for (let i = 0; i < profile.samples.length; i++) self.set(profile.samples[i], (self.get(profile.samples[i]) ?? 0) + (step[i] ?? 0));
  const own = new Map();
  const withCalls = new Map();
  const walk = (node, open) => {
    const name = (node.callFrame.functionName || "(anonymous)").replace(/\$\d+$/, "");
    let total = self.get(node.id) ?? 0;
    own.set(name, (own.get(name) ?? 0) + total);
    const first = !open.has(name);
    if (first) open.add(name);
    for (const id of node.children ?? []) total += walk(byId.get(id), open);
    if (first) {
      open.delete(name);
      withCalls.set(name, (withCalls.get(name) ?? 0) + total);
    }
    return total;
  };
  walk(profile.nodes[0], new Set());
  return { own, withCalls };
}

const median = (xs) => {
  const s = [...xs].sort((a, b) => a - b);
  return s.length % 2 ? s[s.length >> 1] : (s[s.length / 2 - 1] + s[s.length / 2]) / 2;
};
const fmt = (ms) => ms.toFixed(2);

const { b, why } = await browser();
if (!b) {
  console.error(`no browser: ${why}`);
  process.exit(1);
}
const text = sefer(SECTIONS);
console.log(`sefer(${SECTIONS}), one keystroke and a ${PAUSE} ms pause, ${ROUNDS} rounds, bundles alternated`);
const summary = [];
try {
  const watched = DISTS.map(() => new Map());
  const owned = DISTS.map(() => new Map());
  const counted = DISTS.map(() => []);
  const parsed = DISTS.map(() => []);
  for (let round = 0; round < ROUNDS; round++) {
    for (let d = 0; d < DISTS.length; d++) {
      const { profile, countMs, json } = await run(b, DISTS[d], text);
      if (countMs !== null) counted[d].push(countMs);
      parsed[d].push(json);
      const { own, withCalls } = tally(profile);
      for (const fn of WATCH) {
        const list = watched[d].get(fn) ?? [];
        list.push((withCalls.get(fn) ?? 0) / 1000);
        watched[d].set(fn, list);
      }
      for (const [fn, us] of own) {
        const list = owned[d].get(fn) ?? [];
        list.push(us / 1000);
        owned[d].set(fn, list);
      }
    }
  }
  console.log("\nms a pause by profile, with everything each calls (median of the rounds)");
  for (let d = 0; d < DISTS.length; d++) {
    console.log(`  ${DISTS[d]}`);
    const c = counted[d];
    const j = parsed[d];
    if (j.length) {
      console.log(
        `    JSON.parse during the pause: ${fmt(median(j.map((x) => x.ms)))} ms over ${median(j.map((x) => x.n)).toFixed(0)} calls and ${median(j.map((x) => x.chars)).toFixed(0)} characters (rounds ${j.map((x) => fmt(x.ms)).join(" ")})`,
      );
    }
    if (c.length) console.log(`    status bar count lands ${fmt(median(c)).padStart(7)} ms after the keystroke (200 ms is the debounce; rounds ${c.map(fmt).join(" ")})`);
    for (const fn of WATCH) {
      const list = watched[d].get(fn) ?? [0];
      console.log(`    ${fn.padEnd(16)} ${fmt(median(list)).padStart(7)}   quickest ${fmt(Math.min(...list)).padStart(7)}   rounds ${list.map(fmt).join(" ")}`);
      summary.push([fn, DISTS[d], median(list), Math.min(...list)]);
    }
  }
  if (TOP > 0) {
    console.log(`\nms a pause by profile, each function's own time, the ${TOP} largest (median of the rounds)`);
    for (let d = 0; d < DISTS.length; d++) {
      console.log(`  ${DISTS[d]}`);
      const rows = [...owned[d]].map(([fn, list]) => [fn, median(list)]).sort((x, y) => y[1] - x[1]).slice(0, TOP);
      for (const [fn, ms] of rows) console.log(`    ${fn.padEnd(28)} ${fmt(ms)}`);
    }
  }
} finally {
  await b.close().catch(() => {});
}

if (DISTS.length > 1) {
  console.log("\nms a pause, every function (median, quickest)");
  for (const [fn, dist, mid, low] of summary) {
    console.log(`  ${fn.padEnd(16)} ${fmt(mid).padStart(7)} ${fmt(low).padStart(7)}   ${dist}`);
  }
}
