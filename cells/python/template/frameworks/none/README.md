# none (plain) — Python

- **Verdict:** CURRENT (2026-12-09) — plain CPython, no framework.
- **What it is:** The Python standard library on CPython 3.14, used
  directly: no web framework, no agent framework, no runtime
  dependency at all. "None" is an honest entry, not a missing one —
  the estate's Python agent shape (phlow's legacy runtime, flow)
  was built this way, and this entry records that the absence of a
  framework is a deliberate, evidenced choice.
- **Use-case fit:** The right tool for bounded agent loops,
  estate tooling scripts, and data pipelines whose shape the
  stdlib already covers (subprocess, argparse, dataclasses,
  typing protocols). Not the right tool when a real framework
  requirement exists — concurrent hosted model serving, an MCP
  server surface (estate standard is rmcp, Rust), or a web API
  with routing/auth needs that would otherwise be hand-rolled.
- **Wannier cell:** `cells/python/templates/none/agent-runtime`
  in qompassai/wannier — bounded planner -> coder -> reviewer
  loop, operator-approved checks, deterministic fake backend,
  pytest validation/adversarial split, ruff strict, Nix flake as
  the environment of record.
- **STACK-FIT:** §3.1, Tier A, W25 (flow exemplar).

## Maintenance evidence (checked 2026-12-09)

- Interpreter of record: **CPython 3.14** — 3.14.0 released
  2025-10-07 (PEP 745); latest patch **3.14.11, 2026-12-08**
  (python.org release page, checked 2026-12-09). The 3.14 line is
  in bugfix status until 2027-10, security fixes to 2030-10 —
  passes the release-recency and activity checks by construction.
- Gate host, verified firsthand 2026-12-09: `python3 --version`
  → Python 3.14.10 (primo), inside the cell's `>=3.14,<3.15` pin.
- Dev tooling pinned by the cell, verified firsthand on the gate
  host 2026-12-09: ruff 0.17.6, pytest 9.2.0.
- Death flags: none — there is no framework to abandon; CPython
  itself is actively maintained by the Python Steering Council
  and the CPython core team.
- Governance: the Python Software Foundation / Steering Council —
  https://www.python.org/psf/

## Links

- Official documentation: https://docs.python.org/3.14/
- What's new in 3.14: https://docs.python.org/3.14/whatsnew/3.14.html
- Repository: https://github.com/python/cpython
- Changelog / releases: https://www.python.org/downloads/
- PEP 745 (3.14 schedule): https://peps.python.org/pep-0745/
- PEP 723 (inline script metadata): https://peps.python.org/pep-0723/
- PEP 735 (dependency groups): https://peps.python.org/pep-0735/
- Community / support: https://www.python.org/community/
