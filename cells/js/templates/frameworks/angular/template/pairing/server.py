# Sketch — the Python pairing for the Angular items browser.
#
# Documentation-grade code, not a second app: it exists to state
# the contract the frontend's ItemsService
# (src/app/items.service.ts) consumes. Django REST framework is
# Angular's named Python pairing for this cell (Phase 1 tracker
# evidence: django-cors-headers is the standard companion package
# for the cross-origin variant of exactly this pairing).
#
# Run:  python3 pairing/server.py
#       (requires: django, djangorestframework)
# Dev:  ng serve proxies /api -> http://127.0.0.1:8000 via
#       proxy.conf.json, so no CORS configuration is needed
#       (see docs/PAIRING.md in the cell that rendered this
#       project).

import django
from django.conf import settings

settings.configure(
    DEBUG=True,
    ROOT_URLCONF=__name__,
    ALLOWED_HOSTS=["127.0.0.1", "localhost"],
    INSTALLED_APPS=[
        "django.contrib.contenttypes",
        "django.contrib.auth",
        "rest_framework",
    ],
    REST_FRAMEWORK={
        "DEFAULT_RENDERER_CLASSES": ["rest_framework.renderers.JSONRenderer"],
        "DEFAULT_AUTHENTICATION_CLASSES": [],
        "DEFAULT_PERMISSION_CLASSES": ["rest_framework.permissions.AllowAny"],
    },
)
django.setup()

from django.urls import path  # noqa: E402
from rest_framework.response import Response  # noqa: E402
from rest_framework.views import APIView  # noqa: E402

ITEMS = [
    {"id": 1, "name": "Alpha", "detail": "First item"},
    {"id": 2, "name": "Beta", "detail": "Second item"},
]


class ItemsView(APIView):
    # Viewset-free by design: one read-only endpoint, stated
    # plainly. Contract: 200 application/json, a JSON array of
    # {"id": number, "name": string, "detail": string}.
    def get(self, request):
        return Response(ITEMS)


urlpatterns = [
    path("api/items", ItemsView.as_view()),
]


if __name__ == "__main__":
    from django.core.management import execute_from_command_line

    execute_from_command_line(["server.py", "runserver", "127.0.0.1:8000"])
