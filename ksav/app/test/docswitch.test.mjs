// A document switch that fails must not switch saving off for the session.
//
// `openDoc` sets `runtime.switching` while it moves the window from one sefer
// to another, and both `save.scheduleSave` and `save.saveNow` return early
// while it is set. The flag was cleared on the ordinary path and nowhere else,
// so a throw in the middle of a switch — a full store refusing the layout
// write, a view that cannot take the arriving state — left it `true` for the
// rest of the session. From then on every keystroke scheduled no save, and a
// manual Save returned the resolved queue promise, so the status line said
// saved while nothing was written.

import { check, installChrome, ok } from "./harness.mjs";
import { EditorState } from "@codemirror/state";
import * as runtime from "../.tmp-test/runtime.mjs";
import * as docs from "../.tmp-test/docs.mjs";
import * as save from "../.tmp-test/save.mjs";
import * as docswitch from "../.tmp-test/docswitch.mjs";
import * as opendocs from "../.tmp-test/opendocs.mjs";

const viewOf = (text) => ({
  state: EditorState.create({ doc: text }),
  dispatch() {},
  focus() {},
  scrollDOM: { scrollTop: 0 },
  setState(s) {
    this.state = s;
  },
});

export async function run() {
  const chrome = installChrome({ document: { head: { append() {} } } });
  try {
    await docs.init("start", "untitled");
    const a = await docs.createDoc("א", "שלום");
    const b = await docs.createDoc("ב", "עולם");
    runtime.setCurrentDoc(a);
    runtime.setSwitching(false);
    runtime.setView(viewOf("שלום"));
    // The one point in the middle of a switch where a throw is easy to cause
    // from here; a storage failure at `rememberLayout` a few lines earlier
    // leaves exactly the same state behind.
    docswitch.wireDocswitch({
      makeState: (body) => EditorState.create({ doc: body }),
      syncGlobals: () => {
        throw new Error("boom");
      },
    });
    let threw = null;
    try {
      await docswitch.openDoc(b.id);
    } catch (e) {
      threw = e;
    }
    ok("the switch failed in the middle, as this test made it", threw !== null);
    check("…and saving is not left switched off", runtime.switching, false);

    // The consequence, stated as the writer meets it: the next save reports
    // success and stores nothing.
    runtime.setCurrentDoc(a);
    runtime.setView(viewOf("מה שכתבתי עכשיו"));
    const saved = await save.saveNow();
    check("a save after a failed switch still lands", (await docs.getDoc(a.id)).body, "מה שכתבתי עכשיו");
    ok("…and answers the truth rather than a silent true", saved === true);

    // ------------------------------------------------ typing during a switch
    //
    // `openDoc` stashes the view, then awaits the layout write before it
    // replaces the view with the arriving document (#104). A keystroke that
    // lands inside that await is in the live view and not in the stash, and
    // saving is switched off while the switch is in flight. The text was then
    // gone: neither in the open set nor on screen.
    {
      runtime.setSwitching(false);
      runtime.setCurrentDoc(a);
      opendocs.reset();
      opendocs.put({ id: a.id, state: null, scrollTop: 0 });
      opendocs.put({ id: b.id, state: null, scrollTop: 0 });
      opendocs.focus(a.id);
      const view = viewOf("שלום");
      runtime.setView(view);
      docswitch.wireDocswitch({
        makeState: (body) => EditorState.create({ doc: body }),
        syncGlobals: () => {},
      });
      const switching = docswitch.openDoc(b.id);
      // Wait until the switch has set its flag — after `stashFocused`, while it
      // is awaiting `docs.rememberLayout`.
      while (!runtime.switching) await new Promise((r) => setImmediate(r));
      // The keystroke, as the editor's update listener delivers it: the view
      // holds the new text and asks for a save, which stands down because the
      // switch is in flight.
      view.setState(EditorState.create({ doc: "שלום!" }));
      save.scheduleSave();
      await switching;
      const left = opendocs.opened(a.id);
      check(
        "text typed during the switch stays in the document it was typed in",
        left?.state?.doc.toString(),
        "שלום!",
      );
      // …and it reaches storage, not only the open set: the keystroke could
      // not schedule its own save while the switch was in flight.
      await save.flushSaves();
      check("…and is written to that document's record", (await docs.getDoc(a.id)).body, "שלום!");
    }

    // ------------------------------------------- the store moved under a tab
    //
    // A note filed into an open companion (or a save in a second window) writes
    // the record while the tab still holds the older state. Switching to it
    // showed the old text, and the next save wrote it over the newer one.
    {
      runtime.setSwitching(false);
      const c = await docs.createDoc("ג", "ישן");
      const d = await docs.createDoc("ד", "אחר");
      runtime.setCurrentDoc(d);
      opendocs.reset();
      opendocs.put({ id: c.id, state: EditorState.create({ doc: "ישן" }), scrollTop: 0 });
      opendocs.put({ id: d.id, state: null, scrollTop: 0 });
      opendocs.focus(d.id);
      runtime.setView(viewOf("אחר"));
      await docs.appendToBody(c.id, "הערה");
      try {
        await docswitch.openDoc(c.id);
      } catch {
        // The chrome after the switch is not wired here; the state is what is asked.
      }
      check(
        "the tab shows what the store holds",
        opendocs.opened(c.id)?.state?.doc.toString(),
        "ישן\nהערה\n",
      );
      check(
        "…and the replaced text is in the history",
        (await docs.latestSnapshot(c.id))?.body,
        "ישן",
      );
    }
  } finally {
    runtime.setSwitching(false);
    chrome.restore();
  }
}
