# AGENTS.md — Boudoir (boudoir-g4 snapshot)

## What this repo is

A snapshot of Boudoir, the NTRanch NSFW template registry and
resolution server — wannier's twin for adult production workflows.
Rust MCP server, modern MCP era only (2026-07-28), built on rmcp
under the fleet standard (D-113). Version in this tree: 0.12.0
(`Cargo.toml`; `server.json` name `io.github.NTRanch/boudoir`).

Boudoir mirrors wannier's deterministic discipline on the registry
side: a governed catalogue of field-strict canonical-JSON templates,
each with a freeze hash (SHA-256 of its canonical bytes),
manifest-grade provenance (source workflow, record, date), and a
Bloch content label (`nsfw` / `nsfw-pure` / `sfw`). Bloch law is the
founding constraint — boudoir is NTRanch-side; NSFW-pure content
lives here and never crosses to qompassai.

## MCP tools (from README.md)

- `catalogue_list` — entries with id, family, format, freeze hash,
  provenance, label, status; optional family filter. Pending
  enrolments list with their named source.
- `catalogue_get` — one enrolled document, freeze-verified; pending
  is `BDR-PENDING`, tampered is `BDR-FREEZE`.
- `template_validate` — validate a document or enrolled id under its
  family's law; reports the freeze hash.
- `template_resolve` — clothing templates only: bind to a
  `body-parameters/1` document under an optional assignment to yield
  `resolved-garment/1` / `resolved-hair/1`; pure and deterministic,
  other families refuse by name.
- `template_enrol` — governed enrolment: provenance required, freeze
  computed, whole-catalogue census re-run with rollback on failure;
  fulfils a pending slot of the same id + family.
- `cookbook_list` / `cookbook_get` — enrolled cookbooks, served
  freeze-verified as data, never executed; there is no run tool.
- `skill_list` / `skill_get` — enrolled skill records as catalogue
  citizens, served as data.
- `link_catalog` — cross-server link map, freeze-verified, optional
  `kind` filter; descriptive only, grants no authority.

Families (V1) include clothing (78 templates — generic undergarment
library plus the torogao cast's outfits and hair, enrolled by frozen
copy from the garment-templates programme) and expression (Fac_
panel algebra: 21 measured key-to-key relations). Full detail is in
`README.md`; format law is in `FORMATS.md`.

## Layout

- `src/` — server source, including `src/guard.rs` (modern-era guard)
  and `src/garment.rs` (re-export of the garment builder).
- `crates/garment-build/` — garment builder of record, homed in this
  repo (2026-12-02); clothing template law lives in it.
- `catalogue/` — the enrolled catalogue.
- `tests/` — test suite / gate battery.
- `docs/`, `server.json`, `.well-known/agent-card.json`.

## Build, test, run

- `flake.nix` documents: `nix build` (sandboxed crane build, no
  network at build time, pinned `flake.lock`), `nix flake check`
  (package build; check phase runs the test suite where `doCheck`
  is set), `nix develop` (pinned dev shell).
- Cargo remains the fast dev loop on the host. Edition 2024; rmcp
  pinned `=3.8.0` as the D-113 fleet pin — bumps are single fleet
  events.

## Conventions the evidence states

- Canonical, field-strict JSON; freeze hashes are the source
  manifests' own hashes, verified at harvest and by the gate battery.
- Enrolment is governed, provenance-first, census-checked, and
  rolled back on failure.
- The server serves cookbooks, skills, and links as data only —
  nothing enrolled is executed or granted authority by being listed.

## Agent memory and skills

- Repo memory / roadmap material, where present, lives under
  `.agents/memory/`.
- Skills slots: `.claude/skills/` for Claude Code skills; enrolled
  estate skills are catalogue records via `skill_list` / `skill_get`.
