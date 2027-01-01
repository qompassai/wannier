# Touch map — ai-mcp-mcp-skill-over-mcp-async-operate-wannier

What this skill touches across the estate, extracted from the
bundle's own text. Paths use $-variable form wherever a variable
form exists (path-variable convention, 2026-12-20) and are
machine-named (hatch / primo) where a concrete path remains.

mcp_servers:
  - wannier
mcp_tools:
  - catalogue_get
  - catalogue_list
  - template_enrol
  - template_resolve
  - template_validate
binaries:
  - wannier
paths_read:
  - $XDG_CONFIG_HOME/wannier/wannier.toml (machine: per-machine binding)
  - $XDG_DATA_HOME/wannier/catalogue (machine: per-machine binding)
  - $XDG_DATA_HOME/wannier/catalogue (machine: primo)
  - /opt/wannier/bin/wannier (machine: primo)
  - /opt/wannier/specs/agent-card.json (machine: primo)
  - /opt/wannier/specs/catalogue (machine: primo)
paths_written:
  - $HOME/.GH/Qompass/wannier (machine: hatch or primo (mirror trees exist on both))
  - $HOME/workspace/wannier-refresh-20261215/RECORD.md (machine: hatch or primo (mirror trees exist on both))
  - /opt/wannier (machine: primo)
  - /opt/wannier/specs (machine: primo)
  - /opt/wannier/specs/ (machine: primo)
  - /opt/wannier/specs/server.json (machine: primo)
processes_services:
  - none named in the bundle text
sibling_skills:
  - ai-mcp-mcp-skill-over-mcp-async-enrol-boudoir-templates (SK-0029)
external_services:
  - none named in the bundle text

provenance:
  generated_from: bundle text (text-extracted)
  sources: SKILL.md, references/live-census-20261219.md, skill-card.md
  date: 2026-12-20
  verification: pending batch spot-verification

provisioning:
  generated: 2026-12-20, skill-flakes tranche, from this map's binaries field
  rows:
    - binary: wannier
      provisioned_by: mcp-server
