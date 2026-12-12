# The comparison harness — judging conversions, not presuming them

**Standing rule (Owner, 2026-12-09 21:07 PT):** extension
adoption is ADDITIVE by default. If it makes sense to change a
tool call to an extension shape (an MCP App, a Task, …), trial
and compare first. The harness exists to judge conversions,
not to presume them.

## The shape

The payload ships the harness as its own gate test,
`tests/comparison.rs`: a **two-shape runner** that executes the
same workload twice against the real binary —

- **Plain shape:** a session that withholds the extension and
  works through `tools/call` alone.
- **Extension shape:** a session that negotiates the extension
  and takes the App path a rendering host takes (discover with
  the extension advertised, `resources/list`, `resources/read`,
  then the same tool calls).

— and fills in the **record table**:

| Column | What it proves |
|---|---|
| Correct | Both shapes return the same underlying data (the App embeds the document the plain call returns; tool text byte-identical across shapes) |
| Latency / round-trips | The measured cost of the shape: wall time for the workload and the exact RPC count (the App shape pays discover/list/read round-trips the plain shape does not) |
| Payload bytes | What actually crosses the wire per shape (text document vs rendered HTML) |
| Client-visible behaviour | What a user of each shape actually sees (text only vs a rendered dashboard in a sandboxed iframe) |
| Failure modes | Each shape's refusal, by name and code (unknown tool vs unknown URI) |

The runner writes the filled table to `comparison-record.md`
(under `target/`, or `$COMPARISON_RECORD`) on every gate run —
the record is an artefact of the run, not a document someone
maintains by hand.

## How a conversion decision uses it

A future conversion (this tool becomes a Task; another tool
gains an App; a plain server adopts this cell) is proposed
with a fresh comparison record attached. The conversion is
justified only by a row the plain shape cannot match —
client-visible behaviour is the App shape's usual candidate;
a Task shape's candidate would be surviving disconnection /
`input_required` — never by the extension merely existing.
Absent that row, the additive default stands: keep the plain
shape, add the extension surface beside it if it earns its
own row.
