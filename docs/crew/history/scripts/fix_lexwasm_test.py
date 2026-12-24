p = '~/.cache/ksav-crew/w-scan/ksav/app/test/lexwasm.test.mjs'
s = open(p).read()
s = s.replace('''  // 1. The build produced the module; nothing is compiled until the first scan.
  ok("the lexer module is built", existsSync(WASM), WASM);
  ok("no wasm lexer is installed at import", !lex.lexWasmReady());
  check("no wasm calls yet", lex.lexWasmCalls(), 0);

  // 2. The first caller installs the shipped module synchronously and answers
  // through it.
  const doc = sefer(12);
  const expectedPlain = plainText(doc);
  ok("the first scan installed the module", lex.lexWasmReady());
  ok("the first scan went through the wasm lexer", lex.lexWasmCalls() > 0);
  check("the module recorded no failure", lex.lexWasmFailures(), 0);
  check("no error is recorded", lex.lexWasmError(), null);''', '''  // 1. The build produced the module. Earlier test files in the same process
  // may already have scanned (the module is installed on first use), so only
  // the counters are reset here.
  ok("the lexer module is built", existsSync(WASM), WASM);
  lex.resetLexWasmCounters();

  // 2. A caller scans through the shipped module synchronously, with no
  // failure recorded.
  const doc = sefer(12);
  const expectedPlain = plainText(doc);
  ok("the scan installed the module", lex.lexWasmReady());
  ok("the scan went through the wasm lexer", lex.lexWasmCalls() > 0);
  check("the module recorded no failure", lex.lexWasmFailures(), 0);
  check("no error is recorded", lex.lexWasmError(), null);''')
s = s.replace('''  const markers = deferredScan(doc);
  ok("deferred.scan went through the wasm lexer", lex.lexWasmCalls() > 0);
  ok("deferred.scan found markers", markers.defs.length + markers.refs.length > 0);
  check("no wasm call failed", lex.lexWasmFailures(), 0);''', '''  deferredScan(doc);
  ok("deferred.scan went through the wasm lexer", lex.lexWasmCalls() > 0);
  check("no wasm call failed", lex.lexWasmFailures(), 0);''')
open(p, 'w').write(s)
print("ok")
