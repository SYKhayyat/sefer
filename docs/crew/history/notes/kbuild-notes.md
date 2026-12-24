# Steps the Ksav batch build must not miss
- kctx: `KSAV_BLESS=1 cargo test --test facts` in ksav/engine, then `node tools/emit-engine.mjs` in ksav/app (new ConTeXt parallel sentence).
- kedit3: in ksav/app wire `onEditAnswer` to the ribbon's refreshAlignState, paragraph-style box and font boxes (wiring only, no new UI), else they lag a frame.
- kres: owners.mjs never ran (no esbuild); run it after `npm ci`.
