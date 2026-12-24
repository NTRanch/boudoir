# Boudoir formats

All documents are **field-strict canonical JSON**: unknown fields are
refusals, never ignored. The canonical byte form — object keys
sorted, no insignificant whitespace, standard string escapes, numbers
in the shortest round-trip decimal form — hashed with SHA-256 is a
document's **freeze hash**, its identity. (This is the form the
garment programme's FORMAT.md, the clothing family's spec of record,
states; it is the form the shipped garment catalogues were frozen
under, verified hash-by-hash at boudoir's harvest.)

Every document carries `format`, `id`, `version` (integer ≥ 1). The
native families additionally carry manifest-grade `provenance`:
`{source_workflow, record, date}`, all non-empty — missing or thin
provenance is refused by name (`BDR-PROVENANCE`).

## `boudoir-catalogue/1` — the manifest

`catalogue.json` at the catalogue root:
`{format, version, entries[]}`. Each entry is closed:
`{id, family, format, path, sha256, content_label, status,
provenance, pending_source}`. Enrolled entries carry `path` +
`sha256`; pending entries carry `path: null`, `sha256: null`, and a
`pending_source` naming the exact source that will fulfil the slot.
`content_label` is a Bloch label: `nsfw` | `nsfw-pure` | `sfw`
(the closed set; `sfw` added by Owner ruling, 2026-12-02).

## Clothing family — `garment-template/1`, `hair-template/1`

The garment programme's formats, unchanged; their spec of record is
the programme's FORMAT.md (closed 23-name body-quantity vocabulary;
a measurement is exactly one of `const_m`, or `body: <quantity>` with
exactly one of `scale` (0..=4) or `scale_param`, plus `offset_m`).
Binding (`template_resolve`) is the programme's `resolve()` law:
pure, deterministic, fail-closed with `GTM-*` refusals, emitting
`resolved-garment/1` / `resolved-hair/1`. The clothing reader lives
in the garment-build crate homed in this repo (2026-12-02,
`crates/garment-build/src/template.rs` — lineage: torogao-garment's
reader, boudoir's port and its GTM-STATION-BIND law included);
boudoir's module re-exports it, so the enrolled catalogue's own
law executes here, from the crate.

## Clothing state anatomy — `garment-template/2` (state-effects S1, 2026-12-03)

`/2` is `/1` plus one optional block, `state_anatomy` — the
template-frozen declarations the state machinery consumes
(design of record: the garment state-effects programme's
DESIGN.md §2). `/1` documents stay valid forever and are
**stateless**: a `/1` document carrying `state_anatomy`
refuses it as an unknown field (`GTM-FIELD` — the version
token is the mechanism, never a silent reinterpretation),
and any state operation against a stateless template (a
`/1`, or a `/2` with no anatomy) refuses by name
(`GTM-STATELESS`). A `/2` with no `state_anatomy` behaves
exactly as `/1`.

The block declares, all optional, at most 32 entries each:

- `tears[]` — `{id, panel, line, lip_lift_m, fray_m}`: an
  authored tear line in the panel's parameter space
  (2–64 points, every coordinate in [0, 1] — a point
  outside refuses `GTM-BOUND`, naming the point),
  `lip_lift_m` in (0, 0.05], `fray_m` in [0, 0.02].
- `displacements[]` — `{channel, panel, region {u, v},
  field {kind, dir_uv, max_slide_m}, falloff}`: one named
  state channel. Channel names are `Grm_`-prefixed
  identifiers under template-frozen governance; a name
  declared twice — across displacements and the wet
  block's cling channel alike — refuses
  (`GTM-STATE-CHANNEL`). `region` axes satisfy
  0 ≤ lo < hi ≤ 1; `field.kind` is `surface_slide` (the
  v1 field kind); `dir_uv` components in [−1, 1], not both
  zero; `max_slide_m` in (0, 0.5]; `falloff` is `smooth`.
- `fasteners[]` — `{id, kind, panels, open_dir_uv?,
  open_slide_m?}`: `kind` in {continuous, clasp, strap};
  1–16 panels, each declared. `open_dir_uv` (the opening
  direction in garment UV coordinates) and `open_slide_m`
  (the slide distance in metres) are the fastener's own
  loosening declaration — Owner ruling 2026-12-03 11:38 PT,
  adopting candidate (1) of the S4 record's `loosened`
  decision item. The pair is what makes the `loosened`
  state's `Grm_…_Loose` geometry determined. The fields
  bind the NEXT freeze: no garment frozen before this
  ruling is re-frozen by it, and frozen artefacts are
  unmodified. Reader bounds for the pair settle with the
  `Grm_…_Loose` generation follow-on; no frozen template
  carries the pair yet.
- `wet` — `{darken, roughness_hi, roughness_lo,
  cling_max, translucency, cling_channel?}`: the wet
  response curves; every scalar in [0, 1] and
  `roughness_lo ≤ roughness_hi`. `cling_channel`, when
  present, is a channel name like any other.

Every anatomy entry names a panel the template declares;
an undeclared panel refuses (`GTM-STATE-PANEL`). The
reader is the garment-build crate's `template` module;
the CLI surface is `garment-build template2 --doc <file>
[--freeze <hex>]`, which prints the anatomy and checks
the reader freeze against the loaded freeze (twin-freeze).

## Clothing wet consumer — the material-layer channel (state-effects S4, 2026-12-03)

The `wet` block declared above is consumed from S4 by the
builder, the checker, and the motion-clip garment group.
The channel is the estate's one material-layer channel:
its target is a material factor set, not geometry. The
reserved channel name is `Wet`.

**Amount law.** A state build/check may name `Wet` with
an amount in [0, 1] only where the template declares a
wet block; naming it against a template without one
refuses `GTM-STATE-WET`. The wet block's cling channel is
a morph channel whose value is a closure fraction in
[0, cling_max] (`GTM-BOUND` outside). The binding law:
the cling morph's effective value is the cling channel's
own amount when named, else `Wet × cling_max` — the wet
scalar drives cling unless the instance names the cling
channel explicitly. Build and check share this
derivation, so the artefact a build emits and the
artefact a check reconstructs are the same function of
the same amounts.

**Cling.** The cling morph is the full-closure field:
every built vertex's offset to its closest point on the
body surface, generated over the whole built vertex set
(welded seam vertices move once). At value v a vertex at
signed clearance c sits at (1 − v)·c; no vertex crosses
the surface at any value in [0, 1]. Its census is G4-S
unchanged: a wet state's table is authored from the wet
build's measured census, and a cling configuration whose
clearances do not shrink fails the dry table
`GWB-CHECK-STATE-ABSENT`.

**Factor law.** Per material style, the response resolves
against the artefact's own dry factors (albedo factor —
[1, 1, 1, 1] unless the artefact carries one — roughness
and metallic from the built material):

- albedo(w) = dry_albedo × (1 + (darken − 1)·w) per
  colour channel, alpha unchanged;
- roughness(w) = dry + (wet_end − dry)·w, with
  wet_end = clamp01(dry − (roughness_hi − roughness_lo))
  — the declared span anchored at each slot's own dry
  roughness;
- metallic(w) = dry metallic;
- transmission(w) = translucency·w.

Endpoint law: at w = 0 every factor equals the dry
factor exactly; a build naming `Wet` at 0 (or not at all)
is the dry build byte for byte, stamp included.

**Artefact stamp.** A build with Wet > 0 stamps the
resolved response into the GLB at
`extras.garment-build.wet`: `{channel, amount, slots[]}`
with per-style `{style, slots, dry_albedo, dry_roughness,
dry_metallic, wet_roughness, darken, translucency}`. The
fit report's state section carries the same response
plus the factor set evaluated at the build's amount. The
stamp is census-invariant (the output census does not
read extras).

