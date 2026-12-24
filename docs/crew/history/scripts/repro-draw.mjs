import { EditorState } from "~/.cache/ksav-crew/w-scan/ksav/app/node_modules/@codemirror/state/dist/index.js";
import { loadMany } from "~/.cache/ksav-crew/w-scan/ksav/app/tools/load.mjs";
import { table, list } from "~/.cache/ksav-crew/w-scan/ksav/app/tools/seferfixture.mjs";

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
  "#מדור_א[במדור]", "#הערתסיום[בסוף]", "#מעבר_עמוד", "#קו_מפריד\n",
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
const next = rng(8935);
spans.clearScanCache();
let state = EditorState.create({ doc });
spans.scan(doc);
for (let step = 0; step < 15; step++) {
  const before = state;
  const e = edit(state, next);
  state = state.update({ changes: e }).state;
  const text = state.doc.toString();
  const got = spans.scan(text);
  const want = spans.scanFromScratch(text);
  const same = JSON.stringify({ n: got.nodes.map((n) => [n.from, n.to, n.role, n.bodies.length]), f: got.frames, c: [...got.closes], g: got.contentGroups, cm: got.comments, rc: got.recoveryComments }) ===
    JSON.stringify({ n: want.nodes.map((n) => [n.from, n.to, n.role, n.bodies.length]), f: want.frames, c: [...want.closes], g: want.contentGroups, cm: want.comments, rc: want.recoveryComments });
  console.log("step", step, "edit", JSON.stringify(e), "scan same", same);
  if (!same) {
    const a = got.nodes.map((n) => [n.from, n.to, n.role]);
    const b = want.nodes.map((n) => [n.from, n.to, n.role]);
    for (let i = 0; i < Math.max(a.length, b.length); i++) {
      if (JSON.stringify(a[i]) !== JSON.stringify(b[i])) { console.log(" first node diff at", i, "got", a[i], "want", b[i]); break; }
    }
    process.exit(0);
  }
}
