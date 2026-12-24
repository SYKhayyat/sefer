// Groups on top of kinds. Order: force > own > groups (list order, then up through the group's parent) > kinds > shipped.
#let st = state("frames", ((level: 0, rules: (:)),))
#let gst = state("groups", (:))          // name -> (within: none|name, order: int)
#let shipped = (note: (size: 10, color: "black", place: "foot"), quote: (size: 11, color: "black", place: "text"))
#let put(f, k, named) = { let f = f; let r = f.rules.at(k, default: (:)); for (a, b) in named { r.insert(a, b) }; f.rules.insert(k, r); f }
#let settings(k, scope: "book", ..o) = st.update(fs => { let fs = fs; let i = if scope == "book" { 0 } else { -1 }; fs.at(i) = put(fs.at(i), k, o.named()); fs })
#let group(name, within: none, ..o) = { gst.update(g => { let g = g; g.insert(name, (within: within, order: g.len())); g }); settings("g:" + name, ..o) }
#let chain-of(g, name) = { let out = (); let at = name; while at != none { if at in out { panic("cycle " + at) }; out.push(at); at = g.at(at, default: (within: none)).within }; out }
#let resolve(fs, g, groups, kinds, own, key) = {
  // The list as the writer sees it: a group's children stand indented under it.
  // Each named group is followed by its parents, before the next named group.
  let path = n => chain-of(g, n).rev().map(x => g.at(x, default: (order: 9999)).order)
  let before = (a, b) => { for (x, y) in a.zip(b) { if x != y { return x < y } }; a.len() >= b.len() }
  let ordered = ()
  for n in groups.dedup() { let i = 0; while i < ordered.len() and before(path(ordered.at(i)), path(n)) { i += 1 }; ordered.insert(i, n) }
  let gc = ()
  for n in ordered { for x in chain-of(g, n) { if x not in gc { gc.push(x) } } }
  let cands = gc.map(n => (k: "g:" + n, diff: (:))) + kinds.map(k => (k: k.name, diff: k.diff))
  for f in fs { for c in cands.rev() { let r = f.rules.at(c.k, default: (:)); if r.at("force", default: false) and key in r { return (r.at(key), "forced " + c.k) } } }
  if key in own { return (own.at(key), "own") }
  for c in cands { for f in fs.rev() { let r = f.rules.at(c.k, default: (:)); if key in r { return (r.at(key), c.k + "@" + str(f.level)) } }; if key in c.diff { return (c.diff.at(key), "def " + c.k) } }
  for k in kinds { let s = shipped.at(k.name, default: (:)); if key in s { return (s.at(key), "shipped " + k.name) } }
  (none, "unset")
}
#let as-arr(x) = if x == none { () } else if type(x) == array { x } else { (x,) }
#let prim(name) = (body, _chain: (), group: none, ..o) => {
  let kinds = _chain + ((name: name, diff: (:)),)
  let gs = as-arr(group) + kinds.map(k => as-arr(k.diff.at("group", default: none))).flatten()
  context { let fits = k => not (k == "place" and name == "quote"); let r = k => if not fits(k) { (shipped.at(name).at(k), "does not fit a " + name) } else { resolve(st.get(), gst.get(), gs, kinds, o.named(), k) }; [#metadata((body.text, r("size"), r("place"), r("color")))<r>] }
}
#let note = prim("note")
#let quote_ = prim("quote")
#let kind(name, like: none, ..d) = (..a) => { let n = a.named(); let c = n.remove("_chain", default: ()); like(..a.pos(), ..n, _chain: c + ((name: name, diff: d.named()),)) }
#show heading: it => { st.update(fs => fs.filter(f => f.level < it.level) + ((level: it.level, rules: (:)),)); it }

#group("sources", size: 7, place: "region S")
#group("editor", color: "blue", size: 12)
#group("rishonim", within: "sources", color: "brown")
#let haga = kind("haga", like: note, group: "sources")
#note[plain] #note(group: "sources")[note-S] #quote_(group: "sources")[quote-S]
#note(group: ("editor", "sources"))[both-ES]
#note(group: "rishonim")[nested]
#note(group: ("rishonim", "editor"))[nested+E]
#haga[kind-in-S] #haga(group: "editor")[kind-in-S+E]
#note(group: "sources", size: 20)[own]
#note(group: "typo")[undeclared]
= ch
#settings("note", scope: "here", size: 8)
#note[ch-plain] #note(group: "sources")[ch-S]
#settings("g:sources", scope: "here", size: 6)
#note(group: "sources")[ch-S6]
= ch2
#settings("note", scope: "here", size: 8, force: true)
#note(group: "sources", size: 20)[ch2-force]
= ch3
#note(group: "sources")[ch3-S]
