# Capability doc — wannier

- **Server:** wannier 0.4.0 (`io.github.qompassai/wannier`)
- **Implementation:** rmcp
- **Protocol era:** 2026-07-28
- **Transport:** stdio
- **Surface of record:**
  - The installed server at `/opt/wannier/bin/wannier` (invocation `wannier serve`, per `/opt/wannier/specs/agent-card.json`; gunsmith specs generated from source commit `8ae59af`)
  - This repo's source on the doc-branch base (see the base note below)
- **Probe basis:** live probe of the installed server, 2026-12-11 — `server/discover`, `tools/list`, `resources/list`, `resources/read`, and a `catalogue_list` call all answered; `prompts/list` and `resources/templates/list` answered by the era guard (below).
- **Evidence rule:** every claim below traces to that live probe or to source in this tree — file and line named where it matters.
- **Scope:** this doc is descriptive and prescriptive only; it changes no code.
- **Base note (read first):**
  - This doc branch bases on the MCP branch tip `pax/wannier-mcp-20261208` @ `3432001`, per the rollout commission.
  - The installed 0.4.0 (`8ae59af`) is a descendant of that tip on the `main` lineage (the MCP branch is an ancestor of `main`; verified by `git merge-base`).
  - So the base source predates the MCP Apps tranche: no `src/mcp/app.rs`, `catalogue_list` has no `mode` argument, `get_info` enables tools only, and the `INSTRUCTIONS` const lacks the Apps sentence.
  - Where live and base-source disagree, the live installed surface governs and the delta is named (§2, §6 gap 5).

---

## Format spec — the fixed section set for every fleet capability doc

