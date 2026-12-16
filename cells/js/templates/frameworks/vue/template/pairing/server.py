# Sketch — the Python pairing for the Vue items browser.
#
# Documentation-grade code, not a second app: it exists to state
# the contract the frontend's typed client (src/api.ts) consumes.
# Flask is Vue's most prevalent Python pairing (Phase 1 tracker).
#
# Run:  flask --app pairing/server run --port 8000
#   or: python3 pairing/server.py
# Dev:  the Vite dev server proxies /api -> http://127.0.0.1:8000,
#       so no CORS configuration is needed (see docs/PAIRING.md in
#       the cell that rendered this project).

from flask import Flask, jsonify

app = Flask(__name__)

ITEMS = [
    {"id": 1, "name": "Alpha", "detail": "First item"},
    {"id": 2, "name": "Beta", "detail": "Second item"},
]


@app.get("/api/items")
def items():
    # Contract: 200 application/json, a JSON array of
    # {"id": number, "name": string, "detail": string}.
    return jsonify(ITEMS)


if __name__ == "__main__":
    app.run(host="127.0.0.1", port=8000)
