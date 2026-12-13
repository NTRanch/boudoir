# AGENTS.md — Boudoir (boudoir-g3 snapshot)

## What this repo is

Boudoir — the NTRanch NSFW template registry and resolution server,
wannier's twin for adult production workflows. A Rust MCP server,
modern MCP era only (2026-07-28), built on rmcp under the fleet
standard (D-113). This snapshot is version 0.11.0 (`Cargo.toml`,
`server.json`: `io.github.NTRanch/boudoir`).

The registry holds a governed catalogue of field-strict canonical-JSON
templates. Every template carries a freeze hash (SHA-256 of its
canonical bytes), manifest-grade provenance (source workflow, record,
date), and a Bloch content label (`nsfw` / `nsfw-pure` / `sfw`).
Bloch law is the founding constraint: boudoir is NTRanch-side and
NSFW-pure content lives here, never crossing to qompassai. Wannier,
the SFW deterministic template scaffolder, is the discipline it mirrors.

## MCP tools (from README.md)

- `catalogue_list`, `catalogue_get` — catalogue listing and
  freeze-verified fetch; pending is `BDR-PENDING`, tampered is
  `BDR-FREEZE`.
- `template_validate` — validate a document or enrolled id under its
  family's law; reports the freeze hash.
- `template_resolve` — bind a clothing template to a
  `body-parameters/1` document (optional parameter assignment) to get
  `resolved-garment/1` / `resolved-hair/1`; pure, deterministic, and
  other families refuse by name.
- `template_enrol` — governed enrolment with required provenance,
  computed freeze, and a whole-catalogue census re-run that rolls
  back on failure.
- `cookbook_list`, `cookbook_get` — cookbooks served freeze-verified
  as data, never executed; there is no run tool.
- `skill_list`, `skill_get` — enrolled skill records served as data.
- `link_catalog` — cross-server link map; descriptive only, a link
  grants no authority.

Families (V1) named in the README include clothing (78 templates: the
generic undergarment library and the torogao cast's outfits and hair)
and expression (the Fac_ panel algebra, 21 measured key-to-key
relations). `FORMATS.md` carries the format law.

## Layout

- `src/` — the server, including the modern-era guard (`src/guard.rs`).
- `crates/garment-build/` — the garment builder of record, homed here
  since 2026-12-02; `src/garment.rs` re-exports it, the clothing
  family's template law lives in it, and clothing-build validation
  executes its readers.
- `catalogue/` — the enrolled catalogue.
- `tests/` — the test suite / gate battery.
- `server.json`, `.well-known/agent-card.json`, `docs/` — registry
  metadata and documentation assets.

## Build, test, run

- From `flake.nix`: `nix build` (sandboxed crane build, no network at
  build time, inputs pinned in `flake.lock`), `nix flake check`
  (package build; check phase runs the test suite where `doCheck` is
  set), and `nix develop` (pinned dev shell).
- Cargo remains the fast dev loop on the host. `Cargo.toml` is edition
  2024 and pins rmcp `=3.8.0` — the D-113 fleet pin; bumps are single
  fleet events, not per-repo edits.

## Conventions the evidence states

- Field-strict canonical JSON everywhere; freeze identity is the
  source manifests' own hashes, verified at harvest and by the gates.
- Enrolment is governed and census-checked with rollback; provenance
  is required, not optional.
- Nothing enrolled is executed by this server: cookbooks and skills
  are served as data only.

## Agent memory and skills

- Repo memory / roadmap material, where present, lives under
  `.agents/memory/`.
- Skills slots: `.claude/skills/` for Claude Code skills, plus the
  catalogue's enrolled skill records via `skill_list` / `skill_get`.
