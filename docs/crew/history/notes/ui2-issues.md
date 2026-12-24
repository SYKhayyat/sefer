# #460 UAT: the glilah arrangement is confusing — point to one or none it follows, and click to the corresponding part

UAT finding: the whole glilah meshutefes etc. is confusing. There should be a way to just have it point to one column, or to none it follows. And there should be a way to click and get to the corresponding part on a box, even if it does not follow. (Same feedback as filed on the girsa repo.)



# #273 A `printed` box mode: the engine's own PDF beside the Typst preview

BACKENDS.md step 4 planned a preview-source setting (\`previewSource: typst | engine\`). A box mode is the better shape: a \`printed\` mode, beside \`preview\` and \`emitted\`, showing the last \`/build\` PDF of the document's own engine. With it, a writer can put the Typst draft and the LuaLaTeX print side by side rather than toggling a global setting.

**What blocks it:** the app has no PDF renderer. The preview draws Typst's SVG pages. WebKitGTK (the Linux shell) has no built-in PDF viewer, so \`<embed>\` is not an option there.

**Options:**
1. Rasterize or vectorize in the engine: PDF → SVG pages (for example with hayro), answered on \`/build\` as \`pages_svg\`, like \`/compile\`. The preview's page drawing, jump and zoom then work unchanged. This works on wasm too.
2. pdf.js in the app. It is a large dependency, and it gives a second page renderer to keep in step with the first.

Option 1 is preferred: one page renderer, and the same \`pages_svg\` contract.

**Also:** rebuild on a debounce while the box is open (cancelling the previous build, which \`/build\` already does), and show the mode-line engine chip the emitted box has.



