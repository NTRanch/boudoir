# boudoir lib — pure Nix query functions over the template catalogue.
#
# Consumers: this repo's flake (checks.catalogue verifies the
# catalogue's structural integrity through these functions), the
# `templates` starters (their READMEs document querying the catalogue
# through this lib before enrolment), and any downstream flake that
# imports boudoir's `lib` output to resolve catalogue records by id,
# family, format, or Bloch content label.
#
# The catalogue of record is ../catalogue/catalogue.json (format
# boudoir-catalogue/1); entry documents live under ../catalogue/ at
# each entry's `path`. Entry fields (per the manifest): id, family,
# format, content_label, path, status, sha256 (the freeze hash over
# the document's canonical bytes), provenance { date, record,
# source_workflow }, pending_source.
#
# Freeze-hash VERIFICATION is deliberately not done here: the freeze
# hash covers canonical bytes (sorted keys, shortest round-trip
# float formatting, correctly-rounded parsing — src/canonical.rs),
# which pure Nix cannot reproduce faithfully. The hashes are exposed
# as data (freezeHashOf); verification stays with the server.
{ lib }:

let
  catalogueDir = ../catalogue;

  manifest = builtins.fromJSON (builtins.readFile (catalogueDir + "/catalogue.json"));

  entries = manifest.entries;

  ids = map (entry: entry.id) entries;

  byId = id: lib.findFirst (entry: entry.id == id) null entries;

  byFamily = family: lib.filter (entry: entry.family == family) entries;

  byFormat = format: lib.filter (entry: entry.format == format) entries;

  byLabel = label: lib.filter (entry: entry.content_label == label) entries;

  enrolled = lib.filter (entry: entry.status == "enrolled") entries;

  families = lib.sort builtins.lessThan (lib.unique (map (entry: entry.family) entries));

  labels = lib.sort builtins.lessThan (lib.unique (map (entry: entry.content_label) entries));

  # Absolute (store) path of an entry's template document.
  entryPath = entry: catalogueDir + "/${entry.path}";

  # The entry's freeze hash, as recorded in the manifest.
  freezeHashOf = id:
    let entry = byId id;
    in if entry == null then null else entry.sha256;

  duplicateIds = lib.filter (id: lib.count (other: other == id) ids > 1) (lib.unique ids);

  missingDocuments = lib.filter (entry: !(builtins.pathExists (entryPath entry))) entries;

  # Structural problems with the catalogue, as strings. Empty in a
  # healthy tree; checks.catalogue fails on any entry here.
  structuralProblems =
    (map (id: "duplicate catalogue id: ${id}") duplicateIds)
    ++ (map (entry: "entry ${entry.id}: document missing at ${entry.path}") missingDocuments);

  # --- Template drift gate -------------------------------------------
  # The flake's templates/ starters carry skeleton documents whose
  # field sets must match the canonical shapes in this catalogue.
  # The catalogue is the canonical source; the skeletons are the
  # copies. templateDrift lists every skeleton whose key set (or
  # provenance key set) no longer matches — checks.templates-drift
  # fails on any entry here.
  templatesDir = ../templates;

  keySet = attrs: lib.sort builtins.lessThan (lib.attrNames attrs);

  entrySkeleton = builtins.fromJSON
    (builtins.readFile (templatesDir + "/catalogue-entry/entry.json"));

  linkRecordSkeleton = builtins.fromJSON
    (builtins.readFile (templatesDir + "/ardor-scaffold-link/link-record.json"));

  linkRecordDocuments = map
    (entry: builtins.fromJSON (builtins.readFile (entryPath entry)))
    (byFormat "link-record/1");

  templateDrift =
    (lib.optional
      (!(lib.all (entry: keySet entry == keySet entrySkeleton) entries))
      "templates/catalogue-entry/entry.json: key set drifts from the catalogue entry key set")
    ++ (lib.optional
      (!(lib.all (entry: keySet entry.provenance == keySet entrySkeleton.provenance) entries))
      "templates/catalogue-entry/entry.json: provenance key set drifts from the catalogue entry provenance key set")
    ++ (lib.optional
      (!(lib.all (doc: keySet doc == keySet linkRecordSkeleton) linkRecordDocuments))
      "templates/ardor-scaffold-link/link-record.json: key set drifts from the enrolled link-record/1 documents");
in
{
  inherit
    manifest
    entries
    ids
    byId
    byFamily
    byFormat
    byLabel
    enrolled
    families
    labels
    entryPath
    freezeHashOf
    structuralProblems
    templateDrift
    ;

  catalogueFormat = manifest.format;
  catalogueVersion = manifest.version;
  count = builtins.length entries;
}
