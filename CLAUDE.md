# CLAUDE.md — Boudoir (boudoir-g3)

Read `AGENTS.md` first: it is the primary instruction file for this
repo. Do not assume another instruction file was auto-loaded. If
anything here conflicts with `AGENTS.md`, surface the conflict instead
of silently weakening the repo rules in `AGENTS.md`.

## Claude Code notes

- This tree is the 0.11.0 snapshot of boudoir; verify versions against
  this tree's `Cargo.toml`, not a sibling boudoir tree.
- Skills discovery: `.claude/skills/` for repo-local skills. The
  catalogue's enrolled skills are read through the server's
  `skill_list` / `skill_get` tools and are served as data only.
- Memory: project memory, where present, lives under
  `.agents/memory/`.
- Preferred verification route, per `flake.nix`: `nix flake check`,
  whose check phase runs the test suite where `doCheck` is set;
  Cargo is the fast host dev loop.
- Bloch law applies: NTRanch-side only; NSFW-pure content never
  crosses to qompassai.
