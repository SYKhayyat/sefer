// The entry point: the boot snapshot first, then the application.
//
// `settings.ts` is a thin view over the snapshot the shell (or the browser's
// wasm service) hands over. It is read synchronously while the chrome is built,
// so the snapshot has to be in place before any module that imports it is
// evaluated. A static import would evaluate the whole application first; the
// dynamic import below waits for `bootSettings()`.
//
// Nothing here decides anything the reader sees: `bootSettings` only carries
// the Rust schema's answer (defaults, migrations, clamps) and moves an
// unreadable `localStorage` blob aside so it is not lost.

import { bootSettings } from "./settingsipc";

void bootSettings()
  .catch((e: unknown) => {
    console.error("could not read the writer's settings:", e);
  })
  .finally(() =>
    import("./main").catch((e: unknown) => {
      console.error("could not start the window:", e);
    }),
  );
