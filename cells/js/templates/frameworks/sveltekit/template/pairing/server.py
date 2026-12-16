# Sketch — the Python pairing for the SvelteKit items browser.
#
# Documentation-grade code, not a second app: it exists to state
# the contract the kit server's typed client (src/lib/api.ts)
# consumes. Plain Django (JsonResponse views + urls) — NOT DRF;
# the Angular cell owns the DRF sketch.
#
# Run:  python3 pairing/server.py   (needs django installed)
# Topology: this API binds loopback and is the system of
# record; only the SvelteKit server calls it, server-side, at
# API_BASE (default http://127.0.0.1:8000). Browsers never see
# it — they talk to the kit origin (see docs/PAIRING.md in the
# cell that rendered this project).

import django
from django.conf import settings
from django.http import JsonResponse
from django.urls import path

ITEMS = [
    {"id": 1, "name": "Alpha", "detail": "First item"},
    {"id": 2, "name": "Beta", "detail": "Second item"},
]


def items(request):
    # Contract: 200 application/json, a JSON array of
    # {"id": number, "name": string, "detail": string}.
    return JsonResponse(ITEMS, safe=False)


urlpatterns = [
    path("api/items", items),
]


if __name__ == "__main__":
    settings.configure(
        DEBUG=True,
        ROOT_URLCONF=__name__,
        ALLOWED_HOSTS=["127.0.0.1", "localhost"],
    )
    django.setup()
    from django.core.management import execute_from_command_line

    execute_from_command_line(["server.py", "runserver", "127.0.0.1:8000"])
