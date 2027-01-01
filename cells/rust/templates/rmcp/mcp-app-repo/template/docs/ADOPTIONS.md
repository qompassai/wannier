# Adoptions — this server's per-server record

The standing rule (MCP Repo Checklist §9) governs every
adoption in this repo:

- **Adoption is additive.** Adding an item adds a mechanism
  beside the existing one; nothing already working is
  displaced by an adoption.
- **Conversion is trial-and-compare.** Converting an
  existing shape to a new one runs both shapes on the same
  workload first — compared on correctness, latency and
  round-trips, client-visible behaviour, and failure modes —
  and the comparison is recorded **before** the conversion.
- **Modern era only.** Protocol 2026-07-28 shapes; no
  pre-2026 handshake forms, in either direction.

Every adoption lands a record in this file, at adoption
time, with four fields: the **fit verdict with its
reason**, the **base commit and branch** it landed on, the
**gate numbers as run**, and the **degradation evidence
actually performed** (what a client that negotiates nothing
was shown to receive). A claim without its record is not an
adoption.

Design and policy documents live in this `docs/` directory
and are written when this server makes a decision only it
has made — per-server, never boilerplate. Fleet examples of
the class: `A2A_DESIGN.md`, `COMPLIANCE.md`,
`POLICY_DESIGN.md`, `EFLO.md`, `SKILLS.md`. This file,
`EXTENSIONS.md`, and `TASKS.md` are this repo's working
members of the set.

## Records

### MCP Apps (SEP-1865) — adopted

- **Fit verdict:** fit. The server serves a data document
  whose natural second form is a rendered dashboard; the
  tool's text result is complete without it.
- **Base:** the template this repo was rendered from
  (wannier `mcp-app-repo` cell); the rendered project
  records its own base commit and branch here at render
  time.
- **Gates:** `tests/apps.rs` two-session protocol proof —
  the text result is byte-identical with and without the
  extension negotiated.
- **Degradation evidence:** the same proof's second
  session: a client declaring no extensions receives the
  complete document as text.

### MCP Tasks (SEP-2663) — mechanism adopted, no tool augmented

- **Fit verdict:** the mechanism fits the estate shape
  (durable handles for long or approval-gated calls); no
  shipped tool passes the per-tool fit test — the one tool
  is synchronous and short — so the shipped policy augments
  nothing. Doctrine and the broker seam: `docs/TASKS.md`.
- **Gates:** `tests/tasks.rs` (fixture policy proof) and
  `tests/comparison.rs` (the two-shape harness any future
  per-tool conversion must run first).
- **Degradation evidence:** a client that does not declare
  the extension on a request receives the ordinary
  synchronous result, byte-identical.

### Prompts primitive — adopted

- **Fit verdict:** fit. A summary request over the served
  document is the prompt this server's shape genuinely
  offers; it steers the client to the tool rather than
  duplicating the data.
- **Gates:** the era guard's prompts frames tests
  (`prompts/list` forwarded, `prompts/get` shape-validated)
  and the handler's unit surface.
- **Degradation evidence:** prompts are client-invoked; a
  client that never calls them loses nothing — the tool
  surface is complete without them.

### Server instructions, Convention 1 — adopted

- **Fit verdict:** fit, unconditionally — every estate
  server carries its instructions as `src/instructions.md`,
  embedded with `include_str!` and set in `get_info`.
- **Gates:** the three limits tests at the bottom of
  `src/server.rs` (non-empty / ≤ 2,048 chars total / first
  line ≤ 250 chars; first line self-sufficient; no
  nonexistent tool names). Authoring: `docs/INSTRUCTIONS-AUTHORING.md`.
- **Degradation evidence:** the limits themselves are the
  degradation design — the string steers correctly at the
  worst client truncation the fleet knows about.

### Skills over MCP (SEP-2640) — no fit, recorded

- **Fit verdict:** no fit. This server owns no skill
  corpus and its consumers share its disk; the two slots
  already distribute the repo's skills. The estate's
  serving server of record is gunsmith. Full reasoning:
  `docs/EXTENSIONS.md`.

### Server Cards (SEP-2127) — noted, not adopted

- **Fit verdict:** not adopted. A card describes a remote
  server; this server is stdio-only, the case cards cover
  least well, and a card would invent an endpoint. Revisit
  if a remote endpoint lands. Detail: `docs/EXTENSIONS.md`.

### Events, ext-auth, Interceptors, annotations, Variants — tracked

- **Fit verdict:** no adoption. Events are served by the
  estate's poll-mode posture; ext-auth's stable forms
  presuppose a transport this server does not have;
  Interceptors and the trust/action annotation drafts are
  vocabulary the estate tracks without adopting shapes;
  Variants have no implementations anywhere. Each entry's
  reasoning: `docs/EXTENSIONS.md`.
