---
name: ai-mcp-mcp-skill-over-mcp-async-enrol-boudoir-templates
description: >-
  Enrol templatable artefacts from NSFW workflows into boudoir
  (NTRanch/boudoir), the NSFW template home: structure-first enrolment
  through Store::enrol / template_enrol, catalogue census and validate_all
  gates, planted refusal controls, and Bloch labels from the closed label
  set. Use when a thing from an NSFW workflow needs a home, adding a family
  or kind to boudoir, enrolling a structure or instance document, or
  checking the catalogue state. Also covers consuming templates through
  template_resolve (binding a clothing template to a body-parameters/1
  document under a parameter assignment, emitting resolved-garment/1 /
  resolved-hair/1) and authoring cookbook/1 plans against
  cookbook-template/1, link-record/1 freeze pinning, and skill-record/1
  enrolment. Trigger keywords: boudoir, NSFW template home, template
  enrolment, Store::enrol, catalogue census, validate_all, cookbook fold,
  drama family, clothing-build family, template_resolve, resolved garment,
  link record. Do not use for SFW template homes.
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
  origin_lane: ntranch
  content_label: nsfw
allowed-tools: Read Edit Bash
compatibility: >-
  Requires primo with the boudoir install of record under /opt/boudoir and the catalogue home ~/.local/share/boudoir.
---

# Boudoir Templates — the NSFW template home

NTRanch lane (origin_lane: ntranch, content_label: nsfw). Repo:
**NTRanch/boudoir**. Owner ruling (2026-12-01): **templatable things from
NSFW workflows go to boudoir** — boudoir is the template home; when a lane
produces something templatable, enrolment here is its landing, not an
afterthought. Records of record: `~/workspace/boudoir-build-20261201/RECORD.md`
(the server + enrolment law), `~/workspace/boudoir-drama-20261201/RECORD.md`,
`~/workspace/boudoir-cookbook-20261201/RECORD.md`,
`~/workspace/fleet-buildout-20261201/GARMENTS-RECORD.md` §6 (clothing-build).

## 1. Enrolment mechanics

- Enrol through the server's own surface: `template_enrol` (the MCP tool)
  / `Store::enrol` (the store call underneath it) / `boudoir-enrol`
  (the CLI face — on main at `src/bin/boudoir-enrol.rs`, verified
  2026-12-19: `--catalogue`, `--document`, `--content-label` and
  `--provenance` are all caller-named, no default catalogue — an
  invocation that does not name `--catalogue` refuses by name). Never hand-edit
  `catalogue/catalogue.json` — the catalogue manifest is the report of
  record and is produced by enrolment.
- Enrolment is **governed** (build record, tool table): manifest-grade
  provenance required (`BDR-PROVENANCE`), a Bloch label from the closed set
  (§3, else `BDR-LABEL`), family validation, freeze computed over the
  document exactly as authored, duplicate refused (`BDR-DUPLICATE`), a
  pending slot of the same id+family is fulfilled by the enrolment, and the
  whole-catalogue census re-runs with **rollback on failure**.
