# AGENTS.md — Boudoir (boudoir-g2 snapshot)

## What this repo is

This tree is a snapshot of Boudoir, the NTRanch NSFW template registry
and resolution server — wannier's twin for adult production workflows.
It is a Rust MCP server (modern MCP era only, 2026-07-28) built on rmcp
under the fleet standard (D-113). This snapshot is version 0.10.0 (see
`Cargo.toml` and `server.json`, name `io.github.NTRanch/boudoir`).

Wannier (the SFW side) is a deterministic template scaffolder. Boudoir
mirrors that discipline on the registry side: a governed catalogue of
field-strict canonical-JSON templates, each carrying a freeze hash
(SHA-256 of its canonical bytes), manifest-grade provenance (source
workflow, record, date), and a Bloch content label (`nsfw` /
`nsfw-pure` / `sfw`). Bloch law is the founding constraint: boudoir is
NTRanch-side; NSFW-pure content lives here and never crosses to
qompassai.

## MCP tools (from README.md)

- `catalogue_list` / `catalogue_get` — list entries or fetch one
  enrolled document, freeze-verified against the manifest. Pending
  gives `BDR-PENDING`; tampered gives `BDR-FREEZE`.
- `template_validate` — validate a document (or an enrolled id) under
  its family's law; reports the freeze hash.
- `template_resolve` — bind an enrolled clothing template to a
  `body-parameters/1` document under an optional parameter assignment,
  producing `resolved-garment/1` / `resolved-hair/1`. Pure and
  deterministic; other families refuse by name.
- `template_enrol` — governed enrolment: provenance required, freeze
  computed, whole-catalogue census re-run with rollback on failure.
- `cookbook_list` / `cookbook_get` — enrolled cookbooks (declarative
  multi-server step plans), freeze-verified and served as data —
  never executed by this server; there is no run tool.
- `skill_list` / `skill_get` — enrolled skill records, served as data.
- `link_catalog` — the cross-server link map, freeze-verified and
  descriptive only; a link grants no authority.

Families (V1) include clothing — 78 garment/hair templates, the generic
undergarment library plus the torogao cast's outfits and hair — and
expression, the Fac_ panel algebra of 21 measured key-to-key relations.
See `README.md` for the rest and `FORMATS.md` for format law.

## Layout

- `src/` — server source; the era guard is in `src/guard.rs` and the
  garment re-export in `src/garment.rs`.
- `crates/garment-build/` — the garment builder of record, homed in
  this repo (2026-12-02); the clothing family's template law lives in
  it and clothing-build validation executes its readers.
- `catalogue/` — the enrolled template catalogue.
- `tests/` — test suite / gate battery.
- `docs/` (hero image), `server.json`, `.well-known/agent-card.json`.

## Build, test, run

- `nix build` — sandboxed package build from `flake.nix` (crane; no
  network at build time, all inputs pinned in `flake.lock`).
- `nix flake check` — the package build; its check phase runs the
  test suite where `doCheck` is set.
- `nix develop` — dev shell with the pinned toolchain and native inputs.
- Cargo remains the fast dev loop on the host, per `flake.nix`;
  `Cargo.toml` pins rmcp `=3.8.0` (fleet pin D-113; bumps are single
  fleet events) and edition 2024.

## Conventions the evidence states

- Templates are field-strict canonical JSON; freeze identity is the
  source manifests' own hashes, verified at harvest and again by the
  gate battery.
- Enrolment requires provenance and re-runs the whole-catalogue census,
  rolling back on failure; a pending slot of the same id + family is
  fulfilled by enrolment.
- Cookbooks and skills are data served by the server, never executed.

## Agent memory and skills

- Repo memory / roadmap material, where present, lives under
  `.agents/memory/` — check there before assuming project history.
- Skills slots: `.claude/skills/` for Claude Code skills; enrolled
  estate skills are catalogue citizens reachable through the server's
  own `skill_list` / `skill_get` tools.
