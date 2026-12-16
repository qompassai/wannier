"""Items browser — the browser-side Python for the PyScript cell.

Runs in the browser under Pyodide (via PyScript). Fetches the item
list from the same-origin ``/api/items`` endpoint, maps the JSON
payload into view rows, and renders them into the page. The refresh
button re-runs the fetch.

The payload mapping (``items_from_payload``) is pure Python and is
unit-tested outside the browser by ``tests/test_main.py``; the
browser-only imports (the ``pyscript`` module, which exists only
inside PyScript) are guarded so this module also imports under plain
CPython.
"""

from __future__ import annotations

import asyncio
from typing import Any

try:
    from pyscript import document, fetch, when
except ImportError:  # outside the browser: the pure logic still imports
    document = fetch = when = None  # type: ignore[assignment]


def items_from_payload(payload: Any) -> list[dict[str, str]]:
    """Map a decoded ``/api/items`` payload to view rows.

    The endpoint answers a JSON list of objects with ``name`` and
    ``stock`` string fields. Anything else is a contract breach and
    raises ``ValueError``.
    """
    if not isinstance(payload, list):
        raise ValueError("items payload must be a JSON list")
    rows: list[dict[str, str]] = []
    for entry in payload:
        if not isinstance(entry, dict):
            raise ValueError("each item must be a JSON object")
        name = entry.get("name")
        stock = entry.get("stock")
        if not isinstance(name, str) or not isinstance(stock, str):
            raise ValueError("each item needs string 'name' and 'stock'")
        rows.append({"name": name, "stock": stock})
    return rows


def render_items(rows: list[dict[str, str]]) -> None:
    """Render view rows into the ``#items`` region as a list."""
    region = document.querySelector("#items")
    region.replaceChildren()
    if not rows:
        empty = document.createElement("p")
        empty.textContent = "No items yet."
        region.appendChild(empty)
        return
    listing = document.createElement("ul")
    listing.className = "items"
    for row in rows:
        line = document.createElement("li")
        line.textContent = f"{row['name']} — {row['stock']}"
        listing.appendChild(line)
    region.appendChild(listing)


async def refresh_items() -> None:
    """Fetch ``/api/items`` and render the result."""
    response = await fetch("/api/items")
    payload = await response.json()
    render_items(items_from_payload(payload))


if when is not None:

    @when("click", "#refresh")
    async def _on_refresh(_event: object) -> None:
        await refresh_items()


if fetch is not None:
    # Initial load: schedule the first fetch on the browser event
    # loop (Pyodide's loop is the browser's).
    asyncio.ensure_future(refresh_items())
