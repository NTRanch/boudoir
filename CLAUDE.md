# CLAUDE.md — Boudoir (boudoir-g2)

Read `AGENTS.md` first: it is the primary instruction file for this
repo. Do not assume another instruction file was auto-loaded. If
anything here conflicts with `AGENTS.md`, surface the conflict instead
of silently weakening the repo rules in `AGENTS.md`.

## Claude Code notes

- This tree is the 0.10.0 snapshot of boudoir; check `Cargo.toml`
  before assuming a newer boudoir tree's behaviour applies here.
- Skills discovery: look in `.claude/skills/` for repo-local skills.
  Enrolled estate skills live in the catalogue itself — read them
  through `skill_list` / `skill_get`; they are data, not executables.
- Memory: project memory, where present, lives under
  `.agents/memory/`.
- Preferred verification route, per `flake.nix`: `nix flake check`
  (its check phase runs the test suite where `doCheck` is set), with
  Cargo as the fast host dev loop.
- Bloch law applies: NTRanch-side only; NSFW-pure content never
  crosses to qompassai.
