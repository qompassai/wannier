# Architecture — rendered mcp-server project

```mermaid
flowchart TD
    HOST[MCP host / client<br/>any modern-era client] -->|stdio: JSON-RPC frames| MAIN
    subgraph proc["Server process (src/)"]
        MAIN[main.rs<br/>thin shell: serve stdio, wait]
        MAIN --> SRV[server.rs<br/>rmcp handler: tool router,<br/>parameter decoding, error mapping]
        SRV -->|ping| CORE[lib.rs<br/>pure core: ping_reply]
        SRV -->|word_count| CORE2[lib.rs<br/>pure core: count_text<br/>MAX_TEXT_BYTES bound]
    end
    SRV -->|CallToolResult / McpError| HOST
    REG[server.json<br/>registry record] -.->|describes| proc
    CARD[.well-known/agent-card.json<br/>capability manifest] -.->|describes| proc
```

## Notes

- **Ownership:** the core (`src/lib.rs`) owns all tool behaviour and
  is pure and synchronous; the handler (`src/server.rs`) owns
  protocol concerns only — parameter decoding, tool registration,
  and mapping core refusals onto MCP error codes. `src/main.rs`
  owns nothing but the serve loop.
- **Data flow:** host → server frames on stdin; tool calls route
  through the `ToolRouter` to a handler method, which calls the
  core and wraps the result as a `CallToolResult` text block.
  Diagnostics flow to stderr only; stdout is frames, exclusively.
- **Era:** `get_info` advertises protocol version 2026-07-28 and
  tools capability only (fleet standard D-113: modern era only).
  No resources, prompts, or HTTP transport — those are deliberate
  additions a project makes when it needs them, not defaults.
- **Bounds:** `word_count` input is bounded by the named constant
  `MAX_TEXT_BYTES` (64 KiB), enforced in the core before counting;
  refusal is whole and surfaces as `invalid_params`.
- **Test flow:** `tests/protocol.rs` serves the real handler on one
  half of an in-process duplex transport and drives it with the
  real rmcp client on the other half — session setup, `tools/list`,
  and `tools/call` all cross the actual protocol stack.
- **Registry surfaces:** `server.json` (MCP registry) and
  `.well-known/agent-card.json` (estate capability manifest) are
  descriptions of the same tool list; they change in the same
  commit as the tools they describe.
