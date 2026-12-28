// The screenshot page of a deploy (#154): what the page holds, and that the job
// which makes it can neither gate nor slow publishing. The pictures themselves
// need a built site and a browser, and are for a person to look at.

import { readFileSync } from "node:fs";
import path from "node:path";
import { ROOT } from "../tools/paths.mjs";
import { contactSheet, longDoc } from "../tools/shots.mjs";
import { check, ok, notOk } from "./harness.mjs";

export async function run() {
  const page = contactSheet(
    [
      { lang: "he", file: "he-writer.png", title: "Writer view" },
      { lang: "en", file: "en-menu-file.png", title: 'Menu: <"File">' },
    ],
    [],
  );
  ok("every screenshot is on the page", page.includes('src="he-writer.png"') && page.includes('src="en-menu-file.png"'));
  ok("English comes under its own heading", page.indexOf("en-menu-file.png") < page.indexOf("<h2>Hebrew</h2>"));
  ok("a title is text, not markup", page.includes("Menu: &lt;&quot;File&quot;&gt;"));
  notOk("a complete set says nothing is missing", page.includes("Not captured"));
  ok("a missing screen is named on the page", contactSheet([], ["en-preview.png: timed out"]).includes("en-preview.png"));

  ok("the long document is long, with notes", longDoc("en").match(/#footnote\[/g)?.length === 40);
  ok("…in Hebrew too", longDoc("he").match(/#הערה\[/g)?.length === 40);

  const workflow = readFileSync(path.join(ROOT, ".github/workflows/deploy.yml"), "utf8").replace(/\r\n/g, "\n");
  const jobs = new Map(
    workflow
      .slice(workflow.indexOf("\njobs:"))
      .split(/^ {2}(?=[A-Za-z][\w-]*:$)/m)
      .slice(1)
      .map((block) => [block.split(":")[0], block]),
  );
  const shots = jobs.get("screenshots") ?? "";
  ok("deploy takes screenshots and uploads them", shots.includes("tools/shots.mjs") && shots.includes("name: ksav-screenshots"));
  ok("…from the built site", /^ {4}needs: build$/m.test(shots));
  ok("…without turning the run red", /^ {4}continue-on-error: true$/m.test(shots));
  ok("there is a publish job", jobs.has("deploy"));
  const needsIt = [...jobs].filter(([, block]) => /^ {4}needs:.*\bscreenshots\b/m.test(block)).map(([id]) => id);
  check("no job waits for the screenshots", needsIt, []);
}
