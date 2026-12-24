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

function plain(scan) {
  const at = new Map(scan.nodes.map((n, i) => [n, i]));
  return JSON.stringify({
    nodes: scan.nodes.map((n) => [n.from, n.to, n.name, n.bodies, n.args, n.role, n.level, n.titleGroups, n.cols, n.listKind]),
    roots: scan.roots.map((n) => n.from),
    comments: scan.comments,
    recovery: scan.recoveryComments,
    delims: scan.delims,
    raws: scan.raws,
    strings: scan.strings,
    groups: scan.contentGroups,
    closes: [...scan.closes],
    frames: scan.frames,
  });
}

const doc = Array.from({ length: 90 }, (_, i) => `#כותרת1[${i}]\n\n${table(3)}\n${list(3)}\nשורה ${i} #הערה[בשורה ${i}] סוף.\n`).join("\n");
const next = rng(8935);
spans.clearScanCache();
let state = EditorState.create({ doc });
spans.scan(doc);
for (let i = 0; i < 30; i++) {
  const before = state;
  const beforeScan = spans.scan(before.doc.toString());
  const e = edit(state, next);
  state = state.update({ changes: e }).state;
  let afterScan = spans.scan(state.doc.toString());
  let kept = spans.editBetween(beforeScan, afterScan) !== null;
  if (!kept) {
    const oldText = before.doc.toString();
    const text = state.doc.toString();
    state = state.update({ changes: { from: 0, to: text.length, insert: oldText } }).state;
    afterScan = spans.scan(state.doc.toString());
  }
  const want = spans.scanFromScratch(state.doc.toString());
  const same = plain(afterScan) === plain(want);
  console.log("step", i, "edit", JSON.stringify(e).slice(0, 80), "kept", kept, "scanSame", same);
  if (!same) {
    const a = plain(afterScan), b = plain(want);
    let k = 0; while (k < a.length && a[k] === b[k]) k++;
    console.log(" got :", a.slice(Math.max(0, k - 150), k + 150));
    console.log(" want:", b.slice(Math.max(0, k - 150), k + 150));
    break;
  }
}
