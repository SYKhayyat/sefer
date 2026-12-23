// The `shell` settings (#233; `docs/ui-architecture.md` §7).
//
// The defaults, the field-by-field reader and the ribbon's id/name/item rules
// moved to `ksav-settings` (Rust) when the one session store landed; their cases
// live in `sefer-crates/crates/ksav-settings/src/lib.rs` (`a_stored_shell_is_made_
// whole_field_by_field`, `a_stored_ribbon_is_read_part_by_part`). What is held
// here is the TypeScript side: the boot snapshot carries a whole shell, the
// module that used to hold a second copy holds only the types, and a change to
// the setting still redraws the header.

import { check, ok, notOk, settingsBoot } from "./harness.mjs";
import * as S from "../.tmp-test/shellsettings.mjs";
import { readFileSync } from "node:fs";
import path from "node:path";
import { dirOf } from "../tools/paths.mjs";

const src = (f) => readFileSync(path.join(dirOf(import.meta.url), "..", "src", f), "utf8");

export async function run() {
  check("the boot snapshot's shell is whole", settingsBoot.settings.shell, {
    collapsed: false,
    quick: [],
  });
  notOk("no SHELL_DEFAULTS in TypeScript", "SHELL_DEFAULTS" in S);
  notOk("no readShell in TypeScript", "readShell" in S);
  notOk("no readRibbon in TypeScript", "readRibbon" in S);
  notOk("there is no choice of shell", "SHELL_VARIANTS" in S);

  // The boot fence: this module is types only and imports nothing.
  ok("shellsettings.ts imports nothing", !/^\s*import\b/m.test(src("shellsettings.ts")));
  ok(
    "and settings.ts reads the shell straight from the snapshot",
    /installed\(\)|injected\(\)\.settings/.test(src("settings.ts")),
  );

  // The redraw: a change to `shell` rebuilds the header, keeping the scroll.
  const main = src("main.ts");
  const branch = main.slice(main.indexOf('key === "shell"'));
  ok("applySettingChange has a shell branch", main.includes('key === "shell"'));
  ok("and it rebuilds the chrome", branch.slice(0, 800).includes("rerenderChrome()"));

  // One shell: no variant is read, and the ribbon is always drawn.
  const header = src("appheader.ts");
  notOk("the header names no shell", /data-shell|variant/.test(header));
  ok("the header always draws the ribbon", /\bbuildRibbon\(/.test(header));
  notOk("no action picks a shell", /shellMenus|shellToolbar|shellTabs/.test(src("actionsurface.ts") + src("placement.ts")));
  notOk("nor a drawer row", /shellSelectRow|shellVariant|shellMenubar|shellContextual/.test(src("settingsdrawer.ts")));
}
