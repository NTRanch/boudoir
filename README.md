<p align="center">
  <img src="docs/hero-boudoir-sable.png" alt="Boudoir — Sable, boudoir's guide" width="100%">
</p>

# Boudoir

The NTRanch **NSFW template registry and resolution server** — wannier's
twin for adult production workflows. Modern MCP era only (2026-07-28),
built on rmcp under the fleet standard (D-113).

Wannier (the SFW side) is a deterministic template scaffolder. Boudoir
mirrors that discipline on the registry side: a governed catalogue of
field-strict canonical-JSON templates, each carrying a **freeze hash**
(SHA-256 of its canonical bytes), **manifest-grade provenance** (source
workflow, record, date), and a **Bloch content label** (`nsfw` /
`nsfw-pure` / `sfw`). Bloch law is the founding constraint: boudoir is
NTRanch-side; NSFW-pure content lives here and never crosses to
qompassai.

<div align="center">

<details>
<summary><strong>Tools</strong></summary>

| Tool | What it does |
| --- | --- |
| `catalogue_list` | List entries (id, family, format, freeze hash, provenance, label, status); optional family filter. Pending enrolments list with their named source. |
| `catalogue_get` | Fetch one enrolled document, freeze-verified against the manifest. Pending → `BDR-PENDING`; tampered → `BDR-FREEZE`. |
| `template_validate` | Validate a document (or an enrolled id) under its family's law; reports the freeze hash. |
| `template_resolve` | Bind an enrolled clothing template to a `body-parameters/1` document under an optional parameter assignment → `resolved-garment/1` / `resolved-hair/1`. Pure and deterministic; other families refuse by name. |
| `template_enrol` | Governed enrolment: provenance required, freeze computed, whole-catalogue census re-run with rollback on failure. A pending slot of the same id + family is fulfilled. |
| `cookbook_list` | List enrolled cookbooks (declarative multi-server step plans). |
| `cookbook_get` | Fetch one cookbook, freeze-verified. Served as data — **never executed** by this server; there is no run tool. |
| `skill_list` | List enrolled skill records (estate skill documents as catalogue citizens). |
| `skill_get` | Fetch one skill record: title, trigger/scope summary, dependencies, and the document body, served as data. |
| `link_catalog` | The cross-server link map: every enrolled link record, freeze-verified; optional `kind` filter. Descriptive only — a link grants no authority. |

</details>

<details>
<summary><strong>Families (V1)</strong></summary>

- **clothing** — the garment/hair template catalogue (78 templates:
  the generic undergarment library + the torogao cast's outfits and
  hair), enrolled by frozen copy from the garment-templates
  programme; freeze identity is the source manifests' own hashes,
  verified at harvest and again by the gate battery.
- **expression** — the Fac_ panel algebra: 21 measured key-to-key
  relations (viseme ladders, Wink2, Gaze slide, pupil maps, sparse
  brow/mouth recipes, the two composite expressions) from the
  panel-completion cure.
- **character-spec** — the foundry spec-of-record skeleton (112-entry
  expected surface) + the governed fill classes and refusals from
  torogao-canon-gap. The skeleton and fill law are the template; a
  girl's filled spec is an instance, never a template.
- **interaction** — the Kama catalogue's entry structure (schema,
  naming ruling, D-1144 source law). Its 56 entries are instances.
- **evidence** — the one-import defaults-table pattern: five evidence
  classes over 88 classified values, with the source table pinned by
  hash.

- **drama** — the hypnosis2 drama format: its definition structure
  (the T4-frozen DramaForge schema, the non-reuse law on the retired
  command id 100, the four bool slots b0–b3) and the frozen episode
  template the structure admits, enrolled by Owner ruling 2026-12-01
  after the V1 refusal. The template names its base by the schema it
  embeds; boudoir checks the freeze and the episode's field law.

Three **pending enrolments** are named in the catalogue with their
exact sources — the MoonDeep interaction standard, the cups evidence
ladder, and the keeper-portrait extraction sheet — all in flight at
harvest time. They enrol on landing through `template_enrol`; nothing
about their content is invented here.

</details>

<details>
<summary><strong>Cookbook surface (0.4.0)</strong></summary>

The cookbook fold (Owner ruling 2026-12-01) brings the wannier-style
cookbook surface home into boudoir instead of a separate server:

- **cookbook** — the cookbook structure (`cookbook-template/1`: step
  schema, link kinds, the ache non-bypass law, and the execution law,
  stated verbatim), declarative step plans (`cookbook/1`, an instance
  kind against the enrolled structure), and the link records
  (`link-record/1`) cookbooks pin by freeze. A cookbook is a
  *declarative* plan: boudoir serves it and never executes it. A step
  addressed to ache is a request record only — a step claiming to arm
  ache, alter its ceiling, bypass `decide()`, or convert a refusal is
  refused by name (`BDR-ACHE`).