- Every fleet MCP server carries one capability doc in its repo's docs, following this exact section set, in this order:
  - **0. Header**
    - Server name, version, registry name, implementation, protocol era, transport
    - The surface of record (installed binary / card / specs) and the date of the probe the doc rests on
    - Example:
    ```markdown
    # Capability doc — wannier

    - **Server:** wannier 0.4.0 (`io.github.qompassai/wannier`)
    - **Implementation:** rmcp
    - **Protocol era:** 2026-07-28
    - **Transport:** stdio
    - **Surface of record:** the installed server at `/opt/wannier/bin/wannier` (probe date 2026-12-11)
    ```
  - **1. Instructions**
    - The server's `instructions` string, drafted to the surveyed pattern (see the fleet instructions survey)
    - First line ≤ 250 chars carrying the key rule (some clients show only the first 250 chars of a deferred server's first line)
    - Call rules paired with skip rules
    - Failure behaviour stated
    - Total ≤ 2,048 chars (the known client truncation ceiling)
    - The doc prints the string verbatim and its two counts
    - Example (excerpt — the string as entered, first and last lines shown):
    ```json
    "instructions": "Use wannier before scaffolding from any estate template: catalogue_list first, then catalogue_get for the cell — never scaffold from a remembered or guessed cell, and never edit catalogue.yml by hand.\n…\nCell ids are exactly as catalogue_list returns them (cells/<name>). If an id does not resolve, list again; never invent or approximate an id."
    ```
  - **2. Capability declarations**
    - Field by field, alphabetical (completions, experimental, extensions, logging, prompts, resources, tools)
    - Current declaration (from a live discover/probe or the code)
    - Recommended declaration
    - The behaviour that backs it — or why it stays undeclared
    - No recommended declaration without the behaviour that backs it
    - Example (one field, entered as wannier enters it):
    ```json
    "tools": {}
    ```
    - Example (the field's doc entry):
    ```markdown
    - **Current:** declared `{}`
    - **Recommended:** keep `{}`
    - **Why:** 5 tools served from compiled-in definitions (`tool_definitions()`); no `listChanged` (the list cannot change within a build).
    ```
  - **3. Per-tool annotations**
    - A table over *every* tool from a live `tools/list`
    - The four hints (readOnly, destructive, idempotent, openWorld)
    - Current value (or "unset → spec default") and recommended value
    - Each justified by what the tool does in code
    - The meaning of each hint, with its spec citation
    - Example (one tool's row, and the profile it comes from):
    ```markdown
    | catalogue_list | unset → F | unset → T | unset → F | unset → T | **T** | **F** | **T** | **F** | Pure read over the manifest… |
    ```
    ```json
    "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
    ```
  - **4. Completions candidates**
    - Which prompt arguments / resource-template variables should complete, and from which server-held set
    - If no surface exists where completions apply, the doc says so plainly, with the evidence
    - Example (the exchange a candidate would serve):
    ```json
    → { "method": "completion/complete",
        "params": {
          "ref": { "type": "ref/prompt", "name": "recall" },
          "argument": { "name": "note", "value": "dec" } } }

    ← { "result": { "completion": {
          "values": ["decisions.md", "december-walk.md"],
          "total": 2, "hasMore": false } } }
    ```
    - Example (the no-surface verdict, as wannier's doc states it):
    ```markdown
    - **Verdict: none.** Live probes return `-32601` for `prompts/list` and `resources/templates/list` at the era guard, and the single resource is a fixed URI with no template variables — there is no argument surface a `completion/complete` handler could serve.
    ```
  - **5. Structured-output candidates**
    - Which tools should declare `outputSchema` and return `structuredContent` (schema shape sketched for the top candidates)
    - Which stay text, and why
    - Example (one candidate's declaration):
    ```json
    "outputSchema": { "type": "object", "properties": { "id": { "type": "string" }, "freeze_sha256": { "type": "string" }, "valid": { "type": "boolean" } }, "required": ["id", "freeze_sha256", "valid"] }
    ```
  - **6. Gaps summary**
    - The delta between current and recommended, ordered by value
    - The implementation backlog this doc creates
    - Example (one gap entry):
    ```markdown
    - **1. No tool carries annotations.**
      - Every tool presents the spec defaults — a pure catalogue read presents as destructive and open-world.
      - Fix: set the §3 profiles in `tool_definitions()`. Declaration work only; no behaviour change.
    ```

---

## 1. Instructions

- **Current state: present — one of the fleet's few servers that sets the field.**
  - A live `server/discover` against the installed server returns `instructions` (1,344 chars).
  - In source, `get_info` (`src/mcp/server.rs`, `impl ServerHandler for WannierServer`) sets `info.instructions = Some(INSTRUCTIONS.to_string())`; the const is at `src/mcp/server.rs:39` on the doc-branch base.
  - The installed string is the base string plus one closing sentence about the MCP Apps catalogue browser (the Apps tranche, `8ae59af`, is not on the base branch — see the header base note).
- **What is wrong with the current string:**
  - It is a single line: first line = 1,344 chars, so a client that shows only the first 250 chars of a deferred server's first line truncates it mid-sentence — the front-loaded position carries the server's self-description, not its key rule.
  - It describes the surface well (freeze verification, `WNR-PENDING`, resolve/enrol governance, the SFW/boudoir split) but states no explicit skip rule and no id-handling rule.
  - Its refusal semantics are partial: `WNR-FREEZE` and `WNR-PENDING` are named; `WNR-ANSWERS` and `WNR-RESOLVE-UNSUPPORTED` appear only in tool descriptions.
- **Recommended string (DRAFT ONLY — not set in code by this doc):**
- **Counts:** 1,634 chars total; first line 200 chars.
- **Cite:** [MCP schema — `instructions` on the discover/initialize result](https://modelcontextprotocol.io/specification/2026-07-28/schema)
- **What you enter:**

```json
"instructions": "Use wannier before scaffolding from any estate template: catalogue_list first, then catalogue_get for the cell — never scaffold from a remembered or guessed cell, and never edit catalogue.yml by hand.\nWannier is the estate's SFW template registry and scaffolding server (boudoir's twin): deterministic template cells (wannier.yml + template/ tree) pinned by freeze hashes in catalogue.yml, each with fold provenance. Five tools: catalogue_list, catalogue_get, template_validate, template_resolve, template_enrol.\nCall catalogue_list (mode \"index\" to route, mode \"full\" when you need freeze hashes or provenance) to find a cell; catalogue_get to fetch it freeze-verified; template_validate before enrolment or after editing a cell document; template_resolve to render a cell against an answers document in memory.\nSkip wannier when no template, cell, or catalogue question is in play. NSFW catalogue content belongs to boudoir, never wannier; instrument-family cells do not resolve here.\ntemplate_enrol is governed and writes the manifest: enrol only with manifest-grade provenance (source_workflow, record, date), an `sfw` label, and a document matching a cell already in the tree byte for byte.\nRead every refusal by its WNR-* code and stop: WNR-PENDING (slot not yet fulfilled), WNR-FREEZE (bytes differ from the pin), WNR-ANSWERS (unanswered question with no default), WNR-RESOLVE-UNSUPPORTED (instrument family). Do not retry template_enrol after a refusal without fixing the named cause.\nCell ids are exactly as catalogue_list returns them (cells/<name>). If an id does not resolve, list again; never invent or approximate an id."
```

- **Drafting notes:**
  - The draft preserves every load-bearing fact in the current string (freeze-verified get, pending-by-name, enrol governance with census + rollback implied by "governed", the SFW/boudoir split, the CLI hand surface is dropped to fit the ceiling — it is README material, not a call rule).
  - The `mode` wording describes the installed 0.4.0 surface; on the doc-branch base `catalogue_list` has no `mode` argument yet (§6 gap 5).

## 2. Capability declarations

- **Source:** the live `server/discover` result (installed server, 2026-12-11).
- **Current declarations, as returned:**

```json
"capabilities": {
  "extensions": { "io.modelcontextprotocol/ui": { "mimeTypes": ["text/html;profile=mcp-app"] } },
  "resources": {},
  "tools": {}
}
```

- **Net:**
  - The declared set is honest for the installed server.
  - On the doc-branch base, `get_info` enables tools only (`ServerCapabilities::builder().enable_tools()`); the `resources` and `extensions` declarations arrive with the Apps tranche on the `main` lineage (§6 gap 5).

### completions

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - No surface exists for completions to attach to: the era guard answers `prompts/list` and `resources/templates/list` with `-32601` without forwarding them (see §4).
  - Declaring it would promise a handler with nothing to complete.
- **Cite:** [MCP — Completion](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/completion)
- **What you enter** (only if a surface existed — wannier enters nothing):

```json
"completions": {}
```

### experimental

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server offers no experimental, non-standard capability.
  - Everything it does is in the era's core surface or the one declared extension.
- **Cite:** [MCP schema — `experimental` capability map](https://modelcontextprotocol.io/specification/2026-07-28/schema)
- **What you enter** (wannier enters nothing):

```json
"experimental": {}
```

### extensions

- **Current:** `io.modelcontextprotocol/ui` with `mimeTypes: ["text/html;profile=mcp-app"]`
- **Recommended:** keep, unchanged
- **Why:**
  - Backed in the installed build: `src/mcp/app.rs` (on the `main` lineage) serves the catalogue browser as the `ui://wannier/catalogue-browser` resource, rendered at read time from the full catalogue summaries.
  - `catalogue_list`'s live tool definition carries the `_meta.ui.resourceUri` link.
  - Verified live: the resource is in `resources/list` and `resources/read` renders it (90 entries at probe time); tool text is byte-identical with and without Apps negotiation.
  - Not present on the doc-branch base — see the header base note.
- **Cite:** [MCP — Extensions overview](https://modelcontextprotocol.io/extensions/overview)
- **What you enter:**

```json
"extensions": { "io.modelcontextprotocol/ui": { "mimeTypes": ["text/html;profile=mcp-app"] } }
```

### logging

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server emits no `notifications/message`; its startup failure line (`WNR-IO: …`) goes to stderr.
  - Logging is also deprecated in the 2026-07-28 era.
  - Nothing to declare.
- **Cite:** [MCP — Logging](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/logging)
- **What you enter** (wannier enters nothing):

```json
"logging": {}
```

### prompts

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server defines no prompts; the era guard answers `prompts/list` with `-32601 method not found` and never forwards it (`src/mcp/guard.rs`, `classify()` — on the `main` lineage; the base branch's guard has the same closed method set).
  - Its guidance to callers belongs in `instructions` (§1), not in prompt templates it does not have.
- **Cite:** [MCP — Prompts](https://modelcontextprotocol.io/specification/2026-07-28/server/prompts)
- **What you enter** (wannier enters nothing):

```json
"prompts": { "listChanged": false }
```

### resources

- **Current:** declared `{}`
- **Recommended:** keep `{}`
- **Why:**
  - Backed in the installed build: `resources/list` returns exactly one resource (the Apps catalogue browser) and `resources/read` renders it from live catalogue state; the guard shape-checks `resources/read` (a missing or non-string `uri` refuses with `-32602`).
  - No `subscribe` — no resource-update notifications exist.
  - No `listChanged` — the list is one static entry per build; both flags correctly absent.
  - Not present on the doc-branch base — see the header base note.
- **Cite:** [MCP — Resources](https://modelcontextprotocol.io/specification/2026-07-28/server/resources)
- **What you enter:**

```json
"resources": {}
```

### tools

- **Current:** declared `{}`
- **Recommended:** keep `{}`
- **Why:**
  - Backed: 5 tools served from compiled-in definitions (`tool_definitions()`, `src/mcp/server.rs`).
  - No `listChanged` — the tool list cannot change within a build, so the flag's absence is accurate.
- **Cite:** [MCP — Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- **What you enter:**

```json
"tools": {}
```

## 3. Per-tool annotations

- **Source:** live `tools/list` against the installed server — **5 tools**, and **none of them carries an `annotations` object at all**.
- **In source:** `tool_definitions()` (`src/mcp/server.rs`) builds each tool from `Tool::default()` and sets only name, description, and input schema — no annotation profile exists anywhere in the tree.
- **Consequence:** the spec defaults apply to every tool, and they are wrong in both directions — a pure catalogue read presents as non-read-only, destructive, and open-world.
- **Cite:** [MCP — Tools (annotations)](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- **What you enter — the read profile** (catalogue_list, catalogue_get, template_validate, template_resolve):

```json
"annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
```

- **What you enter — the enrol profile** (template_enrol):

```json
"annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false }
```

- **What each hint means** (spec wording, [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)):
  - **`readOnlyHint`** — if true, the tool does not modify its environment.
    - Default when omitted: **false**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`destructiveHint`** — if true, the tool may perform destructive updates to its environment; if false, the tool performs only additive updates.
    - Meaningful only when `readOnlyHint` is false.
    - Default when omitted: **true**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`idempotentHint`** — if true, calling the tool repeatedly with the same arguments will have no additional effect on its environment.
    - Meaningful only when `readOnlyHint` is false.
    - Default when omitted: **false**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`openWorldHint`** — if true, the tool may interact with an "open world" of external entities; if false, the tool's domain of interaction is closed.
    - The schema's own example: the world of a web search tool is open, whereas that of a memory tool is not.
    - Default when omitted: **true**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **Standing caveat (the schema's own note):** all annotation properties are *hints* — they are not guaranteed to faithfully describe tool behaviour, and clients should never make tool-use decisions based on annotations received from untrusted servers.
    - Cite: [MCP — Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)

- **Reading the table:** "Current" is the live value — `unset → X` gives the spec default that applies because the field is absent. "Recommended" is the value the tool should carry.

| Tool | readOnly (cur) | destructive (cur) | idempotent (cur) | openWorld (cur) | readOnly (rec) | destructive (rec) | idempotent (rec) | openWorld (rec) | Justification (from the tool definitions and `src/mcp/tools.rs` dispatch) |
|---|---|---|---|---|---|---|---|---|---|
| catalogue_list | unset → F | unset → T | unset → F | unset → T | **T** | **F** | **T** | **F** | Pure read over the manifest: lists entries (index or full mode), optional `family` filter validated against the closed `FAMILIES` set. Modifies nothing. |
| catalogue_get | unset → F | unset → T | unset → F | unset → T | **T** | **F** | **T** | **F** | Pure read: fetches one enrolled cell document, freeze-verified against the manifest pin. Verification reads; it never repairs or writes. |
| template_validate | unset → F | unset → T | unset → F | unset → T | **T** | **F** | **T** | **F** | Pure validation of a supplied document (or an enrolled id, freeze-verified first): shape, manifest, freeze recomputation, config-law parse. Reports a verdict; stores nothing. |
| template_resolve | unset → F | unset → T | unset → F | unset → T | **T** | **F** | **T** | **F** | Renders in memory only — the description's own words are "Pure and deterministic": binds a cell to an answers document and returns the resolved scaffold; nothing is written to disk or catalogue. readOnly T is exact despite the generative flavour. |
| template_enrol | unset → F | unset → T | unset → F | unset → T | **F** | **F** | **F** | **F** | The one write: enrols a cell into `catalogue.yml` after provenance, byte-for-byte tree match, `sfw` label, and a whole-catalogue census with rollback. Additive/governed, not destructive — it adds an entry or fulfils a pending slot and deletes nothing — so destructive F. Not idempotent: a repeat enrolment of the same document is not a silent no-op (the entry already exists; the call re-runs governance against a changed manifest). |

- **openWorld F is correct for all 5:** wannier interacts only with its own catalogue tree and manifest, never with an external or open set of entities.

## 4. Completions candidates

- **Verdict: none — plainly, with the evidence.**
- **Why:**
  - Completions attach to prompt arguments and resource-template variables.
  - Live probes of the installed server: the era guard answers `prompts/list` and `resources/templates/list` with `-32601 method not found` without forwarding them (`src/mcp/guard.rs`, `classify()` forwards only `server/discover`, `tools/list`, `resources/list`, `resources/read`, `ping`, `tools/call`).
  - The single resource is a fixed URI (`ui://wannier/catalogue-browser`) with no template variables.
  - There is no argument surface a `completion/complete` handler could serve, so the `completions` capability stays undeclared (§2).
- **The near-misses worth recording:**
  - The `id` argument of `catalogue_get`, `template_validate`, and `template_resolve` is chosen from a server-held set (90 enrolled/pending ids at probe time), which *looks* like a completions candidate.
  - But completions do not apply to tool arguments — only to prompt arguments and resource-template variables.
  - The `family` filter (`harness | instrument | language | template`) is likewise a closed server-held set, but it is a tool argument, already enumerable in the tool description.
  - If wannier ever grows prompts (e.g. a "scaffold" prompt taking a cell argument), that argument becomes the first real candidate, completing from the catalogue index.
  - Until then: nothing to build.
- **Cite:** [MCP — Completion](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/completion)
- **What you enter** (the exchange shape, for when a surface exists — wannier serves none today):

```json
→ { "method": "completion/complete",
    "params": {
      "ref": { "type": "ref/prompt", "name": "scaffold" },
      "argument": { "name": "cell", "value": "cells/ru" } } }

← { "result": { "completion": {
      "values": ["cells/rust", "cells/rust-template"],
      "total": 2, "hasMore": false } } }
```

## 5. Structured-output candidates

- **The finding:**
  - No tool declares an `outputSchema`, and no tool returns `structuredContent`.
  - Verified live: the `catalogue_list` call result carries only `content` (pretty-printed JSON text) and `isError` — no `structuredContent` key.
  - In source: `call_tool` (`src/mcp/server.rs`) wraps every success payload as a single text block (`ContentBlock::text(serde_json::to_string_pretty(&payload))`).
- **The payloads are already structured:**
  - Every handler in `src/mcp/tools.rs` builds a `serde_json::Value` with a stable, self-describing shape before it is flattened to text.
  - So this is declaration + emission work against existing shapes, not new payload design.
- **Recommendation:** return `structuredContent` alongside the text and declare `outputSchema` per tool, in the order below.
- **Cite:** [MCP — Tools (`outputSchema` / `structuredContent`)](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)

- **Candidate 1 — catalogue_list** (the routing surface every caller uses first)
  - Index-mode shape observed live; full mode adds `sha256`, `provenance`, and `pending_source` per entry (observed in the Apps browser's embedded data).
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "count": { "type": "integer" }, "entries": { "type": "array", "items": { "type": "object", "properties": { "id": { "type": "string" }, "family": { "enum": ["harness", "instrument", "language", "template"] }, "format": { "type": "string" }, "content_label": { "enum": ["sfw"] }, "status": { "enum": ["enrolled", "pending"] }, "sha256": { "type": "string" }, "provenance": { "type": "object" }, "pending_source": {} } } } }, "required": ["count", "entries"] }
```

- **Candidate 2 — template_enrol** (the receipt is the governance record: id + freeze hash + pending fulfilment)
  - Shape exactly as built in `src/mcp/tools.rs` (`template_enrol`).
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "id": { "type": "string" }, "family": { "type": "string" }, "format": { "type": "string" }, "freeze_sha256": { "type": "string" }, "status": { "enum": ["enrolled"] }, "fulfilled_pending": { "type": "boolean" } }, "required": ["id", "freeze_sha256", "status"] }
```

- **Candidate 3 — template_validate** (a verdict clients will branch on)
  - Document-form shape exactly as built in `src/mcp/tools.rs` (`template_validate`); the by-id form's shape is `store.validate_by_id`'s return — pin it at implementation time.
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "id": { "type": "string" }, "format": { "type": "string" }, "family": { "type": "string" }, "freeze_sha256": { "type": "string" }, "valid": { "type": "boolean" } }, "required": ["id", "freeze_sha256", "valid"] }
```

- **Candidate 4 — catalogue_get** (the freeze-verified document fetch)
  - Shape exactly as built in `src/mcp/tools.rs` (`catalogue_get`); `document` is the cell document itself and stays schema-free (its own format, `wannier-cell/1`, governs it).
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "id": { "type": "string" }, "family": { "type": "string" }, "format": { "type": "string" }, "sha256": { "type": "string" }, "content_label": { "enum": ["sfw"] }, "provenance": { "type": "object" }, "document": { "type": "object" } }, "required": ["id", "sha256", "document"] }
```

- **Candidate 5 — template_resolve** (the resolved scaffold)
  - The payload is the `resolved-scaffold/1` document (per-file hashes + plan freeze, per the tool description); its full field set lives in `Store::resolve` (`src/catalogue.rs`) and should be pinned at implementation time.
  - Lower urgency than the four above: its consumers render the document whole rather than branching on fields.
  - **What you enter** (envelope only; pin the inner shape at implementation time):

```json
"outputSchema": { "type": "object", "properties": { "format": { "enum": ["resolved-scaffold/1"] } }, "required": ["format"] }
```

- **What stays text: error results, deliberately.**
  - A refusal is a sentence with a stable code (`WNR-PENDING`, `WNR-FREEZE`, `WNR-ANSWERS`, `WNR-RESOLVE-UNSUPPORTED`).
  - Domain failures already return as `isError` content carrying `{"error": {"code", "message"}}` as compact JSON, and params failures as protocol `-32602` — the machine-readable part already exists on both paths.
  - Forcing refusals into `outputSchema` would spend the schema budget where no client needs machine shape beyond the code it already gets.

## 6. Gaps summary — the backlog this doc creates, ordered by value

- **1. No tool carries annotations.**
  - All 5 tools omit `annotations`, so the spec defaults present every tool as non-read-only, destructive, and open-world — including `catalogue_list`, a pure manifest read.
  - A client applying the spec's defaults-plus-hints logic cannot tell the one governed write (`template_enrol`) apart from the four reads, and may gate or warn on harmless browsing.
  - Fix: set the two profiles in §3 in `tool_definitions()` (`src/mcp/server.rs`). Declaration work only; no behaviour change.
- **2. `outputSchema` declared on 0 of 5 tools, and `structuredContent` returned by none.**
  - Every payload is already a structured `Value` in `src/mcp/tools.rs`; `call_tool` flattens it to pretty-printed text, so clients must re-parse text to consume data the server held as data.
  - Fix: emit `structuredContent` alongside the text in `call_tool` and declare the §5 schemas, enrol/validate receipts and the catalogue list first.
- **3. `instructions` is a single 1,344-char line.**
  - The content is good; the shape defeats the clients the field exists for — a deferred server's first line is shown truncated at 250 chars, which here lands mid-description, and there is no explicit skip rule or id rule.
  - Fix: replace the `INSTRUCTIONS` const with the §1 draft (1,634 chars; first line 200 chars carrying the key rule; call/skip pairs; full `WNR-*` failure behaviour).
- **4. The server dies at startup without a catalogue root, and the card does not say so.**
  - Spawned from a directory with no `catalogue.yml` in it or any ancestor, `wannier serve` exits immediately with `WNR-IO: no catalogue.yml in this directory or any ancestor — pass --root or set WANNIER_ROOT` (observed firsthand during this doc's probe).
  - The agent card's invocation is bare `wannier serve` — a client wiring the server from the card alone, from an arbitrary working directory, gets a dead process with the explanation only on stderr.
  - Fix: name the root requirement (and the `/opt/wannier/specs/catalogue` home of the installed catalogue) in the card's invocation params or pass `--root` there.
- **5. The doc-branch base predates the installed surface.**
  - `pax/wannier-mcp-20261208` @ `3432001` lacks the Apps tranche that the installed 0.4.0 carries: no `src/mcp/app.rs`, no `resources`/extensions declarations in `get_info`, no `mode` argument or `_meta.ui` link on `catalogue_list`, and a shorter `INSTRUCTIONS`.
  - The installed build is not reproducible from this branch; the divergence is recorded here and in this doc's header so no reader mistakes the base source for the shipped surface.
  - Fix: a landing act that brings the MCP branch line and `main` back into one line of record — an Owner-gated merge decision, not doc work.
- **Everything else probed needs no work:**
  - The capability declarations (installed surface)
  - The absence of completions and prompts
  - The refusal taxonomy (params → `-32602`; domain → named `WNR-*` `isError` content)
