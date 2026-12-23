//! The combined build: one process that holds the library and the pen.
//!
//! # The three builds
//!
//! The merge plan (`decisions/2026-12-22-merge-plan.md`, step 2) names three
//! builds with fences between them:
//!
//! * `girsa-only` — `girsa/app/src-tauri`, which links no Typst and no font;
//! * `ksav-only` — `ksav/app/src-tauri`, `ksav/engine` and `ksav/wasm`, which
//!   link no `girsa-corpus`, `girsa-search`, `girsa-lane` or `girsa-link`;
//! * `both` — this crate, which links both.
//!
//! The fence is a crate boundary rather than a feature on one application,
//! because a `girsa-only` build that could compile the other side at all fails
//! the claim as soon as a feature is on. `tools/builds.mjs` reads all four
//! dependency graphs with `cargo tree` and fails when a rule is broken.
//!
//! # What is here, and what is step 4's
//!
//! The two engines in one binary and a headless run with no corpus installed,
//! which is the sentence the plan asks for at this step. The window, the
//! frontend and the command surface they share are step 3 and 4; nothing here
//! draws anything.

#![forbid(unsafe_code)]

#[cfg(feature = "library")]
pub mod library;

#[cfg(feature = "pen")]
pub mod pen;
