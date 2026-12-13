# CLAUDE.md — Boudoir (boudoir-g4)

Read `AGENTS.md` first: it is the primary instruction file for this
repo. Do not assume another instruction file was auto-loaded. If
anything here conflicts with `AGENTS.md`, surface the conflict instead
of silently weakening the repo rules in `AGENTS.md`.

## Claude Code notes

- This tree is the 0.12.0 snapshot of boudoir; do not import facts
  from sibling boudoir trees without checking this tree's files.
- Skills discovery: `.claude/skills/` for repo-local skills; enrolled
  estate skills are catalogue records read via `skill_list` /
  `skill_get` and are served as data, never executed.
- Memory: project memory, where present, lives under
  `.agents/memory/`.
- Preferred verification route, per `flake.nix`: `nix flake check`
  (check phase runs the test suite where `doCheck` is set), with
  Cargo as the fast host dev loop.
- Bloch law applies: NTRanch-side only; NSFW-pure content never
  crosses to qompassai.
