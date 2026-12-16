# SKETCH — documentation-grade Django pairing for the htmx cell.
#
# This is not a runnable project by itself: it is the Python half of
# the contract in docs/PAIRING.md, written in the django-htmx pattern
# (https://django-htmx.readthedocs.io/). The integration points it
# names are django-htmx's middleware and template tags:
#
#   * settings: "django_htmx.middleware.HtmxMiddleware" in MIDDLEWARE
#     gives every request a `request.htmx` object (None for a plain
#     browser request, an HtmxDetails for an htmx request).
#   * templates: {% load django_htmx %} provides {% django_htmx_script %}
#     and the `hx_headers`/`hx_trigger` helpers; this sketch instead
#     ships htmx as the vendored static asset assets/htmx.min.js, so
#     the full page references it with {% static %}.
#
# Templates named below are this cell's payload: index.html is the
# full page, partials/items.html is the fragment.

from django.http import HttpRequest, HttpResponse
from django.shortcuts import render
from django.views.decorators.http import require_GET

ITEMS = [
    {"name": "Alpha widget", "stock": "in stock"},
    {"name": "Beta gadget", "stock": "low stock"},
    {"name": "Gamma sprocket", "stock": "in stock"},
]


@require_GET
def index(request: HttpRequest) -> HttpResponse:
    """GET / — the full page, always."""
    return render(request, "index.html", {"items": ITEMS})


@require_GET
def items(request: HttpRequest) -> HttpResponse:
    """GET /items/ — fragment for htmx, full page for a plain request.

    `request.htmx` is set by django-htmx's HtmxMiddleware; it is the
    typed form of checking the `HX-Request: true` header by hand.
    """
    if getattr(request, "htmx", None):
        return render(request, "partials/items.html", {"items": ITEMS})
    return render(request, "index.html", {"items": ITEMS})
