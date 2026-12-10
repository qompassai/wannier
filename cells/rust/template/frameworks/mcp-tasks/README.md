# MCP Tasks (`io.modelcontextprotocol/tasks`) — framework entry

- **Verdict:** ADAPT as a template (Owner rulings 2026-12-09 20:27 PT: Tasks adopted on phlow, then fathom; this cell is the template shape for that adoption).
- **What it is:** the Beta (→ Core) extension that lets a server answer a request with a durable task handle (`CreateTaskResult`) instead of blocking: polling via `tasks/get`, mid-flight input via `tasks/update` / `input_required`, cooperative `tasks/cancel`.
- **Use-case fit:** long-running or approval-gated tool runs — phlow workflows with phlowgard holds, fathom extraction-class operations. Short tools keep answering synchronously; the extension permits per-request choice.
- **Wannier cell:** `cells/rust/templates/rmcp/task-server`
- **Maintenance evidence:** ext-tasks @ 09781e8 (Apache-2.0), audit §4 + §10.1 items 1–2 (DECISION-RULED ADAPT), checked 2026-12-09.
- **Links:** see the cell's `docs/LINKS.md` (official sources,
  dated).
