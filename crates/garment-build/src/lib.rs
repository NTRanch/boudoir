//! garment-build — the G-W1 clothing-foundry builder, homed in
//! boudoir on 2026-12-02 (Owner ruling: the garment-build crate's
//! repo home is boudoir, and boudoir's templates are supported by
//! the crate).
//!
//! Consumes a `resolved-garment/1` document (never a raw
//! template), a `body-parameters/1` document, a body surface
//! GLB, and an optional `garment-anchors/1` adapter document;
//! produces a fitted skinned garment GLB, a `garment-draft/1`
//! drafting document, and a `garment-fit-report/1`.
//! Pipeline: DRAFT → LOFT → TRANSFER → CENSUS → REPORT
//! (design §2). Any refusal aborts with no partial GLB.
//!
//! Provenance of the parts (all estate machinery, NTRanch-side):
//! - `body` / `build` / `draft` / `inputs` / `canonical` /
//!   `error`: the builder itself, in its CURED state — the
//!   E2E-16R3 joint_class cure and the E2E-17 `section_chains`
//!   cure included. Before this landing those cures existed
//!   only in a primo lane clone's untracked crate; torogao's
//!   in-tree `torogao-garment-build` remains the pre-cure
//!   landing and is NOT this crate's source.
//! - `mesh`: the self-contained mesh layer (GLB parse/build,
//!   geometry, weight transfer, census, skeleton) — the
//!   independent implementation written for lumen-garment-build
//!   and pinned to torogao-meshfit's outputs by the T-G6
//!   byte-agreement gate; bundled here so this crate builds
//!   standalone, the estate's shared-core pattern.
//! - `template`: the `garment-template/1` / `hair-template/1` /
//!   `body-parameters/1` reader and binder — the law boudoir's
//!   clothing family executes, previously carried as
//!   boudoir's own `src/garment.rs` port (itself a port of
//!   torogao-garment's reader, plus the E2E-4 GTM-STATION-BIND
//!   law boudoir's copy carries). Boudoir's module is now a
//!   re-export of this one: one implementation, in the crate.
//! - `behaviour`: the `garment-behaviour/1` cloth behaviour
//!   spec (Lane GC, 2026-12-02) — per-garment behaviour class
//!   (rigid / fitted-flex / loose) with the deformation route
//!   per class, plus the `toon-gloss/1` material treatment
//!   block (C2). Spec of record: this repo's FORMATS.md,
//!   "Clothing behaviour — `garment-behaviour/1`".
//! - `instance`: the `garment-instance/1` document
//!   (state-effects S1, 2026-12-03) — a boudoir instance
//!   kind binding a frozen garment template (the `/2`
//!   state anatomy in `template`) to a body, carrying the
//!   rest state and the per-state G4-S declaration tables.
//!   Spec of record: this repo's FORMATS.md,
//!   "`garment-instance/1`".
//! - `dialect_b`: the garment crates' native canonical writer
//!   (C `%.18g` floats, `/` escaped), vendored from
//!   torogao-garment's canonical module; dialect-B documents
//!   are verified in their native arithmetic.
//!
//! Dual usability (estate doctrine): the `garment-build` CLI
//! and this typed API are the code surface; the Blender driver
//! (`tools/blender/garment_fit.py` in torogao) building the
//! identical loft from the same `garment-draft/1` is the hand
//! surface, with parity measured as fit-report agreement.

#![forbid(unsafe_code)]

pub mod behaviour;
pub mod body;
pub mod build;
pub mod canonical;
pub mod dialect_b;
pub mod draft;
pub mod error;
pub mod inputs;
pub mod instance;
pub mod mesh;
pub mod offbuild;
pub mod state;
pub mod tear;
pub mod template;
pub mod wet;

pub use error::{GwbError, GwbResult};
