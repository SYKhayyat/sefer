// frames: outermost first. each: (level, rules: (kind: (key: val)))
#let base = (level: 0, rules: (:))
#let st = state("frames", (base,))
#let shipped = (note: (size: 10, color: "black", gap: 2), item: (size: 11))
#let put(f, kind, named) = { let f = f; let r = f.rules.at(kind, default: (:)); for (k, v) in named { r.insert(k, v) }; f.rules.insert(kind, r); f }
#let settings(kind, scope: "book", ..o) = st.update(fs => {
  let fs = fs
  if scope == "book" { fs.at(0) = put(fs.at(0), kind, o.named()) }
  else { fs.at(-1) = put(fs.at(-1), kind, o.named()) }
  fs })
#let resolve(fs, chain, own, key) = {
  let names = chain.map(c => c.name)
  for f in fs { for n in names.rev() { let r = f.rules.at(n, default: (:)); if r.at("force", default: false) and key in r { return (r.at(key), "forced " + n + "@" + str(f.level)) } } }
  if key in own { return (own.at(key), "own") }
  for c in chain {
    for f in fs.rev() { let r = f.rules.at(c.name, default: (:)); if key in r { return (r.at(key), c.name + "@" + str(f.level)) } }
    if key in c.diff { return (c.diff.at(key), "definition of " + c.name) }
  }
  for c in chain { let s = shipped.at(c.name, default: (:)); if key in s { return (s.at(key), "shipped " + c.name) } }
  (none, "unset")
}
#let inside(body) = { st.update(fs => fs + ((level: "in", rules: (:)),)); body; st.update(fs => fs.slice(0, -1)) }
#let note(body, _chain: (), ..o) = {
  let chain = _chain + ((name: "note", diff: (:)),)
  context { let fs = st.get(); [#metadata((body.text, resolve(fs, chain, o.named(), "size"), resolve(fs, chain, o.named(), "color")))<r>] }
}
#let item(body) = inside(body)
#let kind(name, like: none, ..d) = (..a) => { let n = a.named(); let c = n.remove("_chain", default: ()); like(..a.pos(), ..n, _chain: c + ((name: name, diff: d.named()),)) }
#show heading: it => { st.update(fs => { let k = fs.filter(f => type(f.level) == str or f.level < it.level); k + ((level: it.level, rules: (:)),) }); it }

#let haga = kind("haga", like: note, color: "red")
#let small = kind("small", like: haga, size: 7)
#note[n0] #haga[h0] #small[s0]
#settings("note", size: 9)
#note[n1] #haga[h1] #small[s1]
= A
#settings("note", scope: "here", size: 8)
#note[n2] #haga[h2] #small[s2] #note(size: 20)[own]
== A.1
#haga[h3]
#item[ #settings("haga", scope: "here", size: 5) #haga[h4] #item[#haga[h5]] ]
#haga[h6]
= B
#haga[h7]
#settings("note", size: 6, force: true)
#small[s8] #note(size: 20)[own9]
= C
#settings("note", size: 9, force: false)
#settings("haga", size: 7)
#settings("note", scope: "here", size: 8)
#haga[q-plain]
= D
#settings("note", scope: "here", size: 8, force: true)
#haga[q-force]
= E
#haga[q-after]
