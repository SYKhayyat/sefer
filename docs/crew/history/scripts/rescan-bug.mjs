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

function plain(scan) {
  return JSON.stringify({
    text: scan.text,
    nodes: scan.nodes.map((n) => [n.from, n.to, n.name, n.hash, n.ctx, n.depth, n.role, n.bodies.map((b) => [b.from, b.to]), n.args && [n.args.from, n.args.to]]),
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
for (const seed of [1, 2, 3, 4, 5]) {
  const next = rng(seed * 7919 + "tables and lists".length + 1000);
  spans.clearScanCache();
  let text = doc;
  spans.scan(text);
  for (let step = 0; step < 80; step++) {
    const kind = next() % 10;
    const anywhere = () => next() % (text.length + 1);
    const piece = () => WHOLE[next() % WHOLE.length];
    let edit;
    if (kind <= 2) edit = { from: anywhere(), insert: piece() };
    else if (kind === 7) { const from = anywhere(); edit = { from, insert: HALVES[next() % HALVES.length] }; }
    else { const from = anywhere(); edit = { from, to: Math.min(text.length, from + (next() % 4)), insert: next() % 2 ? "א" : "" }; }
    const newText = text.slice(0, edit.from) + edit.insert + text.slice(edit.to ?? edit.from);
    const got = spans.scan(newText);
    const want = spans.scanFromScratch(newText);
    const a = plain(got), b = plain(want);
    if (a !== b) {
      let i = 0; while (i < a.length && a[i] === b[i]) i++;
      console.log("MISMATCH seed", seed, "step", step, "edit", JSON.stringify(edit).slice(0, 120));
      console.log(" got :", a.slice(Math.max(0, i - 120), i + 120));
      console.log(" want:", b.slice(Math.max(0, i - 120), i + 120));
      process.exit(1);
    }
    text = newText;
  }
  console.log("seed", seed, "ok");
}
