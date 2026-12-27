// The writer's default view: a clean page and a small toolbar.
//
// The owner's bar for the default prose/writer mode is Scrivener's default
// editor view — open the app, see a clean page, type, with basic formatting on
// the usual keys and a small toolbar, and everything else one keystroke away.
// The full Word-style ribbon remains, unchanged, one press or `Mod-Shift-F1`
// behind this preference; the preference is the shell's (not a document's), so
// it is kept in localStorage beside `ksav.onboarded` and never posted to the
// settings service, whose schema owns the documented settings.
//
// Default on: a fresh browser has no key and gets the clean view. `false` (the
// key set to "0") is the full ribbon the power user had before.

const KEY = "ksav.writerView";

export function writerViewOn(): boolean {
  try {
    return typeof localStorage === "undefined" || localStorage.getItem(KEY) !== "0";
  } catch {
    // silent: storage unavailable (private mode, a unit test's bare global) —
    // the default view is the safe answer.
    return true;
  }
}

export function setWriterView(on: boolean): void {
  try {
    if (on) localStorage.removeItem(KEY);
    else localStorage.setItem(KEY, "0");
  } catch {
    // silent: storage refused; the choice lasts for this window only.
  }
}
