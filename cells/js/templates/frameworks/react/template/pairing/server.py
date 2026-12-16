"""SKETCH — the Python pairing for the React items browser.

Documentation-grade code, not a second app: it shows the exact
payload shape the frontend's typed client (`src/api.ts`) consumes.
A real service replaces the in-memory seed with its store without
changing the schema. The full contract lives in the cell's
`docs/PAIRING.md`.

Run (dev):  uvicorn pairing.server:app --port 8000
The Vite dev server proxies /api -> http://127.0.0.1:8000, so no
CORS configuration is needed in dev; production serves the built
assets and /api on the same origin.
"""

from fastapi import FastAPI

app = FastAPI(title="items-api-sketch")

ITEMS = [
    {"id": 1, "name": "Alpha", "detail": "First seeded item"},
    {"id": 2, "name": "Beta", "detail": "Second seeded item"},
]


@app.get("/api/items")
def list_items() -> list[dict]:
    return ITEMS
