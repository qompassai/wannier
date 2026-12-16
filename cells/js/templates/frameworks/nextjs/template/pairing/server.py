"""SKETCH — the Python pairing for the Next.js items browser.

Documentation-grade code, not a second app: it shows the exact
payload shape the frontend's typed client (`src/lib/api.ts`)
consumes, served by Django Ninja (the Phase 1 tracker's named
Next.js pairing). A real service replaces the in-memory seed with
its store without changing the schema. The full contract lives in
the cell's `docs/PAIRING.md`.

Run (dev):  python manage.py runserver 127.0.0.1:8000
(with this module's `api` mounted in the project's urls). The
Next.js rewrites in `next.config.ts` proxy /api ->
http://127.0.0.1:8000, so no CORS configuration is needed in dev
or in the same-origin production topology.
"""

from django.http import HttpRequest
from ninja import NinjaAPI, Schema

api = NinjaAPI(title="items-api-sketch")


class ItemOut(Schema):
    id: int
    name: str
    detail: str


ITEMS = [
    {"id": 1, "name": "Alpha", "detail": "First seeded item"},
    {"id": 2, "name": "Beta", "detail": "Second seeded item"},
]


@api.get("/api/items", response=list[ItemOut])
def list_items(request: HttpRequest) -> list[dict]:
    return ITEMS
