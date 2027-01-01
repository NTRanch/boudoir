# Skill Card: ai-mcp-mcp-skill-over-mcp-async-enrol-boudoir-templates

## Description: Enrol templatable artefacts from NSFW workflows into boudoir (NTRanch/boudoir), the NSFW template home: structure-first enrolment through Store::enrol / template_enrol, catalogue census and validate_all gates, planted refusal controls, and Bloch labels from the closed label set. Also covers consuming templates through template_resolve and authoring cookbook/1 plans against cookbook-template/1, link-record/1 freeze pinning, and skill-record/1 enrolment.

This skill is ready for use within the Owner's estate (NTRanch lane, content_label: nsfw).

## Owner — the Owner

## Use Case: Give a templatable artefact from an NSFW workflow a governed home in boudoir, consume enrolled templates by resolution, and author cookbook/link/skill records against their enrolled structures.

## Requirements / Dependencies:

- The boudoir MCP server (live surface of record: primo `/opt/boudoir/bin/boudoir`, version of record 0.19.0 per the /opt specs pair and main's Cargo.toml, re-censused 2026-12-19)
- The installed catalogue at primo `/opt/boudoir/specs/catalogue` (316 entries, all enrolled, 0 pending at the 2026-12-19 census) — name it explicitly; the XDG catalogue at `~/.local/share/boudoir/catalogue` is an empty stub, not a symlink to it
- Manifest-grade provenance and a Bloch content label from the closed catalogue set (`nsfw` | `nsfw-pure` | `sfw`) for every enrolment

**Requires API Key or External Credential:** No

**Credential Type(s):** [None identified]

## Known Risks and Mitigations:

**Risk:** Quoting state from the primo mirror's checked-out tree (branch `pax/template-flakes-20261209` @ `4105e51`, 0.15.0, 254 entries) instead of main / /opt (0.19.0, 316 entries)

**Mitigation:** The skill names the checkout as stale and directs all state quotes to main or the /opt install, re-censused live

**Risk:** Hand-editing `catalogue/catalogue.json` or pinning a hand-computed freeze, bypassing governed enrolment

**Mitigation:** Enrol only through `template_enrol` / `Store::enrol` / `boudoir-enrol`, rehearse on a scratch catalogue, and close every batch with the census + `validate_all` gate

**Risk:** Crossing the lane wall — enrolling SFW-lane content into the NTRanch home, or letting NSFW-pure content reach a qompassai surface

**Mitigation:** Bloch lane law as stated in the skill: the lumen-cast refusal precedent stands, and nothing crosses to a qompassai surface

## Reference(s):

- references/SOURCES.md
- SKILL.md: §1 'Enrolment mechanics', §2 'Gates', §3 'Bloch labels', §4 'Families and version state of record', §5 'Consuming templates', §6 'Authoring'

## Skill Output:

**Output Type(s):** Enrolled template documents in the boudoir catalogue, resolved-garment/1 / resolved-hair/1 documents, cookbook/1 plans, link-record/1 and skill-record/1 records, catalogue census + validate_all gate results

**Output Format:** Canonical-JSON documents served as data by the boudoir server (the server serves enrolled documents; it never executes them)

## Evaluation Summary:

Benchmark verdict: UNBENCHMARKED (full report: BENCHMARK.md) — 7 evals in evals/evals.json; no graded runs executed.

## Signature Status: UNSIGNED — no signature is attached. Estate skill signing waits for the estate root ceremony; this card records status only and asserts no signature.

## Explainer figure

[The Enrolment Desk](figure/explainer.html) — an isometric working model of this skill (inputs, mechanism, outputs, gates), built and audited per SK-0693. Build record: `figure/BUILD.md`; evidence: `figure/evidence/`.