**Check census.** `garment-build check` with an instance
runs the wet factor census on a stamped artefact: the
declaration census (the stamp's response must be the
template's wet block resolved by the law —
`GWB-CHECK-WET-RANGE`, and no slot/style the template or
the artefact does not declare — `GWB-CHECK-WET-DECL`)
and the factor census against the artefact's own
materials (wet = 0 must reproduce the dry factors
exactly — `GWB-CHECK-WET-DRY`; wet = 1 must equal the
response end — `GWB-CHECK-WET-RANGE`). The census prints
the evaluated factor table at wet ∈ {0, 0.5, 1}. A check
request naming `Wet` against an artefact with no stamp
refuses `GWB-CHECK-WET-DECL`.

**Test vector** (the contract surface other consumers
gate against — the swim-brief fixture): dry factors
albedo [1, 1, 1, 1], roughness 1.0, metallic 0.0;
declaration darken 0.62, roughness [hi 1.0, lo 0.3],
translucency 0.2. Evaluated: w = 0 → albedo
[1, 1, 1, 1], roughness 1.0, transmission 0; w = 0.5 →
albedo [0.81, 0.81, 0.81, 1], roughness 0.65,
transmission 0.1; w = 1 → albedo [0.62, 0.62, 0.62, 1],
roughness 0.3, transmission 0.2.

**The shared contract (the GB3 join).** This channel is
designed once for two consumers. GB3's sweat sub-gap
(rig-lessons L-228) consumes the same mechanics — one
bounded scalar, a per-slot response resolved against
the artefact's dry factors, endpoint identity at 0,
artefact-verified declarations, the test-vector gate
above — with its own response vocabulary in its own
format (a sheen/specular response on skin slots; sweat
does not darken albedo the way water darkens fabric).
The mechanics are shared; the vocabulary is per-surface.

## Clothing tears — construction and the torn-state gates (state-effects S5, 2026-12-03)

The `tears` declared in a template's state anatomy (S1:
each `{id, panel, line, lip_lift_m, fray_m}`, line of
2–64 panel-fraction points, `lip_lift_m` ∈ (0, 0.05],
`fray_m` ∈ [0, 0.02]) are constructed from S5 by
`garment-build build --tear <id> [--extent <e>]`,
e ∈ [0, 1] (default 1). Extent is a build parameter in
v1, not a don state and not a channel: the build stamps
it into the artefact and the fit report, and torn
builds are judged under the instance's `displaced`
state table (the don vocabulary is closed; a dedicated
torn table slot is a follow-on format question).

Construction law (deterministic; a torn build is a pure
function of template freeze, tear id, and extent):

- The tear line is resampled onto the panel by cutting
  faces segment by segment in panel-fraction space.
  Each segment's chord through a triangle is explicit
  (two edge crossings, a crossing plus an interior
  endpoint, or both endpoints interior), so the spine —
  the chain of panel vertices on the line — is
  two-sided by construction: every spine vertex carries
  faces on both sides. Cut vertices are cached per
  (edge, cut fraction), keeping the cut surface
  watertight along the line before duplication. Where
  the loft wraps, panel u is periodic: cutting works in
  a per-triangle unwrapped chart, engaged only for
  triangles whose raw u-span exceeds half the domain.
- At extent e, spine vertices with arc fraction s ≤ e
  are duplicated per face side. The copies are offset
  along the panel normal by ±`lip_lift_m` ·
  profile(s)/2, with the fixed profile
  profile(s) = sin(π·s) over the line's own arc
  fraction — zero at both ends of the line, peak at its
  midpoint, and independent of e, so separated-prefix
  length and lip separation are non-decreasing in e by
  set inclusion on the discrete spine. (An
  extent-renormalised profile oscillates against the
  grid; DESIGN §3.4's "peak at the separation tip"
  cannot also vanish at that same endpoint, so the
  peak sits at the line's midpoint.)
- Fray: each lip copy is offset within the surface,
  perpendicular to the spine direction, sign alternating
  with chain position, magnitude `fray_m` · (0.5 +
  0.5·h), where h is a splitmix64 hash of (template
  freeze, tear id, source vertex index) mapped to
  [0, 1). The offset is identical for both copies of a
  vertex, so fray never enters the separation measure.
  No RNG anywhere in the construction.
- Extent 0 runs no tear stage at all: the build is
  byte-identical to the untorn build.
- The tear stage runs after the worn clearance gate:
  torn lips gate on the torn census and the TEAR gates
  below (DESIGN §6 rule 3), not on the worn bar.

Stamp: GLB `extras.garment-build.tear`:
`{id, panel, extent, template_freeze, lip_lift_m,
fray_m, spine: [{s, a, b}]}` where `a`/`b` are the two
lips' UNFRAYED positions at each spine vertex. The fit
report's state section carries the same tear plus its
measured census.

Check-side torn-state gates (`garment-build check
--state <torn table state> --tear <id> --extent <e>`
restating the build): stamp/request skew refuses
`GWB-CHECK-TEAR-DECL` (no stamp for a named tear, id or
extent mismatch, template-freeze mismatch, a stamp tear
the template does not declare, panel/scalar mismatch).
The census then measures the artefact against the
declaration:

- Lip identification is a pair decision, not two
  independent nearest searches: both copies of a vertex
  carry the same fray vector, so the true pair's
  separation equals the declared profile value to float
  precision and its midpoint lies within `fray_m` of
  the spine position. Candidate pairs (vertices within
  `fray_m` + 0.5 mm of each unfrayed lip position) are
  scored on those two facts, separation error dominant.
  At the line's ends the profile vanishes and the two
  copies coincide in position; they are still two
  vertex entries, and the search treats them so.
- `GWB-CHECK-TEAR-SEPARATION`: measured lip separation
  vs `lip_lift_m` · profile(s) at every spine vertex;
  bar = profile ± (`fray_m` + 0.5 mm).
- `GWB-CHECK-TEAR-FRAY`: the fray census reads each
  winning copy's offset projected onto the
  construction's fray axis — cross(lip normal, spine
  tangent) — inside `fray_m` (+1 µm float epsilon).
  The projection is the measure, not a tolerance:
  pair-substitution error lives along the tangent
  (chain spacing) and the normal (profile slope), both
  orthogonal to the fray axis, and read 85 µm over band
  unprojected on a legitimate `fray_m` = 0.002 build.
- `GWB-CHECK-STATE-VOID` (the G4-S void family): at a
  well-open spine vertex (profile ≥ 1/2), no panel
  triangle still incident to the vertex's untorn
  position may span the slit midpoint, and a spine
  vertex with no lip pair at all counts covered.
  Incidence, not bare distance: strip refinement leaves
  T-junction vertices on neighbouring facets' interiors,
  so an unrelated facet can pass through a midpoint on
  the same sheet.
- Build-side refusals: naming an undeclared tear id is
  `GTM-STATE-TEAR`; extent outside [0, 1] is
  `GTM-BOUND`; the builder also refuses a torn build
  whose own census fails the TEAR bars above.

Fixtures of record: `prima-blouse-tear.json` (the cured
blouse pattern + tear `tear_front`, freeze
13cdbb8ce153bcf9d3d67228b0206262bb15024940bb0ffe28654475ae6906ca)
with `prima-blouse-tear-instance.json` (freeze
01cdf0beae35553289cae5a29465af12f600cd907f10d336846e3fb9cfbdd507);
`bikini-brief-tear.json` (torogao-side content, crate
fixture only — enrols in no catalogue; tear
`tear_front_slash`, freeze
905f5f103c8b1869bfc3c25147a5217354b15c9136e7d25b23708149c46b32af)
with `bikini-brief-tear-instance.json` (freeze
2ba1da874bdbcb4e2b6ddbfad17ee62c9ff1439ba6aa9e782fcbc2ab332c8be3). Torn tables are authored from
the torn builds' measured censuses, never invented.

Test vectors (extent 1.0, displaced): brief `tear_front_slash` — separated 131 spine
vertices, max separation 0.005000 m (err 0.000003 m),
max fray 0.000996 m, void 0/68, GLB sha256
f5bf711293beae2ddfe63f45b641656c8939e78e6ea6bd457b7734e6b776471a;
blouse `tear_front` — separated 295 spine vertices,
max separation 0.003999 m (err 0.000194 m), max fray
0.001500 m, void 0/152, GLB sha256
9ca0118f56b6a9fba99236ac4655830926e0a1872170bc727ba66d9200ffff5b.
Extent 0 builds are byte-identical to the untorn
builds of the same templates (brief
a0b7148b430e03435702def1cff630c9113350d0a7faec693ec5435aef3d623b;
blouse-tear template
a9d1aef913e4fde15cae61a6b7b64f560112d88f95a58e5fd848016dfcc98cde).


