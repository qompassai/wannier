# SKETCH — documentation-grade Django pairing for the PyScript cell.
#
# This is not a runnable project by itself: it is the Python half of
# the contract in docs/PAIRING.md. The same language sits on both
# sides of the wire — Django/Python serves the data, PyScript/Python
# (in the browser, on Pyodide) renders it.
#
# Templates named below are this cell's payload: index.html is the
# page (served as a static template, unchanged), main.py and
# pyscript.toml are static files the page references.

from django.http import HttpRequest, HttpResponse, JsonResponse
from django.shortcuts import render
from django.views.decorators.http import require_GET

ITEMS = [
    {"name": "Alpha widget", "stock": "in stock"},
    {"name": "Beta gadget", "stock": "low stock"},
    {"name": "Gamma sprocket", "stock": "in stock"},
]


@require_GET
def index(request: HttpRequest) -> HttpResponse:
    """GET / — the full page, always (a static template)."""
    return render(request, "index.html")


@require_GET
def api_items(request: HttpRequest) -> JsonResponse:
    """GET /api/items — the JSON the browser-side Python consumes.

    Payload shape: a list of {"name": str, "stock": str} objects —
    exactly what main.py's items_from_payload validates and maps.
    """
    return JsonResponse(ITEMS, safe=False)
