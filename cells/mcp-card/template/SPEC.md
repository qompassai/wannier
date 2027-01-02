# The unified MCP card — standard

The estate's one card page for an MCP server, as served on
qompass.ai at `/solutions/mcp/<slug>`. This cell is the template
of record: a site page that does not conform to this document
does not conform to the standard, whatever else it carries.
Modelled on the Mcprush server card (header badges, What it
does, Quickstart, Additional Details) and adapted to the
estate's own registries. Adopted 2026-12-24 (Owner commission).

## 1. Header block

- Server display name; one-line description.
- Badge row, each badge rendered only where the registry of
  record honestly carries the fact: standing/status, version
  of record (`v<x>`), licence (where the registry carries a
  licence — the MCP registry snapshot carries none today, so
  no licence badge renders until it does), transport and
  locality (`Local · stdio` for a stdio server; the transport
  type as carried otherwise), tool count (`<n> tools`).
- No badge is invented. A missing fact is a missing badge.

## 2. Tabs

Exactly six, in this order:

**Overview · Tools · Versions · Security · Playground · Skills**

There is **no price tab and no pricing content anywhere** on
the card. Several estate servers are free/local; the standard's
answer is that the tab does not exist, not that it says 0.

- **Overview** — the facts table (status, standing, version,
  source, DOI, crates.io, registry), the concept diagram, the
  registry section with its install surface, *What it does*
  (the server's standing prose), *Quickstart* (the exact client
  config where a launch command exists; a plain statement
  where none does — never an invented config), and the spec
  compliance section.
- **Tools** — the tool list of record: name + what it does,
  with the tools note where the census carries one.
- **Versions** — the version of record and the census currency
  exactly as found: published / installed / latest released are
  three different facts and each renders only where the census
  carries it; drift is shown, never suppressed. The recorded
  version history is the registry's own `versions` record,
  linked; an empty history says so.
- **Security** — §3 of this standard.
- **Playground** — a placeholder, §4.
- **Skills** — §5.

## 3. Security — checked results and the score

Evidence first (the registry ratings rule, RATINGS.md
2026-12-09): every check is posted check-by-check — name,
result, basis, and check date where the census carries one.
The 2026-12-24 ruling adds a composite **security score**
computed from those same checks by the formula below; the
per-check evidence stands beside the score and is never
replaced by it. (This supersedes the no-composite half of the
2026-12-09 ratings rule; the evidence-posting half stands.)

Check families, per RATINGS.md §4 as adopted:

- **A. Estate verification** — the census `verification.checks`
  of record (card verdict, server.json validation, currency),
  posted verbatim: name, result, basis.
