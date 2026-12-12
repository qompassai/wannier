# MCP Tasks (SEP-2663) — wiring and the broker seam

This server advertises `io.modelcontextprotocol/tasks` and
serves `tasks/get`, `tasks/update`, and `tasks/cancel`. The
lifecycle runs on rmcp's `TaskManager` (the SDK's SEP-2663
runtime); `src/tasks.rs` carries the estate-specific layer:
the adoption policy and the defaults. This page is the
doctrine a rendered project inherits with the wiring.

## The shape

- A task is an augmentation of an ordinary `tools/call`,
  decided by the server per request. The client declares the
  extension in the request's `_meta` client capabilities; the
  server either returns the ordinary tool result or a
  `CreateTaskResult` (`resultType: "task"`). There are exactly
  three lifecycle methods: `tasks/get` (terminal responses
  carry `result` / `error` inline), `tasks/update`
  (inputResponses answering inputRequests), `tasks/cancel`
  (cooperative). There is no `tasks/list` and no
  `tasks/result` — task ids are unguessable, and the client
  holds the handles it created.
- Statuses are exactly: `working`, `input_required`,
  `completed`, `failed`, `cancelled`. A tool result with
  `isError: true` is a **completed** task; `failed` is for
  JSON-RPC errors only.
- A client that did not declare the extension on a request
  receives the complete synchronous answer, byte-identical to
  the pre-Tasks behaviour. A request that cannot be served
  without the capability refuses `-32021` (Missing Required
  Client Capability) — never a silent degradation.
- Every task carries `ttlMs` and `pollIntervalMs` from
  creation. Past its TTL a task settles `failed` and is later
  evicted; polling an evicted id is a typed `-32602`.

## Adoption law

Adopt per-tool, never blanket. A tool becomes task-augmented
only when all three hold (the fit test): its runtime is
genuinely long or approval-gated; the result is the same tool
result when it arrives; its callers can poll. Converting an
existing synchronous call additionally requires the recorded
trial-and-compare (the `tests/comparison.rs` two-shape
harness) on the same workload, recorded before the
conversion. New task-shaped calls are additive. A subsecond
tool given a task handle is pure overhead, and a no-fit
verdict is recorded with its reason, not omitted.

## The broker seam

Where this server runs heavy compute, the estate heavy
broker remains the execution substrate. Tasks is the
in-protocol async **face**; a task handle is a view onto
work, never an admission ticket.

- **Class I — in-process tasks.** Long in wall-clock, light
  in resources: network waits, multi-step orchestration,
  approval-gated flows (operator holds surface as
  `input_required`). These run on the server's own job
  fabric. No broker involvement.
- **Class B — broker-delegated tasks.** The task's worker
  does not execute the work; it submits to the broker under a
  job-id derived from the task id, and the task state mirrors
  the broker job: queued or yielded stays `working` with a
  statusMessage naming the queue state (never a fabricated
  progress claim); exit 0 completes with the job's result
  payload; a tool-level failure completes with an `isError`
  result; `failed` only for a protocol-level error of the
  server itself. `tasks/cancel` is cooperative: the server
  requests broker-job termination where supported, else
  marks the task cancelling and the worker discards the
  result on completion.
- **No-bypass invariant.** No path from `tools/call` to
  heavy compute exists except through broker admission.
  Wiring Tasks changes the *response shape* of long calls,
  never their admission path: a server that submits to the
  broker today keeps the identical submission; only the wait
  moves from the call to the poll loop.
- **Identity.** Task ids carry 128-bit randomness; the store
  binds each task to its creating session, and get / update /
  cancel on an unknown or foreign-session id answer as
  unknown-task. Broker job-ids derived from task ids keep
  broker logs joinable to the protocol surface.

## HTTP face addendum (Salvo cell)

This cell serves Tasks over streamable HTTP (`src/http.rs` +
`tests/http.rs`). The stdio cell's proof header names a
`tasks-request-headers` scenario as binding the first
HTTP-serving lane; this cell's HTTP proof carries it: the
request-header legs assert that a `tools/call` missing
`Mcp-Method` and one missing `Mcp-Name` are both refused,
and the era legs assert legacy `initialize` and a legacy
`MCP-Protocol-Version` header are refused. Where the text
above says "the era guard", read "rmcp's negotiating
transport" on this face — there is no stdio guard here.
