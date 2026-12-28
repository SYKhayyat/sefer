// The plugin panel's own rules: what a plugin's manifest asked for. Which
// release fits this Girsa is `girsa_plugin::store::compatible_release`, sent
// on the store row by the shell; the drawing itself is the window's.

import { check } from "./harness.mjs";
import { permissionLines } from "../.tmp-test/pluginsview.mjs";

export function run() {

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