- **skill** — estate skill documents enrolled as catalogue citizens
  (`skill-record/1`): title, trigger/scope summary, dependencies, and
  the body, served as data. Inclusion in the catalogue does not by
  itself promote a skill to trusted or installed status anywhere.

</details>

<details>
<summary><strong>Manga family (0.5.0)</strong></summary>

The manga enrolment (Owner ruling 2026-12-01 — boudoir is the
template home; the manga pipeline's templatable artefacts enrol
here) adds three kinds:

- **manga** — the page-spec structure (`manga-template/1`: the
  field vocabulary a page spec is authored against, the layout
  forms and corpus devices, and the composition law), the
  lettering structure (`balloon-template/1`: balloon types,
  tail styles, the geometry fit law, and the named lettering
  errors), and page specs (`manga-page-spec/1`, an instance kind
  against the enrolled structure, carrying the spec verbatim;
  the relational pass checks every field the spec uses against
  the structure's admitted vocabulary). The pipeline procedure
  itself stays in the `local-manga-pages` skill; the catalogue
  holds the structures it authors against and the specs it has
  admitted — first citizen: the pilot page spec (Alma, "First
  Light at the Creamery").

</details>

<details>
<summary><strong>Game-pattern family (0.6.0)</strong></summary>

The AGW enrolment (Adult Games Week review 2026-12-01, phase-3
lane P3-1) adds one kind:

- **game-pattern** — `game-pattern-template/1`: one game-design
  mechanism per document, generalized and game-agnostic,
  harvested from a named source game in the AGW census (26
  patterns: scene versioning and structure, relationship
  models, progression gates, crafting systems, gallery policy,
  and interactive-scene pacing). Each document carries the
  mechanism only — no assets, art, text, or code from its
  source game — with the source game cited in its provenance
  and `origin_lane: agw-review-20261201` enforced by the
  family's law. Two patterns are enrolled as `adopted` (the
  estate's defaults): flavour-vector cooking and the
  defeat-independent gallery unlock policy.

</details>

<details>
<summary><strong>Kotama-style family (0.7.0)</strong></summary>

- **kotama-style** — the Kotama-style register's structures:
  `kotama-style-spec/1` (the six register axes as field
  vocabulary plus the binding law; grammar values bind only
  from the census style spec the `local-kotama-style` skill
  pins, never from the template) and `kotama-job/1` (the
  per-character job file's field vocabulary and instance
  skeleton: keeper pin, style-spec pin, shot, SHOULD claims,
  gates, budget, delivery). Clean-room: grammar only.

Formats are specified in [FORMATS.md](FORMATS.md); the clothing
family's own spec of record is the garment programme's FORMAT.md.

</details>

<details>
<summary><strong>Bloch label set (0.8.0)</strong></summary>

The closed Bloch label set gained a third word, `sfw`, by Owner
ruling (2026-12-02): boudoir can now record an SFW enrolment as
what it is. In the same landing, the 26 game-pattern mechanisms
harvested by the AGW review — plainly-SFW mechanisms the
two-word set forced under `nsfw` at their 0.6.0 enrolment —
were re-labelled `sfw`. The set stays closed: `nsfw` |
`nsfw-pure` | `sfw`, and any other label still refuses by name
(`BDR-LABEL`). Catalogue count unchanged at 215; no template
document or freeze changed (labels are manifest metadata, not
document content).

</details>

<details>
<summary><strong>Running</strong></summary>

```
boudoir [--home <dir>] [--catalogue <dir>]
```

Catalogue root resolution: `--catalogue`, else `$BOUDOIR_CATALOGUE`,
else `./catalogue` when present, else `<home>/catalogue` (home:
`--home`, else `$BOUDOIR_HOME`, else `~/.local/share/boudoir`). The
catalogue ships in this repo under `catalogue/`.

Sessions open with `server/discover`; there is no `initialize`
handshake. Legacy contact is refused at the stdio front door with the
typed `-32022` error naming 2026-07-28 as the one supported version.

### Enrolling from the command line

`template_enrol` also has a general CLI face, `boudoir-enrol`:

```
boudoir-enrol --catalogue <dir> --document <file.json> \
    --content-label <nsfw|nsfw-pure|sfw> --provenance <file.json>
```

Every argument is required and named by the caller — in particular
`--catalogue` has **no default**: this face never resolves a
catalogue the way the server does and never targets the live
catalogue implicitly; an invocation without `--catalogue` refuses
by name. The binary calls the same dispatch the MCP verb serves, so
the governance law (`BDR-PROVENANCE`, `BDR-LABEL`, `BDR-DUPLICATE`,
family law, census-with-rollback) is identical on both faces.

> **Warning — `enrol-gw1` is a one-shot tranche artefact, not a
> general enrolment tool.** It was a garments-tranche scratch
> binary with four hardcoded enrolments (`bikini-brief-draft`,
> `bikini-brief-fit-report`, `lux-anchors`, `draft-constants`)
> targeted at the live catalogue; running it bare attempts those
> four live enrolments. Its source was removed at that tranche's
> cleanup and it is not part of this tree — a stale build artefact
> may survive in a mirror's `target/` directory. Do not run it;
> enrol through `template_enrol` or `boudoir-enrol`.

</details>

<details>
<summary><strong>Versioning</strong></summary>

Development register: **0.16.0** (two-register versioning — the
production register is a separate Owner act; no 1.0 claim).
0.10.0 lands the haptics family (`haptic-template/1`): the
haptic structure and the fleet's 18 ache character profiles
enrolled as `character-profile` instances (openble-ache
alignment tranche G2). Catalogue 215 → 234.
0.11.0 lands the `game-profile` instance law: the five
`ache.game/v1` adapter profiles enrolled with their
per-title values as declared parameters (openble-ache
alignment tranche G3). Catalogue 234 → 239.
0.12.0 lands the game-declaration format
(`ache-game-declaration/1`): a game's frozen
declaration of its `ache.game/v1` surface, binding
an enrolled game profile by freeze — Strobe's
declaration is the first enrolment (openble-ache
alignment tranche G4). Catalogue 239 → 241.
0.13.0 lands the device-profile format
(`ble-device-profile/1`): the generic-BLE enrolment
wizard's frozen device-class artefacts enrolled as
class data under the anchor split — the document
carries anchor_kind only, and the concrete anchor
lives in ache's binding, where ache's loader verifies
the completed bytes against the recorded profile
freeze (generic-BLE tranche T5). The fourteen
wizard-frozen profiles are the first enrolments.
Catalogue 241 → 256.
0.14.0 lands the device-profile revision
(`ble-device-profile/2`): the additive sibling of
the /1 format, admitting the enrolment wizard's A1
shapes — combined-stop profiles (a stop `via`) and
derived-channel profiles (a channel `derived`) —
with their full field sets, the /1 format and its
enrolments untouched (generic-BLE tranche T6). The
six A1 wizard-frozen profiles are the revision's
first enrolments. Catalogue 256 → 263.
0.15.0 lands the style-template family
(`style-template/1`): deterministic finish templates
for title art styles, measured from keeper portraits
by the finish census instrument — the structure plus
the MoonDeep instance (`moondeep-style/1`, from the
seven-keeper census) and the Strobe instance
(`strobe-style/1`, from the ten-keeper census)
enrolled (style-templates lane 20261204; reconciled
onto main in the 20261205 landing — the branch
line’s 0.13.0). Catalogue 263 → 266.
0.16.0 lands the scene-template family
(`scene-template/1`): sex-act motion grammars
harvested from shipped titles under the originals
clean-room programme's Amendment #3 harvest — the
structure plus the Aura2 instance (`act-scene/1`:
numbered act sequences, speed-variant intensity,
intro-form finishes, synchronized parallel skeletons)
and the BDSM Oasis instance
(`threshold-loop-scene/1`: position x posture loop
families, continuous animator-speed intensity,
trigger-counted threshold payoff, single-scalar
reaction ramp) enrolled (harvest scene-templates
lane 20261205). Catalogue 266 → 269.
0.17.0 lands the harness family
(`nsfw-eval-suite/1`, `nsfw-game-selftest/1`): the
Harness Programme's two NSFW content packs — T-LE-3,
the NSFW evaluation suite pack (suite definition with
its refusal policy pinned, synthetic estate-authored
control cases, scorer calibration notes, no judge
enabled), and T-GAME-3, the NSFW game selftest pack
(age-gate and content-gate refusal checks with
per-check assertion snippets) — plus four
`link-record/1` records for the executable scaffolds
the programme places in ardor (T-GAME-1, T-GAME-2,
T-MQ-1, T-MQ-2). Catalogue 269 → 275.
0.17.1 is the reconciliation landing (Owner
ruling 2026-12-07: primo/origin main is canon).
The pipeline-validation set ports from the
retired 217-entry hatch lineage: the cookbook
`hypnosis-corruption-sidescroller-pipeline` in
its struck form (24 steps; the toroei leg
removed by Owner ruling 2026-12-07, its freeze
`2775fbce` reproduced identically on canon),
plus the `boudoir`, `mesmer`, and
`mind-fall-ardor-scaffold` link-records — the
G6 scaffold pin rides inside the cookbook
`links[]`. Catalogue 275 → 279.
0.20.0 is the character-construction
reconciliation landing: the family developed
on the template-flakes line (its 0.14.0) lands
on canon whole — the family law
(`character-construction/1`), the structure
plus the four mechanism templates
(corrective-layer, part-kit,
panel-organisation, 2D-rig carrier) carrying
the game-character studies' measured census
statistics as calibration (tooling tranche
T4, game-character-re-studies 20261204).
Catalogue 316 → 321.

</details>

<details>
<summary><strong>License</strong></summary>

Apache-2.0.

</details>

</div>
