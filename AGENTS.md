# AGENTS.md — Boudoir (boudoir-flake-wt worktree)

## What this repo is

Boudoir is the NTRanch NSFW template registry and resolution server —
wannier's twin for adult production workflows. It is a Rust MCP server
(modern MCP era only, 2026-07-28) built on rmcp under the fleet standard
(D-113). This worktree carries version 0.17.1 (see `Cargo.toml` and
`server.json`, name `io.github.NTRanch/boudoir`).

It holds a governed catalogue of field-strict canonical-JSON templates,
each with a freeze hash (SHA-256 of its canonical bytes), manifest-grade
provenance (source workflow, record, date), and a Bloch content label
(`nsfw` / `nsfw-pure` / `sfw`). Bloch law is the founding constraint:
boudoir is NTRanch-side; NSFW-pure content lives here and never crosses
to qompassai.

## MCP tools (from README.md)

- `catalogue_list`, `catalogue_get` — list / fetch enrolled documents,
  freeze-verified; pending gives `BDR-PENDING`, tampered `BDR-FREEZE`.
- `template_validate`, `template_resolve` — validate under a family's
  law; resolve binds a clothing template to a `body-parameters/1`
  document. Pure and deterministic; other families refuse by name.
- `template_enrol` — governed enrolment: provenance required, freeze
  computed, whole-catalogue census re-run with rollback on failure.
- `cookbook_list`, `cookbook_get` — cookbooks are served as data and
  are never executed by this server; there is no run tool.
- `skill_list`, `skill_get` — enrolled skill records as catalogue citizens.
- `link_catalog` — cross-server link map, descriptive only; a link
  grants no authority.

Template families (V1) include clothing (78 garment/hair templates) and
expression (the Fac_ panel algebra); see `README.md` and `FORMATS.md`
for the full family list and format law.

## Layout

- `src/` — the server; `src/canonical.rs` owns canonical bytes / freeze
  hashing, `src/garment.rs` re-exports the garment builder.
- `crates/garment-build/` — the garment builder of record, homed here;
  the clothing family's template law lives in it.
- `catalogue/` — the enrolled catalogue; `catalogue/catalogue.json` is
  its manifest.
- `templates/`, `lib/` — flake scaffolds and pure Nix catalogue queries.
- `tests/` — the gate battery / test suite.
- `docs/`, `server.json`, `.well-known/agent-card.json` — docs and
  registry / agent-card metadata.

## Build, test, run

- `nix build` — sandboxed package build via the flake (crane; no
  network at build time, inputs pinned in `flake.lock`).
- `nix flake check` — the package build (its check phase runs the test
  suite where `doCheck` is set) plus a catalogue check over
  `catalogue/catalogue.json` via `./lib` (entry paths exist, ids unique,
  counts). Freeze-hash verification is NOT done there; it stays with
  the server.
- `nix develop` — dev shell with the pinned toolchain.
- Cargo is the host-side Rust workflow defined by `Cargo.toml`
  (edition 2024; rmcp pinned `=3.8.0` — fleet pin D-113, bumps are
  single fleet events).

## Conventions the evidence states

- Field-strict canonical JSON; freeze identity is the source manifests'
  own hashes, verified at harvest and again by the gate battery.
- Enrolment is governed: no provenance, no enrolment; a failed census
  rolls the enrolment back.
- Cookbooks and skills are served as data, never executed here.
- The flake also exposes the catalogue as a `lib` output, an
  `overlays.default` (`pkgs.boudoir`), and `templates` scaffolds that
  reference catalogue records rather than duplicating them.

## Agent memory and skills

- Repo memory / roadmap material, where present, lives under
  `.agents/memory/` — check there before assuming project history.
- Skills slots: `.claude/skills/` for Claude Code skills and the
  catalogue's own `skill_list` / `skill_get` records for enrolled
  estate skills. Do not invent skills that are not enrolled or on disk.
