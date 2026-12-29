// The writer's rules are offered through a facet, so that the insertion path
// does not import the input layer. A state without them is not the writer.

import { check } from "./harness.mjs";
import { EditorState } from "@codemirror/state";
import { writerRules } from "../.tmp-test/writerrules.mjs";

export async function run() {
  check("a source box has no writer rules", EditorState.create({}).facet(writerRules), null);
  const rules = { switchOf: () => null, toggle: () => null };
  check("a writer box hands out the ones it was given", EditorState.create({ extensions: [writerRules.of(rules)] }).facet(writerRules) === rules, true);
}
