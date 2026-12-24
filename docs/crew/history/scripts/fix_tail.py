p = '~/.cache/ksav-crew/w-scan/ksav/app/src/spans.ts'
s = open(p).read()
s = s.replace('''  let head = lineStartAt(p);
  let tail = lineEndAfter(oldEnd);''', '''  let head = lineStartAt(p);
  // The line the edit ends on: the next newline at or after the edit's end
  // (not the character before it, which may be the newline being deleted).
  const tailNewline = old.indexOf("\\n", oldEnd);
  let tail = tailNewline < 0 ? old.length : tailNewline + 1;''')
open(p, 'w').write(s)
print("ok")
