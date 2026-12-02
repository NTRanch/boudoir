//! Boudoir's clothing-family template law lives in the
//! garment-build crate since the crate's boudoir landing
//! (2026-12-02): `crates/garment-build/src/template.rs` is
//! the one implementation — the `garment-template/1`,
//! `hair-template/1`, and `body-parameters/1` reader and
//! binder this module carried as a port (including the
//! E2E-4 GTM-STATION-BIND law) — and this module re-exports
//! it so the registry's surface (`crate::garment::{Body,
//! Template, resolve}`, the GTM-* refusal codes, the
//! freeze discipline) is unchanged. One implementation,
//! in the crate the Owner homed here; no second copy to
//! drift.

pub use garment_build::template::*;
