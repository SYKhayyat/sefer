// What a copy puts on the clipboard: formatted HTML and clean text with no
// markup in either, and the source carried beside them for a paste back.

import { check, ok, notOk } from "./harness.mjs";
import { rendered, carry, carried, fragment, setupOf } from "../.tmp-test/cliptext.mjs";

const plain = (src) => rendered(src).plain;
const html = (src) => rendered(src).html;

export async function run() {
  check("a mark leaves only its words", plain("אלף #הדגשה[בית] גימל"), "אלף בית גימל");
  check("and is bold in HTML", html("אלף #הדגשה[בית] גימל"), "<p>אלף <b>בית</b> גימל</p>");
  check("the English spelling too", html("a #bold[b]"), "<p>a <b>b</b></p>");
  check("nested marks", html("#הדגשה[א #נטוי[ב]]"), "<p><b>א <i>ב</i></b></p>");
  check("escapes are the character", plain("\\#הדגשה \\[x\\]"), "#הדגשה [x]");
  check("markup characters are escaped in HTML", html("a \\< b & c"), "<p>a &lt; b &amp; c</p>");
  check("a blank line is a paragraph", html("א\n\nב"), "<p>א</p>\n<p>ב</p>");
  check("and a single newline a space", plain("א\nב"), "א ב");
  check("a line break", plain("א\\\nב"), "א\nב");
  check("comments are not copied", plain("א // הערה פנימית\nב"), "א ב");
  check("a heading", html("#כותרת2[שער]"), "<h2>שער</h2>");
  check("a markup heading", html("== Title"), "<h2>Title</h2>");
  check("a list", html("#רשימה(\n  פריט[א],\n  פריט[ב],\n)"), "<ul><li>א</li><li>ב</li></ul>");
  check("a list as text", plain("#ממוספרת(פריט[א], פריט[ב])"), "1. א\n2. ב");
  check("a marker list", html("- a\n- b"), "<ul><li>a</li><li>b</li></ul>");
  check(
    "a table",
    html("#טבלה(עמודות: 2, תא[א], תא[ב], תא[ג], תא[ד])"),
    "<table border=\"1\"><tr><td>א</td><td>ב</td></tr><tr><td>ג</td><td>ד</td></tr></table>",
  );
  check("a footnote as text", plain("מלה#הערה[הסבר] סוף"), "מלה (הסבר) סוף");
  ok("a footnote in HTML keeps its body", html("מלה#הערה[הסבר]").includes("הסבר") && html("מלה#הערה[הסבר]").includes("<sup>"));
  check("a declaration prints nothing", plain("#ערוץ(\"צד\", מיקום: \"צד\")\nא"), "א");
  check("a citation prints its words", plain("#ציון(\"ברכות ב\")"), "ברכות ב");
  check("settings calls print nothing", plain("#הגדרות_כותרת2(גודל: 14)\nא"), "א");
  check("let statements print nothing", plain("#let x = [a]\nא"), "א");
  check("an unknown call keeps its words", plain("#מסגרת_כלשהי[א]"), "א");
  check("alignment", html("#מרכז[א]"), "<div style=\"text-align:center\"><p>א</p></div>");
  check("direction", html("#משמאל_לימין[a]"), "<div dir=\"ltr\"><p>a</p></div>");
  notOk("no markup at all", /[#\[\]]/.test(plain("#כותרת1[א]\n\n#הדגשה[ב] #רשימה(פריט[ג])#הערה[ד]")));

  // A deferred note's body is elsewhere in the document; it comes along.
  const doc = "#let y = 1\n\nאלף#הערה_בשם(\"1\") בית\n\n#גוף_הערה(\"1\")[גוף ההערה]\n";
  const at = doc.indexOf("אלף");
  const frag = fragment(doc, doc.slice(at, doc.indexOf(" בית")));
  check("a selected marker brings its note", rendered(frag).plain, "אלף (גוף ההערה)");
  check("setup statements are found", setupOf(doc), ["#let y = 1"]);
  check("a selection inside a body keeps its words", rendered(fragment(doc, "#גוף_הערה(\"1\")[גוף]")).plain, "גוף");

  // The source travels in the HTML, and only this install's is taken back.
  const source = "#הדגשה[\"א\"]\n\nב & <c>";
  const made = carry(source, rendered(source));
  notOk("no markup in the clipboard's text", made.plain.includes("#"));
  const bag = (type, value) => ({ getData: (t) => (t === type ? value : "") });
  check("back from HTML", carried(bag("text/html", made.html))?.source, source);
  check("back from the private type", carried(bag(made.type, made.data))?.source, source);
  check("a foreign page's source is refused", carried(bag(made.type, JSON.stringify({ k: "no", s: "#x" }))), null);
  check("ordinary HTML carries none", carried(bag("text/html", "<p>a</p>")), null);
}
