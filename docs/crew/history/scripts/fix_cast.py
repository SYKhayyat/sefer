p = '~/.cache/ksav-crew/w-scan/ksav/app/src/lexwasm.ts'
s = open(p).read()
old = '''function exportsOf(instance: WebAssembly.Instance): LexExports {
  const ex = instance.exports as unknown as Partial<LexExports>;
  if (typeof ex.ksav_reserve !== "function" || typeof ex.ksav_scan !== "function" ||
      typeof ex.ksav_result_ptr !== "function" ||
      !(ex.memory instanceof WebAssembly.Memory)) {
    throw new Error("lexwasm: the module does not export the ksav_lex ABI");
  }
  if (ex.ksav_lex_abi?.() !== 3) throw new Error("lexwasm: unexpected lexer ABI version");
  return ex as LexExports;
}'''
new = '''function exportsOf(instance: WebAssembly.Instance): LexExports {
  // The module's exports are checked by name below; typing them as the ABI
  // shape beside the DOM's own index signature is what lets the check and the
  // calls read the same object.
  const ex = instance.exports as WebAssembly.Exports & Partial<LexExports>;
  if (typeof ex.ksav_reserve !== "function" || typeof ex.ksav_scan !== "function" ||
      typeof ex.ksav_result_ptr !== "function" ||
      !(ex.memory instanceof WebAssembly.Memory)) {
    throw new Error("lexwasm: the module does not export the ksav_lex ABI");
  }
  if (ex.ksav_lex_abi?.() !== 3) throw new Error("lexwasm: unexpected lexer ABI version");
  return ex as LexExports;
}'''
assert old in s
s = s.replace(old, new)
open(p, 'w').write(s)
print("ok")