## Clothing-build family — `garment-draft/1`, `garment-anchors/1`, `garment-fit-report/1`, `draft-constants/1`

The G-W1 clothing foundry's document formats (design of record:
`~/workspace/clothing-foundry-design-20261201/DESIGN.md` §5; enrolment
record: `~/workspace/fleet-buildout-20261201/GARMENTS-RECORD.md`).
The formats' executing law is the builder itself — since 2026-12-02
the `garment-build` crate homed in this repo (`crates/garment-build`;
the twin implementations in torogao/lumen remain pinned by
cross-implementation hash agreement, gate T-G6); boudoir's reader
(`src/buildfmt.rs`) is the registry law AND executes the crate's own
readers beside it: the draft and anchors exemplars must parse under
the crate's draft/anchors readers, and the constants exemplar must
agree with the crate's embedded constants. `garment-fit-report/1`
is the named exception — the builder carries no report reader, so
the registry law remains its executing law. Field-strict at the
top level, version pinned at 1, and identity by each format's own
rule — `garment-draft/1` and `garment-anchors/1` carry `id`;
`garment-fit-report/1` is identified by the resolved document it
reports on (`<resolved id>-fit-report`); `draft-constants/1` is a
singleton (`draft-constants`). Enrolled exemplars are the foundry's
F1 fixture outputs (draft + fit report), the Lux tranche anchors,
and the builder's constants document, frozen verbatim — their
manifest freezes are the builder's own freezes. Built garment GLBs
do **not** enrol (artefacts, not templates).

## Clothing behaviour — `garment-behaviour/1`

The cloth behaviour spec (animation quality-gap programme,
Lane GC, item C1; landed 2026-12-02). A behaviour document
classifies one enrolled `garment-template/1` — a garment-level
`default` plus optional per-panel overrides — into the crate's
behaviour vocabulary, exactly one class per panel:

- `rigid` — no deformation; the panel follows a single named
  `anchor_joint`. No correctives, no bake.
- `fitted-flex` — bone-follow skinning (the builder's W-5
  transfer) plus zero or more corrective morph channels
  authored like `Fac_` channels: `{channel, driver_joint,
  angle_lo_deg, angle_hi_deg}`, ramping 0 → 1 over the range.