- **Structure first, always.** Instance kinds enrol only against an
  already-enrolled structure: absent structure → `BDR-NOTFOUND`, pending
  structure → `BDR-PENDING`, embedded schema freeze differing from the
  structure's → `BDR-FREEZE` (both hashes named). Where a source artefact
  carries its own discipline, boudoir's law states the dialect rather than
  reshaping the artefact (the drama family's base law: the frozen document
  names its base by content, and the store resolves the enrolled structure
  whose `format_id` the document's format names).
- **Rehearse before the real enrolment:** run structure + template + all
  controls against a scratch copy of the catalogue first, then enrol
  against the real catalogue through the server's own `template_enrol`
  (drama and cookbook folds both ran this shape).
- Reads are freeze-verified: `catalogue_get` on a tampered entry refuses
  `BDR-FREEZE`, on a pending entry `BDR-PENDING`, on an unknown id
  `BDR-NOTFOUND`. `template_validate` validates by document or by enrolled
  id and reports the freeze hash.
- Tool surface of record: `catalogue_list`, `catalogue_get`,
  `template_validate`, `template_enrol`, `template_resolve`, plus the cookbook fold's
  `cookbook_list`/`cookbook_get`, `skill_list`/`skill_get`, `link_catalog`.
  (10 verbs served; `template_resolve` restored to this list 2026-12-01 —
  it was live and card-carried but missing here; drift item B1 in
  `skill-card-audit-20261201/buildout/D3.md`.)
  The server **serves** enrolled documents; it never executes them
  (cookbook law, carried as format law).

## 2. Gates (verifier clause)

- **Catalogue census + `validate_all`:** after every enrolment batch, the
  census count and `validate_all` checked/0-failures are the gate
  (clothing-build: 166 checked / 0 failures). Shipped-census pins in
  `tests/gates.rs` are updated surgically to the new count in the same
  landing — a stale pin is a failing gate, not a note.
- **Planted controls, all TRIPPED by name** before or during enrolment:
  unprovenanced enrolment → `BDR-PROVENANCE`; bad label → `BDR-LABEL`;
  duplicate → `BDR-DUPLICATE`; instance against unenrolled structure →
  `BDR-NOTFOUND`; one-byte-class tamper of an enrolled document →
  `BDR-FREEZE` on read; family-law violations refuse by field name
  (`BDR-FIELD`, e.g. drama's restored `b3` slot carried, a `b4` slot
  refused; an authored `commandId: 100` refused under the non-reuse law).
- **Twin-run:** catalogue output (list + resolve) byte-identical across
  runs.
- **Freeze cross-check:** a document's freeze is confirmed by an
  independent route where one exists (drama: the estate Python canonical
  port, the server's own enrolment outcome, and a permanent gate pin —
  three ways, all `b82cbc6f…`). A freeze disagreement refuses by name; it
  is never averaged or waived.
- Full suite green on the landed tree (lib + bin + gates), clippy 0
  warnings, `cargo fmt --check` clean.

## 3. Bloch labels

- Boudoir's catalogue label set is **closed: `nsfw` | `nsfw-pure` |
  `sfw`** — three values, verified live 2026-12-19 against the source
  of record (main `src/catalogue.rs`: enrolment refuses any other
  `content_label` by name, `BDR-LABEL`) and against the installed
  catalogue itself (316 entries: nsfw 174, nsfw-pure 79, sfw 63).
  Every entry carries one; there is no fourth value and no unlabelled
  enrolment. (This section previously stated a two-value set,
  `nsfw | nsfw-pure` — that was the build-record state; the `sfw`
  value has since been admitted for mechanism entries homed in
  boudoir itself. Some family validators are stricter: the harness
  formats in `src/native.rs` still require `nsfw`/`nsfw-pure` for
  their own `bloch_label` field — a per-format law, not the
  catalogue set.)
- **Which label a mechanism entry carries depends on its family.**
  The four clothing-build format documents are mechanism (SFW in
  themselves) yet carry `nsfw`, by the garments-record family
  precedent. Later mechanism families homed in boudoir — the
  framework templates (`fw-*`) and the game-pattern family — enrol
  under `sfw` (installed catalogue, 2026-12-19: sfw = cookbook 37,
  game-pattern 26). Do not relabel an existing family's entries to
  make them look cleaner, and do not invent a label outside the
  closed three-value set.
- **Built artefacts do not enrol.** GLBs and other built outputs are
  artefacts, not templates (garments record §6, design §5); they live with
  their drafts/reports in the build home. Only the format/template
  documents enrol.
- Nothing from the SFW *lane* enrols here: the lumen-cast garment
  catalogue was refused enrolment by name (Bloch law, build record) —
  that refusal is a lane/provenance law (qompassai-side content does
  not cross into the NTRanch home), not a label absence; boudoir's
  own mechanism entries may lawfully carry `sfw` (above). Nothing
  crosses to a qompassai surface.

## 4. Families and version state of record

Versioning is the two-register rule: boudoir is in the development
register (SemVer 0.MINOR.PATCH); a family landing is a MINOR bump recorded
on every version surface (Cargo.toml/lock, server.json + versionNote,
agent card, README) in the same landing.

| State | Version | Catalogue | Source |
|---|---|---|---|
| Build (V2 landing) | 0.2.0 | 149 enrolled / 0 pending at the folds' canon pin | boudoir-build record |
| **Drama family** (sixth family) | **0.3.0** | 149 → **151** (structure `drama-template/1` first, then the frozen `hypnosis2-drama-format/1` template) | boudoir-drama record |
| **Cookbook fold** | **0.4.0** | merged tree **162 enrolled / 0 pending** (labels: nsfw 101, nsfw-pure 61) — new families `cookbook` (structure `cookbook-template/1`, instance `cookbook/1`, `link-record/1`) and `skill` (`skill-record/1`); new refusal `BDR-ACHE` (a fixed vocabulary of ache override claims refuses by name wherever it appears in a step) | boudoir-cookbook record |
| **Clothing-build family** | (built after 0.4.0; **not yet landed** — see the rule-13 correction below; a Phase-3 lane lands it as **0.5.0**) | 162 → **166** in the working tree, `validate_all` 166/0 | GARMENTS-RECORD §6 |

Clothing-build enrolments (through `Store::enrol`, four format documents):
`garment-draft/1` (freeze `61801215…`), `garment-fit-report/1`
(`b5698a2d…`), `garment-anchors/1` (`5096cf25…`), `draft-constants/1`
(`56cde821…`), with field-strict registry readers in `src/buildfmt.rs` and
the family registered in `catalogue.rs`/`native.rs`/`lib.rs` + a FORMATS.md
section.

> **Rule-13 correction (2026-12-02).** This skill previously recorded the
> clothing-build family as ~~landed on boudoir main `3717b4b5` →
> `e037047a…`~~. That claim is **struck**: the primo mirror
> (`~/.GH/NTRanch/boudoir`, HEAD `3717b4b` — the 0.4.0 server.json
> description fix) shows the clothing-build work **uncommitted on top of
> that HEAD** — `src/buildfmt.rs` untracked, `catalogue.rs`, `lib.rs`,
> `native.rs`, `tests/gates.rs`, `FORMATS.md` and `catalogue.json`
> modified, draft templates untracked. The 166 census is a working-tree
> fact, not a committed one. A Phase-3 lane is landing the family as
> **0.5.0** (family landing = MINOR bump, version surfaces moved in the
> same act); the landing record lives in
> `~/workspace/ntranch-skill-gaps-20261202/`. Until that record says
> landed, quote clothing-build state as *built, uncommitted*.
>
> **Postscript (2026-12-02, Phase-3 verification).** The landing HAS
> been verified — on **remote main**, not the stale primo mirror: the
> clothing-build landing is commit `e037047` there, and main has since
> advanced through 0.5.0 to **0.9.0** with census **215 enrolled /
> 0 pending**. The primo mirror's dirty working tree is a stale
> duplicate of that landed work; retire it only on an explicit act.
> Record: `~/workspace/ntranch-skill-gaps-20261202/build/P1-builds.md`.

> **Current state of record (2026-12-19, live census — supersedes the
> 0.9.0 / 215 figures above as the *current* state; they stand as
> history).** Primo mirror's local `main` is at `e6d31cd` ("version
> 0.19.0 in card and server.json"); its `Cargo.toml` reads **0.19.0**
> and its catalogue reads **316 enrolled / 0 pending** (labels:
> nsfw 174, nsfw-pure 79, sfw 63). The installed `/opt` specs pair
> agrees exactly (server.json + agent-card.json both 0.19.0; the
> `/opt` catalogue is the same 316). One lag inside the live
> server.json: its `versionNote` still describes 0.18.0 — a stale
> note, not the version; the version of record is the top-level
> 0.19.0 the card, server.json and Cargo.toml agree on.
> **The mirror's checked-out tree is NOT this state:** the checkout
> sits on branch `pax/template-flakes-20261209` @ `4105e51`
> (Cargo.toml 0.15.0, catalogue 254, server.json + agent-card.json
> locally modified). Quote boudoir state from `main` or from `/opt`,
> never from the checkout. Census evidence: live reads taken
> 2026-12-19 for the GQ-05 refresh of this skill.

**Pending enrolments — struck (2026-12-02).** Boudoir's README names
three **pending enrolments** (the MoonDeep interaction standard, the
cups evidence ladder, the keeper-portrait extraction sheet). The
Phase-1 census measured the catalogue directly: **166 enrolled /
0 pending** — no pending entries exist for those three or anything
else. The pending framing is therefore struck from this skill: do not
carry the three as open work, and do not "land" an enrolment the
census shows is not pending. (The pending *mechanism* in §1 — a
pending slot fulfilled by a later enrolment — remains law; what is
struck is the claim that any slot currently stands pending.) Census
evidence: `~/workspace/ntranch-skill-gaps-20261202/CENSUS.md` row 4
and `clusters/A-mcp-core.md` §3.

Families in the installed catalogue at the 2026-12-19 census, for
orientation: clothing 96, interaction 59, cookbook 53, haptics 48,
game-pattern 26, expression 8, clothing-build 4, scene-template 3,
skill 3, manga 3, style-template 3, evidence 2, character-spec 2,
drama 2, kotama-style 2, harness 2 (316 total) — re-census live
before quoting a family count; the catalogue moves.

Concurrent-lane caution (cookbook record §5): two lanes folding into
boudoir at once collided in a shared mirror (whole-file overwrites; the
drama enrolments survived because they lived in the catalogue the fold
lane never wrote). One writer per shared tree; if the tree moved under
you, restore from the pre-lane capture and re-enrol at the same freezes
into the moved catalogue — the merged census (162) is the proof shape.

## 5. Consuming templates — `template_resolve`

Enrolment (§1) is how templates get *in*; resolution is what the
catalogue is *for*. `template_resolve` binds an enrolled
clothing-family template to a body and emits a resolved document
with every measurement evaluated to metres.

- **Call shape:** `template_resolve(id, body, assignment?)` — `id`
  names the enrolled template (`garment-template/1` or
  `hair-template/1` instance), `body` is a `body-parameters/1`
  document (the closed 23-name body-quantity vocabulary), and
  `assignment` is an optional parameter assignment (numbers keyed
  by the template's declared parameter names). Other families
  refuse by name (`BDR-RESOLVE-UNSUPPORTED`) — resolution is a
  clothing-family surface, not a general template evaluator.
- **The resolve law** (the garment programme's `resolve()`,
  ported from torogao-garment; FORMATS.md §Clothing): **pure,
  deterministic, fail-closed** with typed `GTM-*` refusals —
  an unknown assignment parameter refuses `GTM-PARAM-UNKNOWN`,
  an out-of-range value `GTM-PARAM-RANGE`, a measurement naming
  an unknown body quantity `GTM-BODY-UNKNOWN`, a measurement
  that does not resolve to a positive length refuses by name.
  Nothing is defaulted silently past a refusal.
- **Measurement grammar:** a template measurement is exactly one
  of `const_m`, or `body: <quantity>` with exactly one of
  `scale` (0..=4) or `scale_param`, plus `offset_m`. The resolved
  document carries the *evaluated* values — panel `width_m` /
  `circumference_m` / `height_m`, station `anchor_z_m` — never
  the unevaluated expressions.
- **Outputs:** a garment template emits `resolved-garment/1`
  (`{format, template {format, id, version, sha256}, body {id,
  sha256}, kind, parameters, panels[], materials, coverage}` —
  the template and body are cited **by freeze hash**, so a
  resolved document names exactly what produced it); a hair
  template emits `resolved-hair/1` (same citation shape, with
  `hem_m`, `volume_scale`, `parting`, `colour`).
- **Downstream use:** the resolved document is the input the
  builders consume — it is what a `garment-fit-report/1` reports
  on (its identity is `<resolved id>-fit-report`, §4) and what
  the garment builders (torogao-garment-build / lumen-side) take
  as their measurement source. A lane that needs a garment on a
  specific body resolves through this tool; it never re-derives
  measurements from the template and body by hand. Resolution
  output is covered by the twin-run gate (§2): list + resolve
  byte-identical across runs.

## 6. Authoring — cookbooks, links, skills

The cookbook fold (0.4.0) made boudoir an authoring surface, not
just a store. Three kinds, one discipline: **structure first**
(§1) — an instance enrols only against its already-enrolled
structure, and boudoir **serves** all of it as data; it never
executes any of it.

### `cookbook/1` against `cookbook-template/1`

- The structure `cookbook-template/1` (`{format, id, version,
  provenance, step_schema, link_kinds, ache_law, execution_law}`)
  admits the vocabulary: `step_schema.step_fields` must admit the
  step core (`step_id`, `purpose`, `link`, `tool`, `bindings`,
  `gate`, `expected_output`, `verification`,
  `failure_behaviour`), `failure_behaviours` must admit `stop`,
  and the binding rule is fixed — bindings map argument names to
  `$param.<name>` references, `$step.<id>.<field>` output
  references, or literals (data for the executing client, never
  an instruction this server runs).
- A `cookbook/1` instance (`{format, id, version, provenance,
  base_template, title, summary, parameters[], links[],
  steps[]}`) names its structure in `base_template`.
  `parameters[]` are `{name, type, required, description}` with
  unique names. Every step field must be admitted by the
  structure's `step_fields`, every `failure_behaviour` by its
  `failure_behaviours`, step ids are unique, `bindings` values
  are scalars, `gate` is a string or null, and **every step's
  `link` must be one of the cookbook's declared `links[]`**.
- **The ache law, mechanically (`BDR-ACHE`):** a fixed vocabulary
  of ache override claims — `arm`, `arming`, `set_ceiling`,
  `ceiling_override`, `override_ceiling`, `bypass_decide`,
  `decide_bypass`, `override_decide`, `clamp_on_refusal`,
  `convert_refusal`, `force_execute` — refuses by name wherever
  it appears as a step key, in the intrinsic pass, before field
  law runs. A step whose resolved link is ache (namespace
  `io.github.NTRanch/ache`) must name a non-empty operator `gate`
  and carry an `ache_request` block (`{stop_path, failure_path}`,
  both non-empty); an `ache_request` block on any other step
  refuses by name. A refusal from ache terminates the step or
  branch; nothing in a cookbook converts it.
- **Execution law:** there is no `cookbook_run` tool and no
  execution path in the server. `cookbook_get` returns the plan
  as data; a client or operator executes the steps through the
  target servers, preserving each target's own authentication,
  authorization, and safety gates.

### `link-record/1` — freeze pinning

- A link record (`{format, id, version, provenance, title, kind,
  namespace, repository, role, tool_groups[], directions[],
  bloch_note, version_source}`) describes one cross-server link:
  `kind ∈ mcp-server | app | downstream-reference`; `namespace`
  and `repository` are strings or null (a present value is a
  real one, never a placeholder); `tool_groups` and `directions`
  are non-empty, stated from the target's own manifest and role.
  A link is **descriptive only** — it grants no authority,
  performs no call, and is not a publication route.
- Cookbooks pin links **by freeze**: a cookbook's `links[]` are
  `{id, sha256}` pins of enrolled `link-record/1` documents,
  resolved by the store under the same refusal law as a base —
  an absent link refuses `BDR-NOTFOUND`, a pending link
  `BDR-PENDING`, a drifted freeze `BDR-FREEZE` with both hashes
  named. Author the link record first, enrol it, read its freeze
  from the catalogue, and pin that freeze in the cookbook —
  never pin a hash you computed by hand.
- **Stale pointers of record (2026-12-19, live check):** the four
  harness link-records `ardor-t-game-1`, `ardor-t-game-2`,
  `ardor-t-mq-1`, `ardor-t-mq-2` still state their scaffolds were
  "placed in ardor on branch `pax/harness-templates-20261207` …
  in flight at this record's enrolment", and their `version_source`
  pins no landed freeze. That branch does not appear in the ardor
  mirror's branch list today, and ardor `main` carries its
  scaffolds under `ardor/scaffolds/` (25 framework scaffold trees,
  e.g. `slint-game-shell`, `gpui-dual-app`) in which none of the
  four T-GAME/T-MQ templates was found by name (grep over ardor
  main, 2026-12-19). The doctrine the records cite (Owner ruling
  2026-12-07: boudoir = catalogue of record, executable scaffolds
  live in ardor) is correctly stated — the pointers it produced
  are stale. Do not cite these four records as a landed placement;
  re-enrolling them with the landed placement and a real freeze
  (or striking them) is a separate governed act, not done here.

### `skill-record/1` — skill enrolment

- A skill record (`{format, id, version, provenance, title,
  summary, dependencies[], body}`) makes an estate skill
  document a catalogue citizen: `summary` is its trigger/scope
  statement, `body` is the skill document verbatim, and
  `dependencies` are **names recorded as data** — never enrolment
  references, never resolved against the catalogue.
- Enrol through the same governed `template_enrol` (§1):
  provenance, closed Bloch label, freeze over the document as
  authored. `skill_list` / `skill_get` serve the record as data.
  Inclusion in the catalogue does **not** by itself promote a
  document to trusted or installed status in any client — the
  catalogue is a registry of record, not an installer.

## Ladder-shape template note (Hypnosis App 1 + Uncensored, 2026-12-19)

A shipped single-ladder point shop: 39 priced entries in one
ascending ladder (25, 75, 135, 250, 350, 500, 700, 900, 1200, 1500,
1800, 2150, 2500, 2900, 3500, 4200, 4800, 5500, 6500, 7500, 8500,
9500, 11000, 12500, 14000, 16000, 18000, 20000, 22000, 24000, 26000,
28000, 30000, 33000, 36000, 40000, 45000, 50000, 60000 points),
funding named ability lines. As a template shape: one ladder, one
currency, monotonic rungs, roughly geometric growth tightening at
the top. Constants are the title's measured data; the *shape* is
the reusable part.

## 7. Landing discipline

- Land on boudoir main via the estate pattern (Git Data API, non-force),
  read back byte-identical; fast-forward the primo mirror.
- A Registry publication is a separate Owner-gated act (see
  ai-mcp-mcp-skill-async-verify-publish); preparing server.json is not publishing.
  Boudoir 0.4.0's registry attempt was blocked only by its server.json
  description (>100 chars → 422); the cure (234 → 98 chars) landed as a
  metadata correction with the version unchanged.
- **Skill-trust:** record the outcome at lane close via
  `~/workspace/bin/skill-trust.py record` (self-reported unless
  independently gated).


## Determinations of record (2026-12-19)

- **Avatar-transfer fit: NOT-FIT for boudoir** — no adapter built.
  The registry holds no node hierarchy, components or controllers
  for the transfer core to bind to; the full census evidence and
  the "what would change the verdict" conditions (a boudoir family
  enrolling actual avatar documents, boudoir taking ownership of a
  stored GLB/VRM avatar corpus, or an Owner ruling on the Bloch
  question) live at hatch
  `~/workspace/avatar-transfer-adapters-20261219/boudoir.md`
  (Owner approval 2026-12-19). Do not re-run the fit question from
  scratch; start from that record.
- **`crates/garment-build` — determination still owed.** The
  boudoir repo itself homes a full executable clothing builder
  (`crates/garment-build/src/`: `main.rs`, `lib.rs`, and the GLB
  reader in `mesh.rs`), while the ardor link-record doctrine says
  executable scaffolds live in ardor. The avatar-transfer record
  calls garment-build "the clothing builder homed in this repo"
  without naming an exemption, and no Owner ruling naming it a
  ruled exception (a builder, not a scaffold) was found in the
  records of record read for the 2026-12-19 refresh. Record the
  determination in this skill when it is made; until then, state
  the fact (builder, homed in boudoir) without claiming either
  an exemption or a violation.

## Install status (/opt) — INSTALLED, re-censused 2026-12-19

~~The 2026-12-08 figures (server 0.17.1 from branch
`pax/flake-consolidation-20261208` @ `54fe760`, suite 115/0,
installed catalogue 279 entries, resolved via a
`~/.local/share/boudoir/catalogue` symlink) are struck: every
one of them is superseded by the live census below.~~ The
surface of record is `/opt/boudoir/bin/boudoir` (the rmcp MCP
server; binary on disk dated 2026-12-16). The deployed
**version of record is 0.19.0**: the `/opt` specs pair
(server.json top-level `version` and agent-card.json
`version`) both read 0.19.0, agreeing with `Cargo.toml` on
main @ `e6d31cd` (§4). The binary itself was not
version-probed — no `--version` surface is proven for it, and
none was invoked. **10 tools**, per the live agent card —
catalogue_list, catalogue_get, template_validate,
template_resolve, template_enrol, cookbook_list, cookbook_get,
skill_list, skill_get, link_catalog. The installed catalogue
(**316 entries, all enrolled, 0 pending**) lives at
`/opt/boudoir/specs/catalogue` (316 template files beside the
manifest). Enrolment helpers stand at `/opt/boudoir/tools/`
(boudoir-enrol, boudoir-repair-freeze, dated 2026-12-08).
**Caution — the XDG catalogue is an empty stub, not a
symlink:** `~/.local/share/boudoir/catalogue` is a real
directory holding an empty catalogue (`entries: []`, no
templates) as of 2026-12-19. Do not assume a bare invocation
sees the /opt catalogue; name the catalogue explicitly
(`--catalogue` on the CLI face) when the /opt copy is meant.

## Guardrails

- **Preconditions:** the template's source and licence/provenance are recorded before enrolment; the gates in §2 (verifier clause) are the enrolment route.
- **Forbidden:** enrolling a template whose provenance is unrecorded; serving or enrolling NSFW template content into any SFW surface (bloch law — nothing crosses); folding a cookbook into the catalogue without its family and version state recorded.
- **Stop conditions:** a §2 gate refuses the enrolment — stop and record the refusal; a catalogue census that does not reconcile stops the landing.
- **Owner escalation:** a new template family, or a determination about a template's content class, is the Owner's call.

## Outputs

- **Artefacts:** the enrolled template set in the boudoir catalogue, its catalogue entry, and the enrolment record (skill-record/1) for the act.
- **Homes:** the catalogue of record under ~/.local/share/boudoir (primo) and the /opt/boudoir install's catalogue specs.
- **Formats:** catalogue.json entries in the catalogue's own schema; template files in the family's native format.
- **Verification:** the §2 gates plus a catalogue census after enrolment (validate_all) reconciling the new entries against the record.
- **Failure output:** the gate refusal or census mismatch, named per template — no partial enrolment is reported as landed.
