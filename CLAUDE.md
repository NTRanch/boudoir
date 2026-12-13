# CLAUDE.md — Boudoir (boudoir-flake-wt)

Read `AGENTS.md` first: it is the primary instruction file for this
repo. Do not assume another instruction file was auto-loaded. If
anything here conflicts with `AGENTS.md`, surface the conflict instead
of silently weakening the repo rules in `AGENTS.md`.

## Claude Code notes

- Skills discovery: look in `.claude/skills/` for repo-local Claude
  Code skills. Boudoir also enrols estate skill records in its own
  catalogue — use the server's `skill_list` / `skill_get` tools to
  read them; they are served as data, never executed by the server.
- Memory: project memory, where present, lives under
  `.agents/memory/`. Check it before re-deriving project history.
- Preferred verification route, per the evidence in `flake.nix`:
  `nix flake check` for the package build plus the catalogue
  structural check, and the test suite in `tests/` for server
  behaviour. Remember that freeze-hash verification stays with the
  server itself, not with the flake check.
- Bloch law applies to everything you handle here: this is an
  NTRanch-side repo and NSFW-pure content never crosses to qompassai.
