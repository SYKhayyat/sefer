// Only the newest answer draws.
//
// > *"when i search, it gets the right search for a second, then that drops out
// > and it has a list of totally different things. the real search results only
// > flash there for a second or less."*
//
// The panel opened, re-ran the **previous** query, and the reader typed a new
// one on top of it. Two round trips in flight; the older, broader, slower one
// came back second and `replaceChildren` did what it was told. Nothing in the
// window had any idea which answer belonged to which question.
//
// This is that rule as a unit test, which it can be because `Latest` is a
// function of nothing but the order things were asked in.

import { readFileSync } from "node:fs";
import { check, ok, notOk } from "./harness.mjs";
import { dropIfStill, Following, Latest } from "../.tmp-test/latest.mjs";

/** A promise that resolves when told to. */
function held() {
  let release;
  const promise = new Promise((resolve) => {
    release = resolve;
  });
  return { promise, release };
}

export async function run() {
  // #205: a failed open must not remove what a newer one put in its place.
  const kept = new Map([[1, "newer"]]);
  notOk("a superseded failure owns nothing", dropIfStill(kept, 1, "older"));
  ok("and the newer entry stays", kept.get(1) === "newer");
  ok("a current failure is its own to report", dropIfStill(kept, 1, "newer"));
  notOk("and its entry goes", kept.has(1));

  // ---------------------------------------------------- the bug, reproduced

  {
    const slow = held();
    const fast = held();
    const drawn = [];
    const latest = new Latest();

    // The panel opens and re-runs the previous, broad query.
    const first = latest.run(
      () => slow.promise,
      (answer) => drawn.push(answer),
    );
    // The reader types and presses Enter before it comes back.
    const second = latest.run(
      () => fast.promise,
      (answer) => drawn.push(answer),
    );

    fast.release("what the reader asked for");
    check("the newer answer draws", await second, true);
    slow.release("the previous query");
    notOk("and the older one, arriving second, does not", await first);
    check("so the panel holds exactly one list", drawn, ["what the reader asked for"]);
  }

  // ---------------------------------------------------- the ordinary case

  {
    const latest = new Latest();
    const drawn = [];
    check(
      "one ask on its own draws",
      await latest.run(
        () => Promise.resolve("only"),
        (answer) => drawn.push(answer),
      ),
      true,
    );
    check("and it is what came back", drawn, ["only"]);
  }

  // Three in a row, resolving in the order they were asked: every one of them is
  // the newest when it lands, so every one draws. A guard that dropped these
  // would break the ordinary case to fix the race.
  {
    const latest = new Latest();
    const drawn = [];
    for (const n of [1, 2, 3]) {
      await latest.run(
        () => Promise.resolve(n),
        (answer) => drawn.push(answer),
      );
    }
    check("answers that land in order all draw", drawn, [1, 2, 3]);
  }

  // ---------------------------------------------------- a failure is an answer

  {
    const slow = held();
    const latest = new Latest();
    const said = [];
    const first = latest.attempt(
      () => slow.promise.then(() => Promise.reject(new Error("no index"))),
      () => said.push("drew"),
      (e) => said.push(`failed: ${e.message}`),
    );
    await latest.attempt(
      () => Promise.resolve("fresh"),
      (answer) => said.push(answer),
      () => said.push("failed"),
    );
    slow.release();
    notOk("a stale failure is dropped like a stale answer", await first);
    check(
      "so a refusal from a question nobody asked any more is not shown",
      said,
      ["fresh"],
    );
  }

  {
    const latest = new Latest();
    const said = [];
    await latest.attempt(
      () => Promise.reject(new Error("no index")),
      () => said.push("drew"),
      (e) => said.push(e.message),
    );
    check("and a current failure is shown", said, ["no index"]);
  }

  // ---------------------------------------------------- tickets, for the callers
  // that cannot use `run`

  {
    const latest = new Latest();
    const mine = latest.take();
    ok("a ticket is current the moment it is taken", mine.current());
    latest.take();
    notOk("and stops being current when a newer one is taken", mine.current());
  }

  // ---------------------------------------------------- a superseded redraw (#133)

  {
    const slow = held();
    const fast = held();
    const drawn = [];
    let firstDone = false;
    const reloads = new Following();
    const job = (answer) => async (ticket) => {
      const said = await answer.promise;
      if (ticket.current()) drawn.push(said);
    };

    const first = reloads.run(job(slow)).then(() => (firstDone = true));
    const second = reloads.run(job(fast));

    slow.release("older state");
    await new Promise((resolve) => setTimeout(resolve, 0));
    notOk("the superseded caller waits for the newer redraw", firstDone);
    fast.release("newer state");
    await Promise.all([first, second]);
    check("and only the newer state is drawn", drawn, ["newer state"]);
  }

  {
    const slow = held();
    const reloads = new Following();
    const first = reloads.run(async () => {
      await slow.promise;
      throw new Error("stale");
    });
    const second = reloads.run(async () => {});
    slow.release();
    await second;
    let failed = "";
    await first.catch((e) => (failed = e.message));
    check("a superseded redraw's failure is dropped", failed, "");

    await reloads
      .run(async () => {
        throw new Error("current");
      })
      .catch((e) => (failed = e.message));
    check("and a current one reaches its caller", failed, "current");
  }

  // ---------------------------------------------------- the window uses it

  {
    const src = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
    const at = src.indexOf("function reload(): Promise<void> {");
    const body = at >= 0 ? src.slice(at, src.indexOf("async function redraw()", at)) : "";
    ok("reload is where this guard looks", body.length > 0);
    ok("reload takes a newest-request ticket", body.includes("reloads.run("));
    ok(
      "and keeps only a current state answer",
      /if \(!ticket\.current\(\)\) return;\s+state = answer;/u.test(body),
    );
  }

  // The date and dictionary panels (#132).
  {
    const src = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
    const between = (from, to) => {
      const at = src.indexOf(from);
      return at >= 0 ? src.slice(at, src.indexOf(to, at)) : "";
    };
    const stale = /if \(!ticket\.current\(\)\) return;/gu;

    const lookup = between('const word = field(say("dictionaryWord")', "const row =");
    ok("the dictionary lookup is where this guard looks", lookup.length > 0);
    ok("each lookup takes a ticket", lookup.includes("const ticket = asks.take();"));
    check("a stale entry and a stale refusal are both dropped", lookup.match(stale)?.length, 2);

    const date = between("function openDatePanel(): void {", "const row =");
    ok("the date panel is where this guard looks", date.length > 0);
    ok("each conversion takes a ticket", date.includes("const ticket = asks.take();"));
    check("both answers and the refusal are dropped when stale", date.match(stale)?.length, 3);
  }
}
