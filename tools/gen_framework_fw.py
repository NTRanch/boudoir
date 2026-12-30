#!/usr/bin/env python3
"""gen_framework_fw — boudoir's framework-template generator.

Reads a framework-template SPEC (programme data:
framework-app-skills-20261230/work/framework-specs/<skill>.md)
and produces boudoir's native framework cell for it: an
`fw-<framework>` document in the `link-record/1` format, the
family the framework templates already enrol under in this
catalogue (see fw-tauri and its siblings).

The document is written in boudoir's canonical byte form
(object keys sorted, no insignificant whitespace, standard
string escapes, one trailing newline) — the exact bytes
Store::enrol writes to templates/<id>.json, so a freeze
computed over this file is the freeze the catalogue pins.

SPEC FORMAT (tolerant reader — the authoring waves write
several dialects; this generator consumes only what a link
record needs):
  identity   the spec filename (dev-<lang>-<framework>-build-
             <kind>.md) names lang / framework / use-case; the
             framework display name and docs_version come from
             `framework:` / `docs_version:` lines in a preamble
             or identity section, or a `## Cell` section.
  link       an optional `## Link` section may name kind,
             repository, namespace, tool_groups, directions,
             version_source and bloch_note. Absent values take
             the standing fw-* shape: kind downstream-reference,
             repository and namespace null (no ardor scaffold
             tree exists for a spec-only framework, and a
             present value must be a real one), the catalogue's
             usual tool groups and directions, and a
             version_source composed from the spec's
             docs_version.

Determinism: same spec + provenance in, byte-identical
document out. No timestamps, no host data. A changed spec
changes the document (the role text carries the spec's
SHA-256); the cell version defaults to 1 and is bumped in
the spec's ## Cell section when a docs refresh rewrites a
spec for an enrolled record — re-enrolment of a changed
record is a governed act, not this script's.

Usage:
  gen_framework_fw.py SPEC --provenance PROV.json --out DOC.json
  gen_framework_fw.py SPEC --provenance PROV.json --check DOC.json

Enrolment is boudoir's governed act, never this script's —
rehearse against a scratch catalogue first, then the real
one, always naming --catalogue explicitly (the XDG catalogue
is an empty stub; the /opt catalogue is the real one):

  boudoir-enrol --catalogue <dir> --document DOC.json \
      --content-label sfw --provenance PROV.json

NTRanch tree only: this generator knows nothing of any other
catalogue's formats.
"""

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

BLOCH_NOTE = (
    "NTRanch-side link. A link is descriptive only: it grants no "
    "authority, performs no call, and is not a publication route. "
    "SFW targets appear only as downstream-reference links, and a "
    "link never carries NSFW content into an SFW home."
)


def kv_lines(text):
    out = {}
    for line in text.splitlines():
        m = re.match(r"^\s*(?:-\s*)?`?([a-z_]+)`?\s*:\s*(.+)$", line.strip())
        if m:
            out.setdefault(m.group(1), m.group(2).strip().strip("`"))
    return out


def section(text, wanted):
    """Body of the first ## section whose normalised title is in wanted."""
    lines = text.splitlines()
    for i, line in enumerate(lines):
        if line.startswith("## "):
            title = re.sub(r"[^a-z0-9]+", "_", line[3:].lower()).strip("_")
            if title in wanted:
                body = []
                for rest in lines[i + 1:]:
                    if rest.startswith("## "):
                        return "\n".join(body)
                    body.append(rest)
                return "\n".join(body)
    return ""


def skill_identity(spec_path):
    stem = Path(spec_path).stem
    kind = "desktop-app"
    for suffix, use_case in (("-build-webapps", "web-app"), ("-build-tui-apps", "tui-app"),
                             ("-build-apps", "desktop-app"), ("-packaging", "support")):
        if stem.endswith(suffix):
            kind = use_case
            stem = stem[: -len(suffix)]
            break
    parts = stem.split("-")
    if parts and parts[0] == "dev":
        parts = parts[1:]
    lang = parts[0] if parts else "unknown"
    framework = "-".join(parts[1:]) if len(parts) > 1 else lang
    return lang, framework, kind


def nullable(value):
    return None if value in (None, "", "null") else value


def canonical_bytes(document):
    return (
        json.dumps(document, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
        + b"\n"
    )


def build_document(spec_path, provenance):
    text = Path(spec_path).read_text(encoding="utf-8")
    spec_sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
    skill = Path(spec_path).stem
    lang, framework, use_case = skill_identity(spec_path)

    ident = kv_lines(text.split("## ", 1)[0])
    ident.update(kv_lines(section(text, {"identity", "cell"})))
    cell = kv_lines(section(text, {"cell"}))
    lang = cell.get("lang", lang)
    framework = cell.get("framework", framework)
    use_case = cell.get("use_case", use_case)
    version = int(cell.get("version", "1"))
    fw_display = cell.get("title") or ident.get("framework", framework)
    docs_version = ident.get("docs_version", cell.get("docs_version", "(unnamed)"))

    link = kv_lines(section(text, {"link"}))
    cell_address = f"cells/{lang}/templates/{framework}/{use_case}"
    role = (
        f"{fw_display}: the renderable template lives in wannier at "
        f"{cell_address}, generated from the framework-template spec "
        f"{skill} (spec sha256 {spec_sha}) by the framework-app skills "
        f"programme. No ardor scaffold tree exists for this framework; "
        f"this record is the NTRanch-side registry entry for the "
        f"template set and points at no executable tree."
    )
    document = {
        "format": "link-record/1",
        "id": f"fw-{framework}",
        "version": version,
        "provenance": provenance,
        "title": f"{fw_display} — framework template set (wannier cell)",
        "kind": link.get("kind", "downstream-reference"),
        "namespace": nullable(link.get("namespace")),
        "repository": nullable(link.get("repository")),
        "role": role,
        "tool_groups": [s.strip() for s in link.get(
            "tool_groups", "wannier cell, scaffold tree").split(",")],
        "directions": [s.strip() for s in link.get(
            "directions", "referenced by catalogue, consumed by instantiation").split(",")],
        "bloch_note": link.get("bloch_note", BLOCH_NOTE),
        "version_source": link.get(
            "version_source",
            f"{fw_display} — docs_version from framework-template spec "
            f"{skill}: {docs_version}"),
    }
    return document


def main():
    ap = argparse.ArgumentParser(description="Generate a boudoir fw-* link record from a spec.")
    ap.add_argument("spec")
    ap.add_argument("--provenance", required=True, help="provenance JSON file (source_workflow, record, date)")
    ap.add_argument("--out", help="write the canonical document JSON here")
    ap.add_argument("--check", metavar="DOC", help="regenerate and byte-compare against DOC")
    args = ap.parse_args()

    provenance = json.loads(Path(args.provenance).read_text(encoding="utf-8"))
    document = build_document(args.spec, provenance)
    blob = canonical_bytes(document)
    freeze = hashlib.sha256(blob.rstrip(b"\n")).hexdigest()

    if args.check:
        ok = Path(args.check).read_bytes() == blob
        print(f"check {document['id']}: {'IDENTICAL' if ok else 'DIFFERS'}")
        return 0 if ok else 1
    if not args.out:
        raise SystemExit("--out is required (or use --check)")
    Path(args.out).write_bytes(blob)
    print(f"document {document['id']} version {document['version']} canonical-freeze {freeze}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