- **B. Provenance & signing (SLSA, §4.1)** — three checks:
  package hash of record (pass where the snapshot carries the
  member's server.json SHA-256); release signature verified
  (a census check; not-yet-checked until the census leg runs);
  SLSA build level (pass at the level the pipeline actually
  attests — L1 today: build record + pinned hash, per §4.1 —
  for census-carried members; not-yet-checked otherwise).
- **C. Repository posture (OpenSSF Scorecard, §4.2)** — when
  the census leg has run, Scorecard's per-check rows verbatim
  (name, the check's own 0–10 output, reason). **Scorecard's
  own aggregate is never posted.** Until the leg runs, the
  family contributes one not-yet-checked check.
- **D. Dependency vulnerabilities (OSV, §4.3)** — when scanned:
  findings in CVSS qualitative bands (the advisory's own
  bands, never an estate-computed product score), counts by
  band, dated; a clean scan is a dated negative. The family's
  score check is *fail* iff any finding is High or Critical,
  else *pass*. Until scanned, one not-yet-checked check.
- **E. Contents (CycloneDX, §4.4)** — one check: a CycloneDX
  contents document of record exists and its hash verifies.
  Not-yet-checked until the census verifies one.
- **F. Best Practices criteria (OpenSSF, §4.6)** — the badge
  programme's criteria as census-computed checks. Until a
  census computes them, one not-yet-checked check. (Formal
  programme enrolment remains a separate Owner decision; this
  family posts estate-computed criteria checks only.)
- **G. Producer practices (NIST SSDF SP 800-218, §4.5)** —
  informational only: the per-entry fact is the estate
  pipeline + the registry-level practices mapping. SSDF has
  no per-artefact score and this family is **excluded from
  the score**.
- **Not adapted per-entry (§4.7)** — NIST AI RMF and
  ISO/IEC 42001 carry no per-entry adaptation; the Security
  tab states this with its reason, so the absence reads as a
  decision, not an omission.

**The score.** Let P = checks passed, F = checks failed,
U = checks not yet checked, over families A–F. A check that
is not applicable to the entry (e.g. Scorecard for a member
with no public repository) is excluded from all three counts.
An unrun family contributes exactly one U check; when the
family's census leg runs, its real checks replace that one.

```
security score = floor( 100 × P / (P + F + U) )
```

Unrun checks earn no credit: the score is a coverage-weighted
evidence score, and it is always displayed with its counts —
`Security score: N/100 (P pass · F fail · U not yet checked)` —
never as a bare number. Two runs over the same evidence give
the same score: the formula is a pure function of the check
rows on the card.

## 4. Playground — placeholder only

The Playground tab is present in the tab bar and labelled
**"Coming soon — not functional yet."** It carries no
controls, no inputs, and no behaviour that pretends to work:
nothing on it connects to a server and no tool call is made
from the page. A dead control that looks alive is a
conformance failure.

## 5. Skills — the aligned skills, from the registry

For each MCP, the skills aligned to it under skills over MCP
(SEP-2640; gunsmith is the serving registry of record),
listed from generated registry data — never hand-typed per
page. Each skill links to its Skills Registry page
(`/solutions/skills/<name>`) and its machine record
(`/registry/skills/v1/<name>.json`). The alignment derivation
is part of the generator's report: a skill aligns to the
roster slug whose token sequence is the longest prefix of the
skill's name, after stripping a leading `local-` family
prefix; a skill aligns to at most one server. A server with
no aligned skills says so plainly.

## 6. DOI element — Zenodo, synced with the public identities

Each card carries the server's DOI element:

- Display: once a DOI is minted **and verified resolving**
  (the DOI census asks Zenodo's own API; a DOI is claimed
  only on that evidence), the card shows the **concept DOI**
  (preferred for citation) and the version DOI of record,
  each linking `https://doi.org/<doi>`. No DOI, no display —
  an unminted server shows its named gap instead.
- Furniture: each MCP's repo of record carries the DOI
  generation furniture — `.zenodo.json` + `CITATION.cff` in
  the estate's established shape:
  - creator: **Porter, Matthew A.** — affiliation Qompass AI —
    ORCID **0000-0002-0302-4812**; contributor Qompass AI
    (Sponsor);
  - the **qompassai** Zenodo community;
  - licence as a single string naming the repo's licence
    (Apache-2.0 where that is the repo's licence);
  - `related_identifiers` carrying **only** the repo URL as
    `isSupplementTo` — never an ORCID "person" related
    identifier (that shape broke the Oct-2026 deposits).
    **Exception (Owner ruling, 2027-01-01):** for **qompassai**
    repos the ORCID person related identifier is retained in
    Zenodo furniture — the `.zenodo.json` creators and
    `related_identifiers` — because publishing those repos to
    Zenodo requires the identifier; the removal above does not
    apply to them. The exception is scoped to Zenodo furniture
    only: it does not license the identifier in any other card
    furniture.
    **Extension (Owner ruling, 2027-01-01):** the same
    exception also covers, as Zenodo furniture of the same
    class in `.zenodo.json` `related_identifiers`, same-repo
    release-tag URLs (`isIdenticalTo`) and GitHub Actions URLs
    (`isCompiledBy`), and the author's person identifiers at
    Frontiers Loop, Scopus, and Web of Science — the
    scholarly-identity and release-provenance furniture that
    Zenodo publishing carries for these repos. The scope limit
    stands: Zenodo furniture only, qompassai repos only.
- Identity sync: the identity data (ORCID iD, the Zenodo
  community, the public identity links) is drawn from the
  same source the qompass.ai About page uses — the site's
  `content/cv.toml` `[[identifiers]]` table, the About
  identity section's source of record. The template never
  carries a second hand-typed copy that can drift from it.
- Minting state is named honestly in the census: *minted +
  resolving* / *furniture present but unminted* / *furniture
  absent*. Estate-wide minting via the Zenodo GitHub
  integration has been broken account-side since 2025-11-19;
  repairing it is an Owner act in Zenodo Settings → GitHub.
  Furniture generation never claims a mint.

## 7. Conformance (mechanical, every page)

For every MCP page on the built site:

1. All six tab labels present, in order; no price tab and no
   pricing content anywhere on the page.
2. Playground panel carries the not-functional notice and
   contains no form controls.
3. Every Skills-tab link resolves to a real registry entry
   (page + machine record exist in the built site).
4. Security tab present: score line with its P/F/U counts,
   the family blocks A–G, and every check row in one of the
   states pass / fail / not-yet-checked (or the family's
   single not-yet-checked row) — no check presented as passed
   that the census did not run.
5. DOI element state matches the DOI census: a resolving
   server shows concept + version DOIs linking doi.org; a
   server with no verified DOI shows no DOI link.

## 8. Card files — the generator of record (delegation)

This standard governs the card **page**. It does not define,
and no part of this cell generates, the repo card files —
`.well-known/agent-card.json` and `server.json`. Those files
have exactly one author per org (Owner ruling, 2027-01-01):

- **qompassai** — gunsmith, via its `card_regenerate` tool,
  which rebuilds the card from the member's **live** surface:
  it writes `/opt/<name>/specs/agent-card.json` (the previous
  kept as a dated `.bak`), re-stamps `server.json` where the
  member ships one, and stages the repo copy in the member's
  mirror without committing.
- **NTRanch** — bespoke, by the same shape. This cell is the
  qompassai template home; the delegation is stated for both
  orgs so a scaffold is never pointed at the other org's
  generator.

A repo scaffolded from this cell obtains its card files by
that route, in this order:

1. The member is enrolled in the generator's fleet manifest
   — name, invocation, and install home are the manifest
   inputs of record.
2. Once the member's binary is installed and serving,
   `card_regenerate` is called for the member (optional
   `profiles` for env-selected launches; optional
   `source_commit` for deploy provenance).
3. The staged repo copy is committed by the member's own
   landing act; the generator never commits it.

Consequences for this standard:

- The page's Tools tab renders the tool list of record from
  the generated card — the fleet interface extension's
  `params.tools` array — never a hand-typed list.
- A template, scaffold, or hand-authored file that emits a
  card pair in its own shape is a conformance failure under
  §7, exactly as an invented badge is under §1: the fact has
  one source, and the source is the live surface through the
  generator of record.
- Where this page and the generated card disagree, the
  generated card governs the facts it carries (tool list,
  version stamp, invocation); the page's own census facts
  (standing, currency, checks) are governed by their own
  records as stated above.
