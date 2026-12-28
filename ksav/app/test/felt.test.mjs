// "That felt off": the record holds what was asked for, and nothing the writer
// did not mean to hand over.

import { check, ok, notOk } from "./harness.mjs";
import { recordFelt, interfaceSettings } from "../.tmp-test/felt.mjs";
import { rememberCommand, rememberSnippet, recentCommands } from "../.tmp-test/recent.mjs";

export async function run() {
  // ------------------------------------------------------------ the last twenty
  for (let i = 0; i < 25; i++) rememberCommand(`c${i}`);
  check("only twenty are kept", recentCommands().length, 20);
  check("the oldest go first", recentCommands()[0].id, "c5");
  rememberCommand("thatFeltOff");
  check("the recording command is not in its own record", recentCommands().at(-1).id, "c24");
  rememberSnippet("#" + "x".repeat(200));
  check("a long snippet is cut", recentCommands().at(-1).id.length, "insert:".length + 80);

  // ------------------------------------------------------------- the settings
  const kept = interfaceSettings({ theme: "dark", customCommands: "#let a = 1", reviewer: "x", macros: [] });
  check("interface settings stay, the writer's words do not", Object.keys(kept), ["theme"]);

  // --------------------------------------------------------------- the record
  const saved = [];
  const said = [];
  const order = [];
  const deps = (note, outcome) => ({
    snapshot: () => (order.push("snapshot"), { dom: "<html></html>", width: 800, height: 600 }),
    askNote: async () => (order.push("ask"), note),
    save: async (file) => (saved.push(file), outcome),
    said: (s) => said.push(s),
  });

  await recordFelt(deps("  the caret\njumped ", "saved"));
  check("the window is captured before the dialog opens", order, ["snapshot", "ask"]);
  const record = JSON.parse(new TextDecoder().decode(saved[0].bytes));
  check("the note is one line", record.note, "the caret jumped");
  check("the snapshot is in it", record.dom, "<html></html>");
  check("with the window's size", record.window, { width: 800, height: 600 });
  check("and the commands", record.commands.length, 20);
  ok("and the settings", typeof record.settings === "object");
  ok("a JSON file with a dated name", /^ksav-felt-off-[\dT-]+\.json$/.test(saved[0].name), saved[0].name);
  check("saving is said", said.length, 1);

  await recordFelt(deps("", "downloaded"));
  check("the note is optional", JSON.parse(new TextDecoder().decode(saved[1].bytes)).note, "");

  await recordFelt(deps(null, "saved"));
  check("dismissing the dialog writes nothing", saved.length, 2);

  await recordFelt(deps("x", "cancelled"));
  notOk("a cancelled save is not announced", said.length > 2, String(said.length));
}
