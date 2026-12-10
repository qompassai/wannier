# Links — plain Python (no framework)

Official sources first. Currency evidence checked against primary
sources on **2026-12-09**. The "framework" of this cell is CPython
itself, so the evidence is the interpreter's release record and
the standards the payload cites.

## Official

- Python documentation (3.14): https://docs.python.org/3.14/
- What's new in Python 3.14: https://docs.python.org/3.14/whatsnew/3.14.html
- Python downloads / releases: https://www.python.org/downloads/
- PEP 745 — Python 3.14 release schedule: https://peps.python.org/pep-0745/
- PEP 723 — Inline script metadata: https://peps.python.org/pep-0723/
- PEP 735 — Dependency groups in pyproject.toml: https://peps.python.org/pep-0735/
- Repository (CPython): https://github.com/python/cpython
- Ruff documentation: https://docs.astral.sh/ruff/
- pytest documentation: https://docs.pytest.org/

## Currency evidence (2026-12-09)

- CPython **3.14.0 released 2025-10-07** (PEP 745 schedule, kept);
  the 3.14 line is in bugfix status until 2027-10, security fixes
  to 2030-10. Latest patch: **3.14.11, released 2026-12-08**
  (python.org release page, checked 2026-12-09).
- Gate host interpreter, verified firsthand 2026-12-09:
  `python3 --version` → **Python 3.14.10** on primo — inside the
  pinned `>=3.14,<3.15` range; the pin is the 3.14 line, not one
  patch.
- Dev tools, verified firsthand on the gate host 2026-12-09:
  `ruff --version` → **ruff 0.17.6**; `python3 -m pytest --version`
  → **pytest 9.2.0**. Those exact versions are the pyproject
  PEP 735 dev-group pins.
- Death flags: none — CPython 3.14 is a supported line (devguide
  status: bugfix), no EOL or deprecation applies inside the pin.

## Exemplar

- phlow's legacy Python runtime (**flow**) — the planner -> coder
  -> reviewer pattern this cell codifies (FOLLOW-ON-CENSUS row 9;
  PLAN §2, STACK-FIT §3.1 Tier A, W25). Estate-internal source; the
  pattern, not phlow's current Rust workspace, is what lands here.
