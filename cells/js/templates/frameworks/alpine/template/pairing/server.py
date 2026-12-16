"""Sketch - Django pairing for the Alpine.js template-bridge cell.

DOCUMENTATION-GRADE SKETCH, not a second app. It shows the Django
view + template that render the same page the cell ships statically
as template/index.html. Contract (docs/PAIRING.md): the server owns
data and first render; Alpine owns in-page behaviour only; no API
is introduced.
"""

from django.shortcuts import render

# The data lives server-side. The view passes it to the template;
# the template loops it - every row is in the HTML before any
# JavaScript runs.
ITEMS = [
    {"name": "Trail Map"},
    {"name": "Summit Pass"},
    {"name": "River Guide"},
    {"name": "River Permit"},
]


def index(request):
    return render(request, "index.html", {"items": ITEMS})


# The template (templates/index.html in a real project). It is the
# same markup as the cell's static index.html - same classes, same
# Alpine attributes - with the {% for %} loop below replacing the
# example's hand-written rows, one <li> per item, server-side:
#
#   <section id="items" x-data="{ query: '' }">
#     <label>
#       Filter items
#       <input type="search" class="filter-input" x-model="query"
#              placeholder="Type to filter" />
#     </label>
#     <ul class="item-list">
#       {% for item in items %}
#       <li class="item-row" data-name="{{ item.name }}"
#           x-show="query.trim() === '' || $el.dataset.name.toLowerCase().includes(query.toLowerCase())">
#         {{ item.name }}
#       </li>
#       {% endfor %}
#     </ul>
#   </section>
#
# The dropdown in index.html is rendered the same way: plain
# server-side markup carrying x-data="{ open: false }", an
# x-on:click toggle button, and an x-show panel. Alpine is loaded
# once, with defer, from the vendored static asset
# assets/alpine.min.js - no build step, no CDN.
TEMPLATE_NAME = "index.html"
