# Touch map — gunsmith-registry-operate

What this skill touches across the estate, extracted from the
bundle's own text. Paths use $-variable form wherever a variable
form exists (path-variable convention, 2026-12-20) and are
machine-named (hatch / primo) where a concrete path remains.

mcp_servers:
  - none named in the bundle text
mcp_tools:
  - surface_fetch
  - task_contract_check
binaries:
  - gunsmith
paths_read:
  - $HOME/.GH/Qompass/wannier (machine: hatch or primo (mirror trees exist on both))
  - $HOME/workspace/avatar-transfer-adapters-20261219/gunsmith.md (machine: hatch or primo (mirror trees exist on both))
  - $HOME/workspace/bin/primo-ssh (machine: hatch or primo (mirror trees exist on both))
  - /home/path/format_ok/issues (machine: unspecified in bundle text)
  - /opt/gunsmith/specs/ (machine: primo)
  - /opt/gunsmith/specs/server.json (machine: primo)
paths_written:
  - $HOME/.GH/Qompass/gunsmith (machine: hatch or primo (mirror trees exist on both))
  - $HOME/workspace/modification-app-pipeline-20261217/RECORD-CURE-GUNSMITH.md (machine: hatch or primo (mirror trees exist on both))
  - /opt/gunsmith (machine: primo)
  - /opt/gunsmith/bin/gunsmith (machine: primo)
processes_services:
  - none named in the bundle text
sibling_skills:
  - firebase-firestore-manage (SK-0242)
external_services:
  - none named in the bundle text

provenance:
  generated_from: bundle text (text-extracted)
  sources: SKILL.md, references/beyond-registry-probe-20261220.md, references/live-census-20261219.md, skill-card.md
  date: 2026-12-20
  verification: pending batch spot-verification

provisioning:
  generated: 2026-12-20, skill-flakes tranche, from this map's binaries field
  rows:
    - binary: gunsmith
      provisioned_by: mcp-server
