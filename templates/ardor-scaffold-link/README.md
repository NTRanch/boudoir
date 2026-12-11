# Ardor scaffold link-record — starter

A starter for the **link-record** that ties an executable scaffold
living in **ardor** to the boudoir catalogue record it consumes.

Placement law (hybrid placement, Owner ruling 2026-12-01):
**boudoir is the catalogue of record** for workflow/content
templates — it carries link-records. **Executable build scaffolds
live in ardor**, versioned with the maker that consumes them. This
starter therefore produces two artefacts in two homes:

- the **scaffold** itself — authored and versioned in the ardor
  repo (not here);
- the **link-record document** (`link-record.json` in this starter)
  — enrolled in boudoir's catalogue at
  `catalogue/templates/<SCAFFOLD-ID>.json`, with a catalogue entry
  whose `format` is `link-record/1`. The link is descriptive only:
  it grants no authority and carries no content across the Bloch
  line.

## Instantiate this starter

```sh
nix flake new -t github:NTRanch/boudoir#ardor-scaffold-link <scratch-dir>
```

## Procedure

1. **Build the scaffold in ardor** and note its id, namespace, and
   version source.
2. **Pick the source record** the scaffold consumes: query the
   catalogue through boudoir's `lib` flake output (`byId`,
   `freezeHashOf`) or the server (`catalogue_list` /
   `catalogue_get`). The scaffold binds to the record *by freeze
   hash*, so a silent catalogue change cannot drift it: the
   scaffold's own header in ardor carries the record id and freeze
   hash, and the link-record's `role` names them in prose (the
   `link-record/1` field set is strict — no extra fields).
3. **Fill in `link-record.json`** (this starter), staying inside
   the observed `link-record/1` field set: bloch_note, directions,
   format, id, kind (`downstream-reference` for ardor scaffolds),
   namespace, provenance, repository (the ardor repo), role,
   title, tool_groups, version, version_source.
4. **Enrol the link-record** in boudoir: place the filled document
   at `catalogue/templates/<SCAFFOLD-ID>.json`, freeze it
   (canonical bytes — see the catalogue-entry starter), and add its
   entry to `catalogue/catalogue.json`.
5. **Verify**: `nix flake check` in the boudoir repo, and fetch the
   record back through the server (`catalogue_get`) to confirm
   freeze verification passes.
