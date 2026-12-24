p = '~/.cache/ksav-crew/w-scan/ksav/app/src/spans.ts'
s = open(p).read()

old_start = s.index('''  // From the last line start before the edit to the first line end after it.
  const oldEnd = old.length - q;''')
old_end = s.index('''  const win = scanThroughWasm(winText);''')
new = '''  // The window: the edit's lines, widened until no fact of the old scan crosses
  // either boundary — so a call spanning several lines (a table, a list) is
  // included whole, the way the old scanner's `safe` newlines did.
  const oldEnd = old.length - q;
  const lineStartAt = (pos: number): number =>
    pos === 0 ? 0 : old.lastIndexOf("\\n", pos - 1) + 1;
  const lineEndAfter = (exclusiveEnd: number): number => {
    const at = old.indexOf("\\n", Math.max(0, exclusiveEnd - 1));
    return at < 0 ? old.length : at + 1;
  };
  // Frames and close pairs end at their closer character (inclusive), so their
  // exclusive end is one past it; nodes include the trailing bracket the same way.
  const spansFacts: [number, number][] = [];
  for (const f of oldWire.frames) spansFacts.push([f.open, f.close + 1]);
  for (const [a, b] of oldWire.closes) spansFacts.push([a, b + 1]);
  for (const r of oldWire.comments) spansFacts.push([r.from, r.to]);
  for (const r of oldWire.strictComments) spansFacts.push([r.from, r.to]);
  for (const r of oldWire.raws) spansFacts.push([r.from, r.to]);
  for (const r of oldWire.strings) spansFacts.push([r.from, r.to]);
  for (const r of oldWire.contentGroups) spansFacts.push([r.from, r.to]);
  for (const h of oldWire.heads) spansFacts.push([h.from, h.nameTo]);
  for (const n of was.nodes) spansFacts.push([n.from, n.to]);

  let head = lineStartAt(p);
  let tail = lineEndAfter(oldEnd);
  for (let guard = 0; guard < 4096; guard++) {
    let earliest = -1;
    for (const [a, end] of spansFacts) {
      if (a < head && end > head && (earliest < 0 || a < earliest)) earliest = a;
    }
    if (earliest < 0) break;
    const next = lineStartAt(earliest);
    if (next >= head) break;
    head = next;
  }
  for (let guard = 0; guard < 4096; guard++) {
    let latest = -1;
    for (const [a, end] of spansFacts) {
      if (a < tail && end > tail && end > latest) latest = end;
    }
    if (latest < 0) break;
    const next = lineEndAfter(latest);
    if (next <= tail) break;
    tail = next;
  }
  if (head === 0 && tail === old.length) return null;

  const shift = delta;
  const insert = text.slice(p, text.length - q);
  const winText = old.slice(head, p) + insert + old.slice(oldEnd, tail);
  const reachesEnd = head + winText.length === text.length;

'''
s = s[:old_start] + new + s[old_end:]
open(p, 'w').write(s)
print("ok")
