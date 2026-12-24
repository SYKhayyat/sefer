# #19 Steal from Otzaria: embedding-based semantic search as a hybrid lane

BEREL (§9.9) is a masked LM — excellent at "half-remembered line" (top-10 ten of ten) but 1/12 on questions. Otzaria went the other route: local embeddings (llama.cpp, Q4 0.6B) + vector similarity with lexical/semantic hybrid fusion. The two are complementary. Steal the retrieval architecture; keep BEREL.

## Where to look (mekoros)

- `Otzaria/otzaria-semantic-search` — the semantic/vector engine (pinned in `otzaria_search_engine`'s Cargo.toml)
- `Otzaria/otzaria_search_engine` → README — hybrid/fusion contract: `fallbackReason`, `SemanticStatus.vectorsPersisted` / `needsFullReindex`, `configureSemantic` / `disableSemantic`, non-blocking async indexing
- `Otzaria/otzaria/lib/search/` — how the app gates indexing on `available`, not `enabled`

## What to steal

1. **Hybrid lexical+semantic retrieval with explicit, honest fallback** — semantic-only results never masquerade as lexical; the app can't tell which served a page. Matches our §9.9 "the lane always states its own coverage."
2. **Status contract**: available vs enabled, vectors persisted vs needs-full-reindex
3. **Non-exclusive async indexing** — lexical search and status polling stay responsive while the semantic index builds

## Where we beat them

- Their vector store is **in-memory** (rebuilt every restart). We can persist ours.
- Side-loaded models (§9.9) already fit our offline-first rule — embeddings become a second lane beside BEREL behind the same opt-in setting

## comment
Verification 2026-09-09: LIKELY-VALID (FP suspicion 25%). Spot-checked against source. Not closing.

## comment
<!-- triage-ddrr -->
**Triage — Difficulty 5/5, Risk 3/5**
- Why: Second retrieval lane with persisted vectors; wrong fusion masquerades results
- Risk: Masqueraded results
- Full table: `triage.csv` in repo root (D=difficulty, R=risk, 1-5 each).
