# Sketch — the Python pairing for the Nuxt items browser.
#
# Documentation-grade code, not a second app: it exists to state
# the contract the frontend consumes (app/pages/index.vue fetches
# it and validates the payload with parseItems in
# app/utils/items.ts). Flask is the Python pairing of record for
# the estate's Vue-family cells (Phase 1 tracker).
#
# Run:  flask --app pairing/server run --port 8000
#   or: python3 pairing/server.py
# Dev:  Nitro's dev proxy forwards /api -> http://127.0.0.1:8000,
#       so no CORS configuration is needed (see docs/PAIRING.md
#       in the cell that rendered this project). In production
#       the Nitro server reaches this tier server-to-server via
#       runtimeConfig.apiBase (NUXT_API_BASE).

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
