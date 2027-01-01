# Extensions — what this server wires, names, and declines

This server's extension map, in the MCP Repo Checklist's
terms. Extensions are negotiated capabilities layered
**beside** the core surface, never steps in a pipeline: a
client that negotiates nothing still gets the complete core
behaviour. Each entry states its lifecycle status as the
specification itself gives it, what this server does with
it, and — where the answer is "nothing" — the reason, so
nobody mistakes silence for the extension not existing.

This is the slim server shape: one Apps dashboard, the
prompts primitive, and the named map below. The full fleet
repo shape — Tasks wired, the memory set, the complete
docs set — is the sibling `mcp-app-repo` cell; a project
that outgrows this shape is re-stamped from it, not grown
by accretion here.

## Wired here

- **MCP Apps** (`io.modelcontextprotocol/ui`, SEP-1865,
  Stable 2026-01-26): advertised with the Apps HTML MIME
  type; the dashboard is served as a `ui://` resource over
  the ordinary resources methods. Degradation: a client
  that does not declare the extension receives the tool's
  complete text result — the App is an enhancement, never
  the only path to the data. The two-session proof in
  `tests/apps.rs` is the gate.
- **Prompts** (a core primitive, not an extension): the
  capabilities enable prompts and the handler serves
  `prompts/list` / `prompts/get`; the era guard forwards
  both. The one shipped prompt, `summarize_dashboard`, is
  a summary request over the document `dashboard_data`
  serves — an enhancement in the Apps sense, never the
  only path to the data.

## Named, not wired here

- **MCP Tasks** (`io.modelcontextprotocol/tasks`,
  SEP-2663, Stable 2026-07-28): the durable-task shape for
  genuinely long-running or approval-gated calls. Not
  wired in this slim cell — its one tool is synchronous
  and short, and task adoption is per-tool behind a fit
  test and a recorded comparison, never blanket. The
  sibling `mcp-app-repo` cell carries the wired form and
  its doctrine.
- **Skills over MCP** (SEP-2640, Final SEP, extension at
  Beta lifecycle stage): skills as resources under
  `skill://` URIs, `skills/list` with frontmatter verbatim,
  `skills/get` with per-file `sha256:{hex}` digests,
  directory reads behind `directoryRead`, body-first
  loading, identity as server-identity + URI. The fit test
  asks for a defined skill set the server is the natural
  home for, consumers that cannot read its disk tree, and
  a read-only served set; this server owns no skill corpus
  and its consumers share its disk, where the two slots
  (`.agents/skills/`, `.claude/skills/`) already distribute
  the repo's skills. **Verdict: no fit — recorded, not
  omitted.** The estate's serving server of record is
  gunsmith. Two standing facts: the local tree and skills
  over MCP are two doors to the same artefact, never
  pipeline stages; and host consent — default deny without
  an explicit runtime declaration, approval bound to the
  identity pair plus per-file digests, the narrower of
  allowed-tools and host policy governing — is the
  consumption contract binding the first future consumer.
- **Server Cards** (SEP-2127, Experimental): *note-size
  adoption.* One schema at a well-known location describing
  a **remote** server for pre-connection discovery —
  distinct from `server.json` and from the A2A Agent Card
  (`.well-known/agent-card.json`, which this repo ships).
  This server is stdio-only: the case cards cover least
  well. No card is shipped; a card for a server with no
  remote endpoint would invent an endpoint.
- **Events**: *estate posture — poll mode only.*
  Event-shaped state is pulled on the client's cadence
  (re-calling `dashboard_data`), never pushed as a second
  channel. No Events extension is implemented.
- **ext-auth**: Enterprise-Managed Authorization and OAuth
  Client Credentials (JWT-assertion form) are Stable
  2026-07-28; DPoP and Workload Identity Federation are
  Experimental. *Nothing taken:* the stable forms
  presuppose an HTTP transport and an authorization
  server; this cell is stdio with neither. Auth is designed
  when a remote transport lands, as a separate commissioned
  lane.
- **Interceptors** (SEP-2624, Experimental): *vocabulary
  only* — middleware-style interception of MCP traffic;
  its estate neighbour is phlowgard's `decide()` shape.
  This server's era guard is a framing and era front door,
  not an authorization interceptor, and is not renamed as
  one.
- **Trust and action annotations** (the ex-SEP-1913 /
  SEP-2061 drafts, Experimental): *tracked vocabulary, not
  adopted shapes*, converging with the registry's reserved
  `verification.tool_classes`. This server's tools already
  carry the base specification's annotation hints at birth
  — that is the core surface, not these drafts.
- **Variants** (SEP-2053, Experimental): *track only.* No
  implementations exist anywhere yet.

## Adapters at seams

Client configuration is generated from the Agent Card, not
hand-provisioned (estate route D-1606): the card at
`.well-known/agent-card.json` is the adapter's input at the
seam where this repo meets a runtime. Hand-editing a client
config to point at this server, where a card exists, is the
thing the adapter replaces.

## Packaging note

The payload ships an MCPB `manifest.json` (manifest_version
0.3, binary server type) so this project is bundle-ready:
build the release binary, place it at `server/<binary>`,
and `mcpb pack`. The manifest's tools list is
hand-maintained (`tools_generated: false`) and moves in the
same change as the tool surface.
