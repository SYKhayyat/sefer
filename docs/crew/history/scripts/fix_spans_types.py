p = '~/.cache/ksav-crew/w-scan/ksav/app/src/spans.ts'
s = open(p).read()
s = s.replace('''/** The wire facts each scan was assembled from, when the engine supplied them. */
const WIRE_OF = new WeakMap<Scan, ScanWire>();''', '''/** Version-one service facts. All offsets are JavaScript UTF-16 positions. */
export interface ScanWire extends Delimiters {
  version: 1;
  text_length: number;
  strictComments: Comment[];
  raws: Comment[];
  strings: Group[];
  contentGroups: Group[];
  closes: [number, number][];
  heads: Head[];
  frames: Frame[];
}

/** The wire facts each scan was assembled from, when the engine supplied them. */
const WIRE_OF = new WeakMap<Scan, ScanWire>();''')
s = s.replace('''type AssemblyLex = Pick<
  Lex,
  "comments" | "raws" | "strings" | "contentGroups" | "closes" | "heads" | "frames"
> & {
};''', '''interface AssemblyLex {
  comments: Comment[];
  raws: Comment[];
  strings: Group[];
  contentGroups: Group[];
  closes: Map<number, number>;
  heads: Head[];
  frames: Frame[];
}''')
open(p, 'w').write(s)
print("ok")
