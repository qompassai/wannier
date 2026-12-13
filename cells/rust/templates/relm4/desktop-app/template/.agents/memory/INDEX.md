# Memory Index

What lives in this repo's memory, and what to read first.

## Read at session start

- `current.md` — active work, current focus
- `decisions.md` — durable decisions with rationale

## Read when relevant

- `patterns.md` — conventions, recipes, gotchas
- `inbox/` — unreviewed observations (newest first)
- `archive/` — retired notes

## Freshness

`current.md` should reflect this week's reality. If it's stale, say so
in your reply and offer to refresh it from the repo state.
#####FILE wannier/cells/rust/templates/sycamore/web-app/template/.agents/skills/README.md
# Skills - `.agents/skills/`

`.agents/skills/` is the cross-tool Agent Skills discovery path:
any agent that follows the standard looks here for the skills
scoped to this repo.

- **Repo-scoped skills live here**, one directory per skill:
  `.agents/skills/<skill-name>/SKILL.md`, with any supporting
  files under the same directory.
- **Estate-wide skills do NOT live here.** They stay central, in
  the estate's custom-skills tree. Do not copy a central skill
  into a repo, and do not promote a repo skill to central without
  a census entry.
- **The slot ships empty by design.** The discovery path exists
  from birth, so the first repo-scoped skill lands where every
  tool already looks - no retrofit, no second home.
