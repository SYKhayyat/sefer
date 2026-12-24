p = '~/.cache/ksav-crew/w-scan/ksav/app/src/delimits.ts'
s = open(p).read().replace('export function delimsOfLex(', 'function delimsOfLex(')
open(p, 'w').write(s)
p = '~/.cache/ksav-crew/w-scan/ksav/app/src/lexwasm.ts'
s = open(p).read().replace("/** The fixed header's length in words. */\nexport const LEX_HEADER_WORDS = 24;",
                           "/** The fixed header's length in words. */\nconst LEX_HEADER_WORDS = 24;")
open(p, 'w').write(s)
print("ok")
