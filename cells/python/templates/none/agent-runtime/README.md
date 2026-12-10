# agent-runtime — Python × plain (no framework) framework template

A wannier cell that renders a minimal-but-real agent runtime in
plain Python: a bounded **planner -> coder -> reviewer** loop over
a shared safe runtime, an operator-approved check step, and a
model-backend interface with a deterministic fake backend — the
shape of phlow's legacy Python runtime (**flow**), codified.
Standard library only: there is no framework, and that is the
point of the cell. Plain Python is what the exemplar runs on, so
plain Python is what the cell pins.

- **Taxonomy:** language `python` · framework `none` ·
  use-case `agent-runtime` (PLAN vocabulary: `agent-runtime`).
- **Render address:**
  `wannier copy <wannier-repo>//cells/python/templates/none/agent-runtime <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins (checked 2026-12-09):** CPython **3.14** (3.14.0 released
  2025-10-07; latest patch 3.14.11, 2026-12-08 — python.org /
  PEP 745; the gate host's interpreter is 3.14.10), ruff **0.17.6**,
  pytest **9.2.0** (both the gate host's installed versions,
  verified firsthand 2026-12-09). Runtime dependencies: **none**.

## Decision tree — is plain Python the right tool here?

Work the branches in order; each condition is checkable before you
write code.

1. **The runtime must serve many concurrent model calls with
   structured streaming, provider failover, and a hosted control
   plane.** Check: name the concurrency and failover requirements
   in numbers; if they are real today, a hand-rolled loop will
   grow into a framework badly. → **A framework runtime**
   (LangGraph / provider SDK stacks) — accept the dependency and
   its release cadence.
2. **The deliverable is an MCP server.** Check: does the tool
   surface speak MCP? The estate standard is rmcp (Rust,
   D-113). → **The Rust × rmcp cell**, not this one.
3. **The agent is a face of an existing Rust estate runtime**
   (phlow's current Rust workspace, rose). Check: is there a
   shipping Rust runtime the agent must share state with? →
   **Extend that runtime**; do not start a parallel Python one.
4. **You need a TUI or GUI face as the primary surface.** Check:
   is the face the product, or a thin CLI over the loop? If the
   face is the product → **ratatui (Rust) / Slint cells**. A thin
   CLI is this cell's home ground.
5. **You need a bounded agent loop you can read end-to-end, test
   with no network, and audit line by line** — the estate's
   planner -> coder -> reviewer shape, operator-approved checks,
   stdlib only. Check: every dependency you are tempted to add
   has a stdlib answer or a stated reason. → **Plain Python —
   this cell.**

**Recommendation:** for estate agent tooling that is a loop plus
checks — the flow pattern — plain Python via this cell is the
default. Escalate to branches 1–4 only when their checkable
condition is actually met.

## Gates (evidence of record, 2026-12-09)

1. Renders via `wannier copy` with `--defaults` and with a named
   `--data` set; both renders' pytest suites pass (validation +
   adversarial).
2. In each render: `ruff check .` and `ruff format --check .`
   clean at the strict profile; `python scripts/smoke.py` exits 0.
3. `wannier verify` on a render exits 0.
4. Snippet gate: every `docs/snippets/` file executes against the
   pinned interpreter with the rendered project's `src/` on
   `PYTHONPATH` (mechanism: `PYTHONPATH=<render>/src python
   docs/snippets/<file>.py`, exit 0) — snippets are runnable
   programs, not illustrations.
5. Rendered `LICENSE` passes the TEMPLATE-STANDARD checksum gate
   for the chosen `license_kind` (Apache-2.0: byte-identical to
   the estate canonical text modulo the appendix copyright line,
   holder `Qompass AI`).
6. Docs pack complete: this decision tree, `docs/ARCHITECTURE.md`
   (Mermaid), `docs/SNIPPETS.md` + `docs/snippets/`,
   `docs/RULES.md` (severity-tagged rule entries, TEMPLATE-STANDARD
   §6 format), `docs/LINKS.md` with dated evidence, and the
   `frameworks/none` entry.

## Publish cues

Dry-run only (wannier never publishes): `python -m build --wheel`,
`twine check dist/*` (run inside the render's Nix shell).

## Docs pack

- `docs/ARCHITECTURE.md` — loop structure and data flow (Mermaid).
- `docs/SNIPPETS.md` + `docs/snippets/` — gated, runnable fragments.
- `docs/RULES.md` — the cell's rules, one severity-tagged entry each.
- `docs/LINKS.md` — official links with dated currency evidence.
- Framework entry: `cells/python/template/frameworks/none/README.md`.
