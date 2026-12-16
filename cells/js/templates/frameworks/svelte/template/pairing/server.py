# Sketch — the Python pairing for the Svelte items browser.
#
# Documentation-grade code, not a second app: it exists to state
# the contract the frontend's typed client (src/api.ts) consumes.
# FastAPI is the sketch's framework (see docs/PAIRING.md in the
# cell that rendered this project).
#
# Run:  uvicorn pairing.server:app --host 127.0.0.1 --port 8000
#   or: python3 pairing/server.py
# Dev:  the Vite dev server proxies /api -> http://127.0.0.1:8000,
#       so no CORS configuration is needed in dev.

from fastapi import FastAPI

app = FastAPI()

ITEMS = [
    {"id": 1, "name": "Alpha", "detail": "First item"},
    {"id": 2, "name": "Beta", "detail": "Second item"},
]


@app.get("/api/items")
def items():
    # Contract: 200 application/json, a JSON array of
    # {"id": number, "name": string, "detail": string}.
    return ITEMS


if __name__ == "__main__":
    import uvicorn

    uvicorn.run(app, host="127.0.0.1", port=8000)
