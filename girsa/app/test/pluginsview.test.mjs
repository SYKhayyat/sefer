// The plugin panel's own rules: which release fits this Girsa, and what a
// plugin's manifest asked for. The drawing itself is the window's; these are
// the two pure functions a wrong answer would show as a lie on the screen.

import { check } from "./harness.mjs";
import { atLeast, newestCompatible, permissionLines } from "../.tmp-test/pluginsview.mjs";

function release(version, minAppVersion) {
  return {
    version,
    minAppVersion,
    url: `https://example.org/${version}.girsa-plugin`,
    published: null,
    downloads: 0,
    rating: { average: 0, count: 0 },
  };
}

function plugin(releases) {
  return { id: "org.example.words", name: "Daf words", description: "", author: null, releases };
}

export function run() {
  check("a compatible version is at least", atLeast("0.1.0", "0.1.2"), true);
  check("the same version is compatible", atLeast("0.1.2", "0.1.2"), true);
  check("a newer minimum refuses this Girsa", atLeast("0.2.0", "0.1.2"), false);
  check("a malformed version is not compatible", atLeast("one", "0.1.2"), false);

  const store = plugin([
    release("1.0.0", "0.1.0"),
    release("2.0.0", "9.0.0"),
    release("1.1.0", "0.1.0"),
  ]);
  check("the newest compatible release is chosen", newestCompatible(store, "0.1.2")?.version, "1.1.0");
  check("nothing compatible is null", newestCompatible(store, "0.0.1"), null);

  const installed = {
    manifest: {
      schemaVersion: 1,
      id: "org.example.words",
      name: "Daf words",
      version: "1.0.0",
      minAppVersion: "0.1.0",
      description: "",
      author: null,
      permissions: { commands: ["search", "open_sefer"], storage: true, network: ["example.org"] },
      contributes: { toolTab: null, commands: [] },
    },
    enabled: true,
  };
  check("permission lines name what was asked for", permissionLines(installed).length, 3);

  const bare = {
    manifest: { ...installed.manifest, permissions: { commands: [], storage: false, network: [] } },
    enabled: false,
  };
  check("no permissions is an empty list", permissionLines(bare), []);
}
