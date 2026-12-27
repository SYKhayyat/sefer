// The clean writer view preference (the owner's default-editor bar, #26).
//
// Pure storage logic: the default is on, the full ribbon is one explicit "0"
// away, and storage errors fall back to the clean default rather than throwing
// out of boot.

import { check, ok } from "./harness.mjs";
import * as writer from "../.tmp-test/writerview.mjs";

export async function run() {
  localStorage.removeItem("ksav.writerView");
  ok("a fresh browser gets the clean writer view", writer.writerViewOn());

  writer.setWriterView(false);
  check("turning it off stores the full-ribbon preference", localStorage.getItem("ksav.writerView"), "0");
  ok("…and the ribbon reports the full shell", !writer.writerViewOn());

  writer.setWriterView(true);
  check("turning it back on removes the override", localStorage.getItem("ksav.writerView"), null);
  ok("…and the clean view is the default again", writer.writerViewOn());

  const original = localStorage.getItem;
  try {
    localStorage.getItem = () => {
      throw new Error("storage disabled");
    };
    ok("unreadable storage falls back to the clean view", writer.writerViewOn());
  } finally {
    localStorage.getItem = original;
  }
}
