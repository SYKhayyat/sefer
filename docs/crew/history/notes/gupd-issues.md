# #21 Steal from Otzaria: hash-verified library updates, daily cadence, offline updater

Otzaria releases its library **daily** and ships a proper update pipeline. Our shelf is a point-in-time snapshot that goes stale within days. Steal their update discipline; adapt it to "offline is the product" (§14).

## Where to look (mekoros)

- `Otzaria/otzaria` → `docs/seforim_library_delta_update_plan.md` — the design
- `Otzaria/SeforimLibrary` releases — `lines_snapshot.db.zst` + patch DBs + manifests (sha256, `fromContentHash`/`toContentHash`)
- `Otzaria/Otzaria_Offline_update` — offline updater for users without internet

## What to steal

1. **Content-hash-verified updates**: verify before apply AND after (logical content hash, not just a version number), **atomic DB swap**, explicit fallback to full download
2. **Delta patches** (SQLite patch DBs) instead of full re-downloads
3. `schema_meta.db_version` as the source of truth
4. **The offline-update idea**: a standalone tool that updates app + library from a USB stick — fits §14 perfectly

## How it lands in Girsa

- A **"refresh library"** affordance: re-download `otzaria_latest.zip`, verify, import the delta — a button somebody presses, never a background check (§14)
- `tools/build-a-shelf.mjs` gains verify-before/after + provenance recording (we already record source + edition per work)
- Document the daily cadence + asset table in `docs/the-libraries.md`

## comment
Verification 2026-09-09: LIKELY-VALID (FP suspicion 25%). Spot-checked against source. Not closing.

## comment
<!-- triage-ddrr -->
**Triage — Difficulty 4/5, Risk 4/5**
- Why: Atomic hash-verified delta updater; wrong apply corrupts whole shelf silently
- Risk: Silent shelf corruption
- Full table: `triage.csv` in repo root (D=difficulty, R=risk, 1-5 each).
