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
`content_label` is a Bloch label: `nsfw` | `nsfw-pure`.

## Clothing family — `garment-template/1`, `hair-template/1`

The garment programme's formats, unchanged; their spec of record is
the programme's FORMAT.md (closed 23-name body-quantity vocabulary;
a measurement is exactly one of `const_m`, or `body: <quantity>` with
exactly one of `scale` (0..=4) or `scale_param`, plus `offset_m`).
Binding (`template_resolve`) is the programme's `resolve()` law:
pure, deterministic, fail-closed with `GTM-*` refusals, emitting
`resolved-garment/1` / `resolved-hair/1`. Boudoir's clothing reader
is ported from torogao-garment (NTRanch-side) so the enrolled
catalogue's own law executes here.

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
