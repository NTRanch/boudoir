# New boudoir catalogue entry — starter

A starter for enrolling a **new template document** in boudoir's
catalogue of record (`catalogue/catalogue.json`, format
`boudoir-catalogue/1`). The catalogue is the registry; this starter
is only the enrolment paperwork — the template document itself is
authored under its family's law (see `FORMATS.md` in the boudoir
repo).

## Instantiate this starter

```sh
nix flake new -t github:NTRanch/boudoir#catalogue-entry <scratch-dir>
```

## Enrolment procedure

1. **Author the document** under its family's law and place it at
   `catalogue/templates/<ID>.json` in the boudoir repo.
2. **Freeze it**: compute the freeze hash — SHA-256 over the
   document's *canonical bytes* (sorted keys, no insignificant
   whitespace, shortest round-trip numbers; the implementation of
   record is `src/canonical.rs`, and the server reports the hash via
   `template_validate`). Do not hash the raw file: raw-file bytes
   are not the canonical form.
3. **Fill in `entry.json`** (this starter): the entry's `id`,
   `family`, `format`, Bloch `content_label`, `path`
   (`templates/<ID>.json`), full `provenance` (date, record,
   source workflow), the freeze hash as `sha256`, and `status`.
   Use `status: "pending"` with `pending_source` naming the source
   until the document is enrolled, then `status: "enrolled"` with
   `pending_source: null`.
4. **Add the entry** to `catalogue/catalogue.json`'s `entries`,
   keeping the manifest's canonical form.
5. **Verify**: `nix flake check` in the boudoir repo (the catalogue
   check confirms the entry's document exists and ids stay unique),
   and fetch the entry back through the server (`catalogue_get`)
   to confirm freeze verification passes.

Querying the existing catalogue from Nix (ids, families, labels,
recorded freeze hashes) is available through boudoir's `lib`
flake output — see `lib/default.nix` in the boudoir repo.
