root = '~/.cache/ksav-crew/w-scan/'

# spans.ts rescan safety: include node bounds, and frames/closes include their closer char
p = root + 'ksav/app/src/spans.ts'
s = open(p).read()
old = '''  const crosses = (a: number, b: number): boolean =>
    a < tail && b > head && !(a >= head && b <= tail);
  const unsafe =
    oldWire.frames.some((f) => crosses(f.open, f.close)) ||
    oldWire.comments.some((r) => crosses(r.from, r.to)) ||
    oldWire.strictComments.some((r) => crosses(r.from, r.to)) ||
    oldWire.raws.some((r) => crosses(r.from, r.to)) ||
    oldWire.strings.some((r) => crosses(r.from, r.to)) ||
    oldWire.contentGroups.some((r) => crosses(r.from, r.to)) ||
    oldWire.closes.some(([a, b]) => crosses(a, b)) ||
    oldWire.heads.some((h) => crosses(h.from, h.nameTo));
  if (unsafe) return null;'''
new = '''  const crosses = (a: number, b: number): boolean =>
    a < tail && b > head && !(a >= head && b <= tail);
  // A frame's `close` and a close pair's end are the closer character's own
  // position, so a closer standing at `head` is inside the window and the fact
  // crosses it. Nodes include their trailing body/argument bracket the same way.
  const unsafe =
    oldWire.frames.some((f) => crosses(f.open, f.close + 1)) ||
    oldWire.comments.some((r) => crosses(r.from, r.to)) ||
    oldWire.strictComments.some((r) => crosses(r.from, r.to)) ||
    oldWire.raws.some((r) => crosses(r.from, r.to)) ||
    oldWire.strings.some((r) => crosses(r.from, r.to)) ||
    oldWire.contentGroups.some((r) => crosses(r.from, r.to)) ||
    oldWire.closes.some(([a, b]) => crosses(a, b + 1)) ||
    oldWire.heads.some((h) => crosses(h.from, h.nameTo)) ||
    was.nodes.some((n) => crosses(n.from, n.to));
  if (unsafe) return null;'''
assert old in s
s = s.replace(old, new)
open(p, 'w').write(s)

# engine scandoc: same rule
p = root + 'ksav/engine/src/scandoc.rs'
s = open(p).read()
old = '''    if old.frames.iter().any(|f| crosses(f.open, f.close)) {
        return false;
    }'''
new = '''    // A frame's `close` and a close pair's end are the closer character itself,
    // so one standing at `head` is inside the window and the fact crosses it.
    if old.frames.iter().any(|f| crosses(f.open, f.close + 1)) {
        return false;
    }'''
assert old in s
s = s.replace(old, new)
s = s.replace('''    if old.closes.iter().any(|&(a, b)| crosses(a, b)) {
        return false;
    }''', '''    if old.closes.iter().any(|&(a, b)| crosses(a, b + 1)) {
        return false;
    }''')
open(p, 'w').write(s)

# scanincremental test's fake engine: same rule
p = root + 'ksav/app/test/scanincremental.test.mjs'
s = open(p).read()
old = '''  const crosses = (a, b) => a < tail && b > head && !(a >= head && b <= tail);
  const safe =
    !oldWire.frames.some((f) => crosses(f.open, f.close)) &&
    !oldWire.comments.some((r) => crosses(r.from, r.to)) &&
    !oldWire.strictComments.some((r) => crosses(r.from, r.to)) &&
    !oldWire.raws.some((r) => crosses(r.from, r.to)) &&
    !oldWire.strings.some((r) => crosses(r.from, r.to)) &&
    !oldWire.contentGroups.some((r) => crosses(r.from, r.to)) &&
    !oldWire.closes.some(([a, b]) => crosses(a, b)) &&
    !oldWire.heads.some((h) => crosses(h.from, h.nameTo));'''
new = '''  const crosses = (a, b) => a < tail && b > head && !(a >= head && b <= tail);
  const safe =
    !oldWire.frames.some((f) => crosses(f.open, f.close + 1)) &&
    !oldWire.comments.some((r) => crosses(r.from, r.to)) &&
    !oldWire.strictComments.some((r) => crosses(r.from, r.to)) &&
    !oldWire.raws.some((r) => crosses(r.from, r.to)) &&
    !oldWire.strings.some((r) => crosses(r.from, r.to)) &&
    !oldWire.contentGroups.some((r) => crosses(r.from, r.to)) &&
    !oldWire.closes.some(([a, b]) => crosses(a, b + 1)) &&
    !oldWire.heads.some((h) => crosses(h.from, h.nameTo));'''
assert old in s
s = s.replace(old, new)
open(p, 'w').write(s)
print("ok")
