# Touch map — ai-mcp-mcp-skill-over-mcp-async-enrol-boudoir-templates

What this skill touches across the estate, extracted from the
bundle's own text. Paths use $-variable form wherever a variable
form exists (path-variable convention, 2026-12-20) and are
machine-named (hatch / primo) where a concrete path remains.

mcp_servers:
  - boudoir
mcp_tools:
  - catalogue_get
  - catalogue_list
  - cookbook_get
  - cookbook_list
  - link_catalog
  - skill_get
  - skill_list
  - template_enrol
  - template_resolve
  - template_validate
binaries:
  - boudoir
  - boudoir-enrol
  - boudoir-repair-freeze
paths_read:
  - $HOME/.GH/NTRanch/boudoir (machine: hatch or primo (mirror trees exist on both))
  - $HOME/workspace/avatar-transfer-adapters-20261219/boudoir.md (machine: hatch or primo (mirror trees exist on both))
  - $HOME/workspace/fleet-grill-evaluation-20261219/L09-boudoir-bespoke-gunsmith.md (machine: hatch or primo (mirror trees exist on both))
  - $HOME/workspace/ntranch-skill-gaps-20261202/CENSUS.md (machine: hatch or primo (mirror trees exist on both))
  - $HOME/workspace/skill-card-audit-20261201/AUDIT.md (machine: hatch or primo (mirror trees exist on both))
  - /opt/boudoir/specs/catalogue/catalogue.json (machine: primo)
  - /opt/boudoir/specs/server.json (machine: primo)
  - /opt/boudoir/tools/ (machine: primo)
paths_written:
  - $HOME/workspace/bin/skill-trust.py (machine: hatch or primo (mirror trees exist on both))
  - $HOME/workspace/boudoir-build-20261201/RECORD.md (machine: hatch or primo (mirror trees exist on both))
  - $HOME/workspace/boudoir-cookbook-20261201/RECORD.md (machine: hatch or primo (mirror trees exist on both))
  - $HOME/workspace/boudoir-drama-20261201/RECORD.md (machine: hatch or primo (mirror trees exist on both))
  - $HOME/workspace/fleet-buildout-20261201/GARMENTS-RECORD.md (machine: hatch or primo (mirror trees exist on both))
  - $HOME/workspace/ntranch-skill-gaps-20261202/ (machine: hatch or primo (mirror trees exist on both))
  - $HOME/workspace/ntranch-skill-gaps-20261202/build/P1-builds.md (machine: hatch or primo (mirror trees exist on both))
  - $XDG_DATA_HOME/boudoir/catalogue (machine: per-machine binding)
  - /opt/boudoir/bin/boudoir (machine: primo)
  - /opt/boudoir/specs/catalogue (machine: primo)
processes_services:
  - none named in the bundle text
sibling_skills:
  - ai-mcp-mcp-skill-async-verify-publish (SK-0017)
external_services:
  - none named in the bundle text

provenance:
  generated_from: bundle text (text-extracted)
  sources: SKILL.md, references/SOURCES.md, skill-card.md
  date: 2026-12-20
  verification: author spot-verified 2026-12-20 (batch mechanical-02 sample)

provisioning:
  generated: 2026-12-20, skill-flakes tranche, from this map's binaries field
  rows:
    - binary: boudoir
      provisioned_by: mcp-server
    - binary: boudoir-enrol
      provisioned_by: mcp-server
    - binary: boudoir-repair-freeze
      provisioned_by: mcp-server