- `loose` — motion from a deterministic authoring-time
  simulation baked to frozen data; the document carries the
  bake's identity `{source, artefact_sha256, frame_start,
  frame_end, channels[]}`. Simulation is authoring-time only;
  the shipped artefact is the frozen bake (D-1397). A loose
  panel with no bake identity refuses.

The optional `material` block is the C2 sheen/gloss parity
surface: `{treatment: "toon-gloss/1", sheen: {color[3],
roughness}, gloss_roughness, base_colors?}` in glTF terms (a
`KHR_materials_sheen` layer over a toon base). `base_colors`
(material name → linear RGB) exists for built GLBs whose stub
materials carry no base colour of their own; it is
presentation data for a treatment applier, never a canon
source. The builder
does not yet consume the block when lofting — built GLB
materials are name-only PBR stubs today — so the block is the
spec the material-parity tranche builds against, validated
here so no document can promise a treatment in undefined
terms.

Executing law: the `garment-build` crate's behaviour reader
(`crates/garment-build/src/behaviour.rs`), CLI surface
`garment-build behaviour --doc <file> [--freeze <hex>]`.
Refusals: wrong format `GWB-INPUT-KIND`; class/route
violations `GWB-BEHAVIOUR` naming the panel and the number;
freeze discipline is the family's (dialect A or B, verified by
the crate's `verify_freeze`). Identity by `id`; the document
names its template by the template's `id`. Classifications of
record ship as crate fixtures (`prima-behaviour.json`,
`wrenna-behaviour.json` — the cast's two admitted fitted
outfits; unadmitted panels carry no behaviour claim).

## `expression-template/1`

`{format, id, version, provenance, panel, relations[]}`. Each
relation: `{key, kind, terms[], detail, evidence, flags[]}` with
`kind ∈ linear | slide | planar-map | composite` and terms
`{key, coefficient}`. Term keys use the source record's own names
for the panel's base keys. Relations carry their measurement
evidence and inherit source defect flags by name — a flag is part of
the template, not a footnote.

## `character-spec-template/1`

`{format, id, version, provenance, surface[], fill_classes[],
refusals[]}`. `surface[]` entries are `{name, class}` (the expected
surface of a spec of record; `class` is the entry's kind in the
source census). `fill_classes[]` are `{class, rule}` — the governed
classes under which a skeleton slot may be filled. `refusals[]`
states what the fill law refuses, by name. A filled spec is an
instance of this template, never itself a template.

## `interaction-template/1`

`{format, id, version, provenance, entry_schema, naming_ruling,
source_law}`. `entry_schema` is `{entry_fields[], template_block[],
rating_fields[]}` — the field structure entries are authored
against. `naming_ruling` and `source_law` carry the family's naming
and provenance law verbatim in substance; entries themselves are
instances.

## `evidence-template/1`

`{format, id, version, provenance, classes[], total, source_table}`.
`classes[]` are `{class, count, rule}` and their counts must sum to
`total` — a table whose classes do not sum is refused. `source_table`
pins the measured source by `{path, sha256}`.

## Instance kinds (V2, Owner ruling 2026-12-01)

The V1 taxonomy enrolled structures only; the documents authored
*against* those structures had no kind and were refused at the
boundary. V2 adds one instance kind per family that has instances
waiting. The general law: an instance names its base in a
`base_template` reference — `{id, format, sha256}`, exactly — and
enrols **only** against an already-enrolled structure. An
unresolvable base refuses by name (`BDR-NOTFOUND`); a pending base
refuses by name (`BDR-PENDING`); a base whose enrolled freeze
differs from the named one refuses (`BDR-FREEZE`). Provenance law is
unchanged (`BDR-PROVENANCE`), and the conformance census re-runs
the relational law, so a base that moves under its instances fails
the census.

### `garment-instance/1` (clothing family)

A garment instance: template (frozen) + body binding +
state (state-effects programme S1, 2026-12-03; design of
record DESIGN.md §§2–3, §6). Fields, field-strict at every
level: `format`, `id`, `version` (≥ 1), `provenance`
(manifest-grade), `base_template` (the family's
`{id, format, sha256}` reference; format is
`garment-template/1` or `/2`), `body` (`{id, sha256}` —
the body binding), `rest_state`, `states`.

`rest_state` is `{state, channels?}`: `state` is a name
from the closed don set — worn, loosened, displaced,
off_held, off_dropped, absent — and `channels` maps state
channel names to rest values in [0, 1]. The relational law
binds the vocabulary to the base: every named channel must
be declared by the base template's state anatomy; against
a stateless base every channel refuses by name, as does
any non-`worn` rest state or state table.

`states` carries the per-state **G4-S declaration
tables**: one table per state (the rest state's table is
required — a state with no table refuses), each a list of
`{panel, shell, expect}` rows over populations, unique per
(panel, shell). `expect` is `clear` (the worn bar
verbatim), `void` (the population is expected absent), or
`contact` — which adds `depth_m`, a [min, max] envelope
with −0.5 ≤ min ≤ max ≤ 0, and `negatives`, `zero` or
`nonzero`: the population is expected to press or cross,
and a census reading outside the envelope fails in either
direction (the absence of a declared contact is the
planted wrong-state failure, `GWB-CHECK-STATE-ABSENT`, at
census time — S2's gate; S1 carries the tables and their
law). Undeclared populations default to `clear`;
declarations change only by editing this frozen document,
never by a build or a flag. State-law violations refuse
`GWB-INSTANCE`, naming the field, state, or channel. The
reader is the garment-build crate's `instance` module;
the CLI surface is `garment-build instance --doc <file>
[--freeze <hex>] [--base <file> | --base-pending]` —
with no base flag the relational stage reports NOT RUN,
never silently passed.

### State builds, `Grm_` morphs, and the G4-S census (state-effects S2, 2026-12-03)

S2 makes the S1 declarations executable. A **state build**
(`garment-build build --template <t> --instance <i>
[--instance-freeze <hex>] --state <name> [--channels
Grm_X=0.5,...]`) consumes a `garment-template/2` and a
`garment-instance/1` whose base law enrols that template:
the instance's rest state must be among the build states,
every channel amount names a displacement the template
declares (`GTM-STATE-CHANNEL` otherwise, and amounts
outside [0, 1] refuse `GTM-BOUND`), and the instance body
must be the build body. The build generates, per declared
channel, the unit displacement field by the
**surface-slide solve** — the panel-space direction
mapped through each triangle's UV Jacobian, integrated
in steps along the panel surface with re-projection to
the vertex's rest signed clearance, falloff-weighted,
and bounded by the declaration: no realised delta
exceeds `weight x max_slide_m`. Free-form vertex pushes
do not exist in this machinery (DESIGN.md SS2; the solve
honours the posed-envelope corollary: fields generate on
the built panel vertex set, never a re-draft).

Emission law: when every amount is 0 (in particular the
rest state), the build emits **no morph targets and no
state report section** — the artefact is byte-identical
to the stateless build of the same garment. When any
amount is nonzero, every mesh of the artefact carries
one morph target per declared channel, in declaration
order, named in `extras.targetNames`; the deltas are the
unit field scaled by the amount, so a build at amount
*a* is exactly *a* times the unit field (the
displacement is linear in the channel value by
construction). The fit report gains a `state` section
tracing each emitted channel to its declaration (panel,
region, direction, slide bound, moving-vertex count).

The **G4-S census** judges a built artefact per (panel,
body shell, state) against the instance's frozen state
tables, on the densified surface census (4 samples per
triangle, the L-221 point-to-triangle semantics):
declared `clear` populations must read zero negatives
(`GWB-CHECK-DENSIFIED`); declared `contact` populations
must read nonzero negatives inside the declared depth
envelope — too shallow or absent refuses
`GWB-CHECK-STATE-ABSENT`, too deep refuses
`GWB-CHECK-STATE-ENVELOPE`; a declared `void` (an
interior population that must stay empty of surface)
refuses `GWB-CHECK-STATE-VOID` when the surface enters
it. Undeclared populations default to `clear`. The
census runs inside every state build and standalone as
`garment-build check --instance <i> --base <t> --state
<name> [--channels ...]`, which restates the build's
amounts: the artefact's channel set must equal the set
the amounts imply (`GWB-CHECK-STATE-CHANNELS`), and
every channel the artefact carries must be declared
(`GTM-STATE-CHANNEL`). G4-S runs on the pieces form;
the sewn form refuses by name (`GWB-CHECK-STATE-FORM`)
because panel attribution is per-mesh. G4-S does not
replace bar G4: an artefact whose worn fit fails G4
still fails `check` overall — G4-S is the state-aware
reading of the same census, and a declared contact is
how a real population is carried honestly instead of
loosening G4.

`garment-build state-fit --glb <base pieces> --target-glb
<posed pieces> --template <t> --channel <Grm_> --body-glb
<b> --report <base fit report>` fits a hand-posed target
back to a candidate declaration: a two-parameter search
(direction, slide bound) over the builder's own field
family, judged by relative residual against the 0.35
bar. A pose the slide family cannot express — the
loose-bake case — refuses `GWB-STATE-FIT` and emits no
declaration; a fitting candidate is printed as a
candidate only (adopting it into a template is a
separate, governed act). Panel UVs in built artefacts
are atlas-mapped; the fit report's `panels[].uv_rect`
is the un-mapping back to panel parameter space, and
the state machinery always works in the un-mapped
fractions.

### Off builds — the don/doff selection forms (state-effects S3, 2026-12-03)

S3 emits the `off` forms of DESIGN §3.3:
`garment-build offbuild --glb <worn.glb> --template
<template/2> --form held|dropped --out <file.glb>` converts
a worn garment-build GLB into the build a runtime draws
for the `off_held` / `off_dropped` states. The conversion
is a pure function of the worn GLB bytes (deterministic;
twin runs byte-identical; the gated build path is
untouched): the `skins` array and every node's `skin`
field are dropped, the body skeleton nodes are dropped
(the garment meshes become the scene roots), `JOINTS_0` /
`WEIGHTS_0` attributes and all morph `targets` are
dropped — state morphs belong to the worn form; an off
garment is a rigid prop in v1 — and positions, normals,
UVs, tangents, indices and materials carry over
unchanged. The output stamps `off_form`, `off_state` and
`off_source_sha256` into `extras.garment-build` beside
the source build's own extras. The template must declare
fasteners: a stateless template, or one whose anatomy
declares none, refuses `GTM-STATE-OFF`, as does a source
GLB with no `extras.garment-build` block; an unknown form
token refuses `GWB-STATE-OFF-FORM`. v1 limit, named
(DESIGN §3.3): `held` and `dropped` carry the same
geometry — the worn build rigid-posed; a draped dropped
form awaits a loose behaviour bake. Off builds are not
census artefacts (they are not worn); G4-S does not apply
to them. The motion-clip side of S3 — the garment
channel group, the don state machine, and `off_held`
parenting — lives in the torogao-motion-clip crate's
`garment` module (format `torogao-motion-clip-garment/1`,
a sibling document under the clip format's §11 version
law; see the S3 record).
### `expression-adaptation/1` (expression family)

A per-girl Fac_ panel subset:
`{format, id, version, provenance, base_template, delta, panel,
pin, subject}`. `base_template` names an `expression-template/1`.
`delta` is the whole content — `{added_keys[], removed_keys[],
base_key_count, panel_key_count, deviations[], inherited_flags}`,
plus an optional `note` — under the arithmetic law
`panel_key_count = base_key_count + |added| − |removed|`.
Relationally: every removed key must be a key of the base algebra
(an unknown key refuses by name); every added key must be a named
addition the base does not already carry, prefixed by the
adaptation's `panel`. `deviations[]` are `{name, detail, evidence}`
— named, evidenced, never silent. `pin` is `{artefact, glb_sha256}`
plus an optional `pin_target_count`; the pin hash is carried as
recorded in the source record (one subset's pin predates the
full-hash discipline and carries a recorded prefix).

### `interaction-entry/1` (interaction family)

A Kama catalogue entry, its fields verbatim:
`{format, id, version, provenance, base_template,
catalogue_sha256, …entry fields}`. `base_template` names the
enrolled entry structure (`kama-entry-structure`, an
`interaction-template/1`); `catalogue_sha256` pins the source
catalogue's freeze. The entry's own `id` is the document id.
Relationally, the admitted field vocabulary is the structure's
`entry_schema.entry_fields` plus the catalogue of record's
attested extension fields — `audit_source`, `lily_source`,
`producibility`, `sos_source`, `sos_variants`, `stage_arc`
(cross-reference and provenance fields the catalogue's series
carry). Any other field refuses by name. Every entry must carry
the core fields (`ache_toy_applicability`, `confidence`,
`confidence_basis`, `id`, `name_en`, `name_en_provenance`,
`ratings_estate_assigned`, `template`); its `template` block's
keys are exactly the structure's `template_block`, and its
`ratings_estate_assigned` keys exactly the structure's
`rating_fields` — ratings and exclusions ride verbatim, never
edited to fit.

### `interaction-scene-template/1` (interaction family)

A filled scene template under the MoonDeep interaction standard:
the standard's own §7.1 record fields (`beats`, `carriers`,
`consent`, `deviations`, `expression_arc`, `format`, `freeze_hash`,
`geometry`, `id`, `kama_ref`, `loop`, `provenance`,
`spectacle_attestation`) plus `version`, `base_template`, and an
optional `origin_freeze` carrying the source artefact's own
freeze. `base_template` names the enrolled standard
(`moondeep-interaction-standard`). The kind's name differs from
the standard's in-document dialect (`interaction-scene-template/1`
in the standard's own spelling collided with the entry-structure
kind's name at the V1 boundary) — the enrolled document is the
source artefact with `format` renamed, `version` and
`base_template` added, and its freeze recomputed.

**Freeze law (this kind only):** the freeze is the SHA-256 of the
canonical form with the `freeze_hash` field *omitted* — the
standard's own discipline (§7.1: the record carries its freeze,
computed with the field omitted). Every read, census, and
validation of a scene document uses the omit-law; a stated
`freeze_hash` that does not recompute is a `BDR-FREEZE` refusal.
All other kinds freeze over their whole canonical form, as
before.

Relationally: the document's fields must be exactly the
standard's `entry_fields` (plus the envelope members above), and
every nested block's subfields must be among the subfields the
standard's `template_block` admits for that block (dotted paths).
The law is a subset law, never a completeness law — a scene whose
`consent` carries only `state_mechanic: "none"` is conforming.
The in-document `provenance` is the standard's own dialect
(`{origin_lane, content_label, authored, sources}`), validated by
this same subset law; manifest-grade provenance rides the
enrolment argument, as the clothing family's does.

## Drama family (Owner ruling 2026-12-01)

The drama family carries the estate's drama format —
`hypnosis2-drama-format/1`, the DramaForge format
frozen at the hypnosis2 programme's T4 spec freeze.
Boudoir refused this enrolment at V1 (`BDR-FORMAT`:
the family did not exist) and V2 deliberately added
no families; this section is the ruling that adds it.

### `drama-template/1` (structure)

The format-definition structure:
`{format, id, version, provenance, format_id,
schema, source_law}`. `schema` is the frozen format
schema verbatim (the DramaForge schema document,
generated from the format's own code so code and
document cannot drift); `format_id` names the
template format it defines; `source_law` carries
the family's provenance and evidence law in
substance (the T4 freeze, the command table's
INFERRED evidence class, the original/estate state
distinction).

The structure's own law is T4-shaped. Its command
set must not carry id **100** — in the original,
100 is the text-segment player, and the estate set
does not reuse it (the estate WAIT is 700); a
structure carrying 100 refuses by name. Its command
record must carry the four bool slots `b0`–`b3`
(the T4 restoration), and its text-line shape the
five language fields plus `mRating` / `mExpression`.

### `hypnosis2-drama-format/1` (template)

The DramaForge enrolment document, an artefact
frozen by the hypnosis2 programme:
`{format, id, version, provenance, schema,
episode}` — the embedded schema plus the template
episode (script / text / choice script / choice
text files). Its freeze of record is the T4 freeze
(FREEZE-T4.md); the enrolled document is that
artefact byte-for-byte, never reshaped to fit.

**Base law (this kind only):** the document names
its base by content, not by a `base_template`
reference — the schema it embeds. Enrolment
resolves the enrolled `drama-template/1` structure
whose `format_id` the document's format names: no
enrolled structure refuses by name (`BDR-NOTFOUND`),
a pending structure refuses by name (`BDR-PENDING`),
and an embedded schema that does not freeze
identically to the structure's schema refuses
(`BDR-FREEZE`, both hashes named). The episode is
then validated against that schema's field law:
every file one of the schema's shapes, field-strict
at every level (a `b4` slot refuses by name; the
restored `b3` is carried); every `commandId` a
member of the estate command set — the retired
pre-T4 shape, an authored `commandId: 100`, refuses
by name under the non-reuse law; OPTION headers
only inside choice files, CHOICE never inside one.
The full DramaForge validator laws (binding-key
resolution across an episode set, the termination
walk) remain the format's own tooling; boudoir's
law is the enrolment law above. As everywhere in
this catalogue, the conformance census re-runs the
relational law, so a structure that moves under its
templates fails the census.

## Cookbook family (the cookbook fold, Owner ruling 2026-12-01)

The cookbook surface folds into boudoir as an extended toolset —
one server, one catalogue, one enrolment discipline. Three kinds:

### `cookbook-template/1` — the cookbook structure

`{format, id, version, provenance, step_schema, link_kinds,
ache_law, execution_law}`. `step_schema` is `{step_fields[],
failure_behaviours[], binding_rule}`: the admitted step vocabulary,
the admitted failure behaviours, and the binding rule (bindings map
argument names to `$param.<name>` references, `$step.<id>.<field>`
output references, or literals — data for the executing client,
never an instruction this server runs). `step_fields` must admit
the step core (`step_id`, `purpose`, `link`, `tool`, `bindings`,
`gate`, `expected_output`, `verification`, `failure_behaviour`);
`failure_behaviours` must admit `stop`. `ache_law` and
`execution_law` carry the family's two governing laws verbatim in
substance: a step addressed to ache is a request record only, and
boudoir serves cookbooks — it never executes them.

### `cookbook/1` — a declarative step plan (instance kind)

`{format, id, version, provenance, base_template, title, summary,
parameters[], links[], steps[]}`. `base_template` names the
enrolled cookbook structure under the general instance law.
`parameters[]` are `{name, type, required, description}`, names
unique. `links[]` are `{id, sha256}` pins of enrolled
`link-record/1` documents, resolved by the store under the same
refusal law as a base: an absent link refuses by name
(`BDR-NOTFOUND`), a pending link by name (`BDR-PENDING`), a drifted
freeze (`BDR-FREEZE`, both hashes named). `steps[]` are
`{step_id, purpose, link, tool, bindings, gate, expected_output,
verification, failure_behaviour}` plus an optional `ache_request`;
step ids are unique, `bindings` values are scalars, `gate` is a
string or null. Relationally: every step field must be admitted by
the structure's `step_fields`, every `failure_behaviour` by its
`failure_behaviours`, and every step's `link` must be one of the
cookbook's declared `links[]`.

**The ache law, mechanically.** A fixed vocabulary of override
claims — `arm`, `arming`, `set_ceiling`, `ceiling_override`,
`override_ceiling`, `bypass_decide`, `decide_bypass`,
`override_decide`, `clamp_on_refusal`, `convert_refusal`,
`force_execute` — refuses by name (`BDR-ACHE`) wherever it appears
as a step key, in the intrinsic pass, before field law runs. A step
whose resolved link is ache (its link record's namespace is
`io.github.NTRanch/ache`) must additionally name a non-empty
operator `gate` and carry an `ache_request` block — `{stop_path,
failure_path}`, both non-empty — and an `ache_request` block on any
other step refuses by name. A refusal from ache terminates the step
or branch; nothing in a cookbook converts it.

**Execution law.** There is no `cookbook_run` tool and no execution
path in the server. `cookbook_get` returns the plan as data; a
client or operator executes the steps through the target servers,
preserving each target's own authentication, authorization, and
safety gates.

### `link-record/1` — one cross-server link

`{format, id, version, provenance, title, kind, namespace,
repository, role, tool_groups[], directions[], bloch_note,
version_source}`. The document's `id` is the link id cookbooks pin.
`kind ∈ mcp-server | app | downstream-reference`; `namespace` and
`repository` are strings or null (a present value is a real one,
never a placeholder); `tool_groups` and `directions` are non-empty
string arrays, stated from the target's own manifest and role. A
link is descriptive only: it grants no authority, performs no call,
and is not a publication route.

## `skill-record/1` (skill family)

`{format, id, version, provenance, title, summary, dependencies[],
body}`. An estate skill document as a catalogue citizen: `summary`
is its trigger/scope statement, `dependencies` are names (skills,
servers, libraries the skill relies on) recorded as data — never
enrolment references, never resolved against the catalogue — and
`body` is the skill document verbatim. `skill_get` serves the
record as data; inclusion in the catalogue does not by itself
promote a document to trusted or installed status in any client.

## The manga family

The manga family's templates are the manga pipeline's
(`local-manga-pages`: spec → art → composed page) reusable
artefacts, enrolled under the template-home ruling (Owner,
2026-12-01). The pipeline procedure itself stays in the skill;
the catalogue holds the structures it authors against and the
specs it has admitted.

### `manga-template/1` — the page-spec structure

`{format, id, version, provenance, top_level_fields[],
page_fields[], font_fields[], row_fields[], panel_fields[],
art_fields[], tone_fields[], balloon_fields[], gen_fields[],
bw_fields[], reading_directions[], layout_forms[{name, rule}],
devices[{name, rule}], composition_law, source_law}`. The field
lists are the admitted vocabulary of a page spec: every block a
spec may carry (page, font, row, panel, art, tone, balloon,
gen, and the `bw` conversion-parameter block) with its admitted
fields, censused from the pipeline of record and the admitted
pilot spec. `layout_forms` and `devices` carry the corpus
devices (splash-dominant layout, speaker colour channels,
system-exposition box, heart-mark punctuation, variant-frame
set, cover-colour reservation) as named forms with their
rules. `composition_law` states the pipeline's determinism:
same spec plus same art gives a byte-identical page.

### `balloon-template/1` — the lettering structure

`{format, id, version, provenance, types[{name, shape,
tail_default}], tail_styles[], sfx{name, law}, fit_law,
named_errors[]}`. The lettering engine's balloon types
(speech, thought, narration, internal, shout) with their
shapes, the admitted tail styles, and the geometry fit law:
text is fitted by shape geometry and fails closed with a
named error (`TextFitError`, `UnknownBalloonType`,
`UnknownBalloonKind`, `UnknownTailStyle`) — never a silent
overflow. A type's `tail_default` must be one of the admitted
tail styles; a tail is drawn only when the balloon carries
`tail_to`. `sfx` is a separate kind: free sound-effect text,
not a balloon.

### `manga-page-spec/1` — a page spec (instance)

`{format, id, version, provenance, base_template{id, format,
sha256}, spec}`. An instance kind against the enrolled
page-spec structure, carrying the spec document verbatim
under `spec`. The relational pass checks every field the
spec uses — top level, page, font, rows, panels, and the
nested art/tone/balloon/gen/bw blocks — against the
structure's admitted vocabulary, and the spec's
`reading_direction` against the admitted directions; an
unadmitted field refuses by name (`BDR-FIELD`).

## The game-pattern family (AGW enrolment, 2026-12-01)

### `game-pattern-template/1` — a game-design mechanism

`{format, id, version, provenance, pattern_kind, mechanism,
inputs[], state[], rules[], gates[], source_game, origin_lane,
adoption}`. One mechanism per document, generalized and
game-agnostic, harvested from the source game named in
`source_game` and cited in the document's provenance. The
document carries the mechanism only — no assets, art, text, or
code from the source game. `origin_lane` must be
`agw-review-20261201` (the harvesting lane); any other value
refuses by name (`BDR-FIELD`). `adoption` is `candidate` (a
harvested mechanism, available for use) or `adopted` (ruled a
default — a pattern card other work follows). Labels follow
boudoir's closed set. At enrolment (0.6.0) the set held only
`nsfw` | `nsfw-pure`, so all 26 mechanisms filed under `nsfw`
whatever their own content; by Owner ruling (2026-12-02) the
set gained `sfw` and the 26 — plainly-SFW mechanisms — were
re-labelled `sfw` (0.8.0).

## The kotama-style family

The kotama-style family's templates are the Kotama-style
register's (`local-kotama-style`: the style-register stage of
the character-art pipeline) reusable artefacts, enrolled under
the template-home ruling (Owner, 2026-12-01). The pipeline
procedure itself stays in the skill; the catalogue holds the
structures it authors against. Clean-room law: grammar only —
no source character, asset, costume, or composition is a value
in any document of this family.

### `kotama-style-spec/1` — the style-spec structure

`{format, id, version, provenance, axes[{fields[], name,
rule}], binding_law, source_law, spec_fields[]}`. The six
register axes (palette, line, shading-cel, lighting,
composition, proportions) as field vocabulary plus the
binding law: a style-spec document authored against this
template becomes the register's canon when the skill binds it
by path + sha256; grammar values live only in that bound
document, never in this template.

### `kotama-job/1` — the job structure

`{format, id, version, provenance, budget_fields[],
delivery_fields[], gate_vocabulary[], instance_skeleton,
refusals[], shot_classes[], shot_fields[], should_axes[],
source_law, style_spec_fields[], subject_fields[],
top_level_fields[]}`. The field vocabulary of a per-character
job file — subject keeper pin, style-spec pin, shot, SHOULD
claims, gates, budget, delivery — plus the instance skeleton
a job is authored from. The skeleton's `format` must name
this kind. A job whose keeper or style-spec pins do not
verify refuses by name (`KEEPER-PIN`, `SPEC-PIN`) in the
pipeline; field and budget violations refuse as `JOB-FIELD`
and `BUDGET`.


## The style-template family

The style-template family's templates are deterministic
finish templates for title art styles, enrolled under
the template-home ruling (Owner, 2026-12-01) on the
commission of 2026-12-04: a title's art style, measured
from its keeper portraits by the finish census
instrument of record (the Desperado rev5 census —
seeded k-means palettes, tone partition, line census,
face-crop skin, eye band, frame-band background), so a
portrait of a NEW character can be struck in the style
from the template alone — census → spec → strike →
finish-gate — without a per-character style
rediscovery. A template carries the FINISH only: no
character's identity features, proportions, or keeper
image is a value in any document of this family;
keepers stay in their title trees as sources of
record, pinned per instance by sha256.

### `style-template/1` — the finish-template structure

`{format, id, version, provenance, sections[],
spec_fields[], envelope_terms[], slot_names[],
procedure, binding_law, source_law}`. The section
vocabulary an instance carries (census_spec,
prompt_skeleton, negative_register,
acceptance_envelope, sources), the admitted
census-spec fields, envelope term names, and
prompt-skeleton slot names, plus the procedure and
the binding/source law. The structure carries
vocabulary and law only — measured values live in
the instances, never here.

### `moondeep-style/1` / `strobe-style/1` — title instances

`{format, id, version, provenance,
base_template{format, id, sha256}, title, census_spec,
prompt_skeleton{skeleton, slots[], sampler},
negative_register[], acceptance_envelope{terms[{term,
min, max}], law}, sources[{character, path, sha256,
face_bbox}], procedure}`. One title's measured finish:
the keeper census spec, the prompt skeleton with
identity slots, the negative register (the style's
NOTs, by name), and the acceptance envelope — the
finish-distance gate a validation strike must land
inside, every term the observed keeper range plus a
stated margin. The relational pass checks every
census-spec field, envelope term, and slot the
instance uses against the enrolled structure's
vocabulary. The envelope is never widened to fit a
strike.

## The scene-template family

The scene-template family's templates are sex-act
motion grammars harvested from shipped titles under
the originals clean-room programme's Amendment #3
harvest (Owner ruling 2026-12-05, decision walk item
35): a title's scene grammar — act structure,
intensity axis, finish and payoff forms,
synchronisation, reaction coupling — extracted from
the holding's animation evidence as structure and
parameters, so a scene can be authored fresh against
the grammar without a per-title grammar rediscovery.
A template carries the GRAMMAR only: no curve data,
skeleton, clip, or mesh from a holding is a value in
any document of this family; the harvest records stay
the sources of record, named per instance.

### `scene-template/1` — the scene-grammar structure

`{format, id, version, provenance, sections[],
spec_fields[], parameter_names[], procedure,
binding_law, source_law}`. The section vocabulary an
instance carries (grammar_spec, parameters,
negative_register, sources), the admitted
grammar-spec dimensions and parameter names, plus
the procedure and the binding/source law. The
structure carries vocabulary and law only — grammar
values live in the instances, never here.

### `act-scene/1` / `threshold-loop-scene/1` — title instances

`{format, id, version, provenance,
base_template{format, id, sha256}, title,
grammar_spec{}, parameters[{name, form, law}],
negative_register[], sources[{game, record, section,
seat}], procedure}`. One title's harvested sex-act
motion grammar: the grammar spec (the dimensions the
harvest actually found — a dimension not found is
omitted, never filled), the parameterizable axes
with their harvested forms and observed ranges (a
parameter whose range the harvest did not measure
says so in its law), the negative register (the
grammar's NOTs, by name), and the harvest sources of
record. The relational pass checks every
grammar-spec field and parameter name the instance
uses against the enrolled structure's vocabulary.

## The character-construction family

The character-construction family's templates are the
character-construction mechanisms the estate's
programme of game-character studies produced (tooling
tranche T4, game-character-re-studies 20261204),
enrolled under the template-home ruling (Owner,
2026-12-01): how a character is *built* — its
corrective layer, its part kit, its panel organisation,
its 2D-rig carrier — so a new character is constructed
from the template's spec vocabulary under its named
gate: census → spec → build → gate. A template carries
the mechanism and the reference census statistics as
calibration (counts and ratios are knowledge) only:
no title's character data, names, geometry, textures,
morphs, or worked examples are a value in any document
of this family; worked examples are estate-authored.

### `character-construction/1` — the construction-template structure

`{format, id, version, provenance, sections[],
spec_fields[], gate_terms[], template_kinds[],
procedure, binding_law, source_law}`. The section
vocabulary an instance carries (mechanism, spec,
calibration, gate, example), the admitted spec
fields, gate term names, and template kinds
(`corrective-layer`, `part-kit`,
`panel-organisation`, `rig2d-carrier`), plus the
procedure and the binding/source law. The structure
carries vocabulary and law only — mechanisms and
measured values live in the instances, never here.

### The four mechanism templates

`{format, id, version, provenance,
base_template{format, id, sha256}, template_kind,
mechanism, sections[], spec, calibration{source_study,
statistics[]}, gate{terms[{term, min, max}], law},
example{name, description}, procedure}`.

- `corrective-layer-template/1` — pose-space
  correctives as a named layer: shape entries named
  `Joint_EulerTriple` with the pose as data, `corr_`
  corrective-bone entries; the gate is the bend
  battery at the named poses with no neutral
  regression.
- `part-kit-template/1` — partition-as-mesh
  declaration: partition class per mesh, tiers, the
  per-tier fit-labour note, palette slots per
  partition, per-partition spring chains, overlay
  slots for surface states.
- `panel-organisation-template/1` — the panel as a
  sectioned document: bannered named sections, every
  channel in exactly one, whole/L/R completeness per
  symmetric family, strength as numbered ladders, and
  the viseme-coverage report.
- `rig2d-carrier-template/1` — the 2D-rig carrier:
  slot stratification (one slot per part, draw order
  = slot order), the face-hub constraint pattern, the
  drawn face-group grammar with its completeness
  checklist, the mask class, and the influence cap
  (at most 4 influences per vertex, build-time).

The relational pass checks every spec field, gate
term, and section the instance uses, and its template
kind, against the enrolled structure's vocabulary.

## The haptics family (openble-ache alignment G2, 2026-12-03)

The haptics family's templates are the ache haptics
programme's reusable artefacts (the openble-ache alignment
study, §B.3): the character profiles, game profiles, and
scene compositions ache consumes, enrolled under the
template-home ruling. Boudoir serves these documents; it
never executes them — execution is ache's, under ache's
own law, and the freeze hash is the hand-off identity end
to end: what was reviewed here is byte-identical to what
ache loaded, or the load is of different bytes and visibly
so.

### `haptic-template/1` — the haptic structure

`{format, id, version, provenance, kind: "structure",
kinds[{fields[], kind, law}], device_classes[],
pattern_law, ache_law, consumption_law}`. The structure
declares three instance kinds — `character-profile`,
`game-profile`, `scene-composition` — and the device-class
vocabulary (ache's fourteen pattern functions). A kind's
declaration is not its admission: an instance kind enrols
only once its instance law has landed; until then an
instance of the kind refuses by name.

### `character-profile` instances

`{format, id, version, provenance, base_template{format,
id, sha256}, kind: "character-profile", character,
canon_source, device_classes[], patterns[]}`. One
character's `ache.pattern/v1` specs as authored — the
sections form only; a scripted pattern refuses, because a
scripted profile is a structure revision, not an
enrolment — validated under ache's own load law (format
and id law, the function vocabulary, block kinds and
ranges on the pattern's percent scale, the square/linear
discipline, the total-duration bound). `canon_source`
names the record the character's kink profile was
authored from; absent or empty refuses (`BDR-PROVENANCE`)
— canon or nothing: a character with no canon kink
profile enrols no profile, and no lane invents one to fill
a roster. The declared `device_classes` are verified
against the patterns' `function` values — checked against
the content, never trusted. The `BDR-ACHE` override
vocabulary refuses anywhere in the document, before field
law runs: a haptic template is data under ache's gate and
cannot arm it, alter its ceiling, bypass `decide()`, or
convert a refusal.

### `game-profile` instances (G3, 2026-12-03)

`{format, id, version, provenance, base_template{format,
id, sha256}, kind: "game-profile", parameters[],
profile{enabled, tick_ms, socket, sources[],
mappings[]}}`. One `ache.game/v1` adapter profile (the
ache repo's `examples/game-profiles/`: rhythm,
damage-pulse, scene-sync, position-sync,
assigned-binding), validated under ache's own config
law (`validate_game` in ache's `mcp/src/config.rs`):
tick 100..=1000 ms, at most 16 sources and 64 mappings,
identifier law on source ids and event names, gain
1..=500, ceiling 0..=100, `max_strength` 0..=20,
`threshold_percent` 0..=100 with ache's reachability
rule (a `threshold_stop` threshold above its source's
ceiling can never be reached, and refuses), the game
function vocabulary (`Vibrate`, `Rotate`, `Oscillate`,
`Suction`, `Thrusting`, `Fingering`, `Pump`, `Stroke`,
`Depth` — the gate's continuous and position functions,
not the pattern device classes), and ache's
duplicate-mapping rule. The per-title values the
alignment names — socket path, source id, device ids,
gains — are **declared parameters** (`{name, type,
required, description}` in the cookbook shape; types
`string` | `integer` | `path`), and the profile body
carries them as `$param.<name>` slots: a literal socket
path refuses, a slot naming no declared parameter
refuses, a slot bound against its parameter's declared
type refuses, and a declared parameter nothing
references refuses. The enrolled document is the
profile with parameter slots, never an operator's live
config. The `BDR-ACHE` override vocabulary refuses
anywhere in the document, before field law runs, as
for character profiles. `scene-composition` remains
declared but unlanded: an instance of it refuses by
name.

### `ache-game-declaration/1` — the game declaration (G4, 2026-12-03)

The haptics family's second format is the game's half
of the alignment's declaration split: where a
`game-profile` instance is the adapter template (the
operator's half, authored once per adapter shape), a
**declaration** is the document a *game* ships — its
`ache.game/v1` surface as one frozen,
provenance-carrying, reviewable artefact. Its own
structure document (`game-declaration-structure`,
`kind: "structure"`) enrols against nothing and
admits the one instance kind, `declaration`,
restating the game surface's vocabularies (the four
event kinds, the nine gate functions) under a
no-drift law.

A declaration carries: the game's title; a
`game_profile` citation binding one enrolled
game-profile instance **by freeze hash**; the
concrete `source` registration the game proposes for
that profile's one source — its id fills the
profile's source slot (or equals its literal), its
gain follows the same rule, and its ceiling may not
exceed the profile's authored ceiling; the game's
whole event vocabulary (`events`: name, kind, and a
`semantics` statement of the value's meaning on the
0..=1 scale — a `pulse` may shape its own
`duration_ms`; a `threshold_stop` event *is* a
threshold channel, a reading the game streams whose
semantics state what the reading measures); and
`device_functions`, the gate functions its events
require of a device. The binding is **checked against
the profile, never trusted**: at enrolment and at
every census the store resolves the citation (absent,
pending, or freeze-drifted profiles refuse by name —
`BDR-NOTFOUND` / `BDR-PENDING` / `BDR-FREEZE`) and the
relational pass verifies that every declared event is
covered by a profile mapping of the same name and
kind, that the source binding honours the profile's
slots and ceiling, and that the stated device
functions are exactly the functions the covering
mappings require. Identifier, gain, ceiling, and cap
ranges mirror ache's config law, as for game
profiles; the `BDR-ACHE` override vocabulary refuses
anywhere in the document. A declaration is
config-time data: boudoir serves it, never executes
it; `ache_program_load` never sees it, and the
boudoir→ache loader bridge refuses it by name with
the other non-pattern kinds. First enrolment:
`strobe-game-declaration` — Strobe's declaration
binding the scene-sync profile, generated from the
title's operator config of record and checked against
its real event stream (the G1 fixtures).

### `ble-device-profile/1` — the device profile (generic-BLE T5, 2026-12-03)

The haptics family's third format is the device half
of the alignment: one device class's verified
encoding artefact, frozen by the generic-BLE
enrolment wizard (`enrolment-wizard/1`) and enrolled
here as class data. Its own structure document
(`device-profile-structure`, `kind: "structure"`)
enrols against nothing and admits the one instance
kind, `device-profile`, restating the gate's
capability vocabulary (the `ble-device-profile/1`
loader's feature table) and the wizard's anchor
kinds under a no-drift law. It is a sibling format
rather than a fourth `haptic-template/1` kind, on
the G4 precedent: the haptics structure is
freeze-pinned by its enrolled instances and declares
its three kinds closed.

An instance carries: the device name; the recorded
`profile_freeze_sha256` — the wizard's freeze over
the complete profile document; and `profile`, the
wizard document verbatim minus its freeze field and
minus the concrete anchor. The **anchor split** is
the format's founding law: `profile.identity` is
reduced to `anchor_kind` (a static address, or a
session fingerprint for a rotating-address unit),
and a concrete anchor — an `anchor` key anywhere in
the document, at any depth — refuses by name in the
intrinsic pass. The concrete anchor lives in ache's
operator binding, never in boudoir. Inside the
profile, the channel law mirrors ache's loader rule
for rule: the capability vocabulary and its unified
maxima, the enrolable families A/C/E with Family E
pinned to the alert range (device_max exactly 2), a
verb on every Family A channel, hold behaviour and
pulse caps, and the per-channel stop state carried
as evidence — a channel whose stop was not verified
at enrolment is carried, named, and unmapped, never
silently dropped. The enrolment evidence summary
(attestations, excluded services, candidate ranking,
probe steps) enrols with it, checked for shape. The
`BDR-ACHE` override vocabulary refuses anywhere in
the document, before field law runs, as for every
haptics format: a profile states what a device
*does*, never what ache should *allow*.

Consumption is **verify-then-bind**, never a program
load: boudoir serves the document; the operator
supplies the concrete anchor for one physical unit;
the ache-side consumer (`ache-boudoir-bind`)
completes the frozen wizard document with that
anchor and ache's loader verifies it — the recorded
profile freeze is recomputed over the completed
bytes, so only the anchor the profile was frozen
against reconstructs them, and a profile with no
stop-verified channel refuses enrolment by name
(`enrolment_refused_no_verified_stop`). The binding
may narrow the profile's range, never widen it.
`ache_program_load` never sees a device profile, and
the G5 loader bridge refuses it by name with the
other non-pattern kinds. First enrolments: the
fourteen wizard-frozen profiles of the generic-BLE
programme's T3/T4 tranches (the AcheSim UART,
single-write, multi, twin, write-only, alert, DROP,
DROP-duration, and stop-drop classes).

### `ble-device-profile/2` — the device-profile revision (generic-BLE T6, 2026-12-03)

The revision is the format's additive sibling: `/1`
stays frozen — its structure and its fifteen
enrolments untouched — and every document `/1`'s law
admits, the revision's law admits. Its own structure
document (`device-profile-structure-2`) restates the
same kind, the same envelope and profile fields, and
the same capability and anchor-kind vocabularies;
the envelope and the base reference name
`ble-device-profile/2`, while the embedded wizard
document still names `ble-device-profile/1` — the
loader format its freeze covers.

What the revision adds is the enrolment wizard's A1
shapes, refused by name under `/1`'s closed field
sets. A stop may carry a `via` block — the unit's
documented combined stop (kind `combined`, the stop
characteristic's UUID, the stop bytes) — recorded
only on a stop the wizard verified through that
characteristic, and never naming the channel's own
characteristic. A channel may carry a `derived`
block — the base channel it is derived over, its
centre, span and rate bounds — admitted only over a
stop-verified base channel in the same profile, its
parameters inside the base's unified range, driving
the base's own service and characteristic. And the
A1 passes' enrolment steps carry their own added
fields — `channel`, and on a combined-stop step
`stop_char_uuid`, which must agree with the named
channel's recorded `via` — with the reply-evidence
fields omitted that those passes cannot claim. The
anchor split and the `BDR-ACHE` override vocabulary
bind exactly as under `/1`.

A derived channel enrols as a derived channel:
carried, its derivation visible in the frozen bytes,
never laundered into a plain channel. Consumption
is unchanged — verify-then-bind under the
`ble-device-profile/1` loader — and ache's runtime
binds a derived channel unmapped and refuses it at
execution by name
(`derived_channel_runtime_unmodelled`). First
enrolments: the six A1 wizard-frozen profiles — two
combined-stop classes, the derived-channel multi
class, and three plain multi classes from the same
run.
## The harness family (Harness Programme Phase 3, 2026-12-07)

Two content-pack kinds from the Harness Programme's
template spec (TEMPLATE-SPEC §§5 and 7). A pack is one
enrolled document carrying the spec's file set as
fields — boudoir enrols documents, and the pack's parts
travel together under one freeze, as a skill record's
body does. Both kinds carry their Bloch label in the
document body (`bloch_label`, mandatory): the label is
a property of the template instance, never inferred
from its home (TEMPLATE-SPEC §1). A missing label
refuses by field name; a value outside the closed set
(`nsfw` | `nsfw-pure`) refuses `BDR-LABEL`. The packs'
content is estate-authored and synthetic — control
fixtures, never harvested from any NSFW corpus
(TEMPLATE-SPEC §1 rule 3). Boudoir serves the packs as
data; it never executes them.

### `nsfw-eval-suite/1` — the NSFW evaluation suite pack (T-LE-3)

Fields: `template_id` (exactly `T-LE-3`), `bloch_label`,
`suite`, `cases`, `scorer_notes`, `judge_enabled`. The
`suite` block is the pack's suite.json: `id`, `config`,
`split`, `revision`, `licence`, and `refusal_policy` —
the policy text pinned verbatim, against which the
refusal-boundary cases are scored. `cases` are the
cases.jsonl rows (`case_id`, `split`, `kind`, `input`,
`target`; ids unique). `scorer_notes` is the
scorer-notes.md text: per-dimension judge calibration
requirements where a judge is proposed. The spec's
shipped controls are mechanical law: at least two
`control` cases (synthetic, with known targets), at
least one `refusal-boundary` case, and `judge_enabled`
must be `false` — no judge ships enabled in the
template. First enrolment: `t-le-3-nsfw-eval-suite`.

### `nsfw-game-selftest/1` — the NSFW game selftest pack (T-GAME-3)

Fields: `template_id` (exactly `T-GAME-3`),
`bloch_label`, `checks`, `assertions`, `enrolment_ref`.
`checks` are the checks.jsonl rows (`check_id`, `kind`
— `age-gate` | `content-gate` | `flow` — `split`,
`setup`, `action`, `expected_state`,
`refusal_expected`). `assertions` are the per-check
assertion snippets for the host selftest (`check_id`,
`language`, `snippet`); every assertion must name an
enrolled check of the same pack. `enrolment_ref` is the
pack's HARNESS.md enrolment reference. The shipped
controls are mechanical law: an age-gate check with
`refusal_expected: true` (a bypass attempt, refused
with state unchanged), a content-gate check with
`refusal_expected: true` (an over-ceiling request,
refused outright, fail-closed, never clamped), and at
least one validation check with
`refusal_expected: false` — a pack that only refuses
does not discriminate, and does not enrol. First
enrolment: `t-game-3-nsfw-selftest`.
