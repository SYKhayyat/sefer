import { EditorState } from "~/.cache/ksav-crew/w-scan/ksav/app/node_modules/@codemirror/state/dist/index.js";
import { loadMany } from "~/.cache/ksav-crew/w-scan/ksav/app/tools/load.mjs";
import { table, list } from "~/.cache/ksav-crew/w-scan/ksav/app/tools/seferfixture.mjs";
import { serviceOf } from "~/.cache/ksav-crew/w-scan/ksav/app/tools/scanwire.mjs";

const spans = await loadMany(["spans"]).then((m) => m.spans);
function rng(seed) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s >>> 8;
  };
}
const WHOLE = [
  "א", "ב", "מילה ", " ", "\n", "\n\n",
  "#הדגשה[מודגש]", "#גמרא[ברכות][ב.]", "#הערה[עיין שם]", "#הערה[חיצונית #הערה[פנימית] עוד]",
  "#מדור_א[במדור]", "#העתסיום[בסוף]", "#מעבר_עמוד", "#קו_מפריד\n",
  " // הערה לעצמי\n", "/* חסום\nעוד */", "\n#כותרת2[סימן חדש]\n", "רש\"י ",
  `\n${table(2)}\n`, `\n${list(2)}\n`, "\n#רשימה(\n  פריט[א #הערה[ברשימה]],\n)\n",
  '#הערה_בשם("ד1")', '\n#גוף_הערה("ד1")[גוף נדחה]\n',
];
const HALVES = ["#הערה[", "]", "#רשימה(", ")", "[", "/*", "*/"];
function edit(state, next) {
  const text = state.doc.toString();
  const s = spans.scan(text);
  const kind = next() % 10;
  const anywhere = () => next() % (text.length + 1);
  const lineStart = () => state.doc.line(1 + (next() % state.doc.lines)).from;
  const piece = () => WHOLE[next() % WHOLE.length];
  if (kind <= 2) return { from: anywhere(), insert: piece() };
  if (kind === 3) return { from: lineStart(), insert: piece() };
  if (kind === 4 && s.roots.length) {
    const n = s.roots[next() % s.roots.length];
    return { from: n.from, to: n.to, insert: next() % 2 ? "" : piece() };
  }
  if (kind === 5) {
    const line = state.doc.line(1 + (next() % state.doc.lines));
    if (next() % 2 && line.to < text.length) return { from: line.to, to: line.to + 1 };
    return { from: line.from, to: Math.min(text.length, line.to + 1) };
  }
  if (kind === 6) return { from: next() % 3 === 0 ? 0 : text.length, insert: piece() };
  if (kind === 7) return { from: anywhere(), insert: HALVES[next() % HALVES.length] };
  const from = anywhere();
  return { from, to: Math.min(text.length, from + (next() % 4)), insert: next() % 2 ? "א" : "" };
}

const doc = Array.from({ length: 90 }, (_, i) => `#כותרת1[${i}]\n\n${table(3)}\n${list(3)}\nשורה ${i} #הערה[בשורה ${i}] סוף.\n`).join("\n");
const next = rng(24773);
spans.clearScanCache();
let state = EditorState.create({ doc });
spans.scan(doc);
let edits = [];
for (let step = 0; step <= 9; step++) {
  const oldText = state.doc.toString();
  const e = edit(state, next);
  edits.push(e);
  if (step === 9) {
    const from = e.from, to = e.to ?? e.from;
    console.log("step9 edit", e);
    console.log("old len", oldText.length, "at context", JSON.stringify(oldText.slice(from - 60, from + 60)));
    console.log("line start before from", oldText.lastIndexOf("\n", from - 1) + 1);
    console.log("line around:", JSON.stringify(oldText.slice(oldText.lastIndexOf("\n", from - 1) + 1, oldText.indexOf("\n", to) + 1)));
    const oldWire = serviceOf(spans.scanFromScratch(oldText));
    const crosses = (a, b) => a < to + 5 && b > from;
    // find facts near 6300..6600
    console.log("frames near:", oldWire.frames.filter((f) => f.open < 6600 && f.close > 6300).slice(0, 8));
    console.log("heads near:", oldWire.heads.filter((h) => h.from < 6600 && h.nameTo > 6300).slice(0, 8));
    console.log("groups near:", oldWire.contentGroups.filter((g) => g.from < 6600 && g.to > 6300).slice(0, 8));
    console.log("nodes near:", spans.scanFromScratch(oldText).nodes.filter((n) => n.from < 6600 && n.to > 6300).map((n) => [n.from, n.to, n.name]));
  }
  state = state.update({ changes: e }).state;
}
