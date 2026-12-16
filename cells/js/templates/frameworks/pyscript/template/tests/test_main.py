"""CPython-side unit tests for main.py's pure payload mapping.

main.py runs in the browser under PyScript, but its payload mapping
(``items_from_payload``) is pure Python. This battery imports the
module under plain CPython with the ``pyscript`` module stubbed out
(main.py also guards the import itself), and exercises the mapping
against the exact payload shape pairing/server.py serves. It also
parses pyscript.toml with tomllib and checks the interpreter pin.

Run: python3 -m unittest discover -s tests -v
"""

from __future__ import annotations

import importlib.util
import sys
import tomllib
import types
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def load_main() -> types.ModuleType:
    """Import main.py with a stubbed pyscript module."""
    stub = types.ModuleType("pyscript")
    stub.document = None  # type: ignore[attr-defined]
    stub.fetch = None  # type: ignore[attr-defined]
    stub.when = lambda *a, **k: (lambda f: f)  # type: ignore[attr-defined]
    sys.modules.setdefault("pyscript", stub)
    spec = importlib.util.spec_from_file_location("items_main", ROOT / "main.py")
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class ItemsFromPayloadTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.main = load_main()

    def test_maps_the_servers_payload(self) -> None:
        payload = [
            {"name": "Alpha widget", "stock": "in stock"},
            {"name": "Beta gadget", "stock": "low stock"},
        ]
        self.assertEqual(self.main.items_from_payload(payload), payload)

    def test_empty_list_maps_to_no_rows(self) -> None:
        self.assertEqual(self.main.items_from_payload([]), [])

    def test_rejects_a_non_list_payload(self) -> None:
        with self.assertRaises(ValueError):
            self.main.items_from_payload({"name": "Alpha widget"})

    def test_rejects_a_non_object_entry(self) -> None:
        with self.assertRaises(ValueError):
            self.main.items_from_payload(["Alpha widget"])

    def test_rejects_missing_or_typed_wrong_fields(self) -> None:
        with self.assertRaises(ValueError):
            self.main.items_from_payload([{"name": "Alpha widget"}])
        with self.assertRaises(ValueError):
            self.main.items_from_payload([{"name": "Alpha widget", "stock": 3}])


class PyscriptTomlTests(unittest.TestCase):
    def test_interpreter_pin_and_empty_packages(self) -> None:
        with (ROOT / "pyscript.toml").open("rb") as fh:
            config = tomllib.load(fh)
        self.assertEqual(
            config["interpreter"],
            "https://cdn.jsdelivr.net/pyodide/v314.0.2/full/pyodide.mjs",
        )
        self.assertEqual(config["packages"], [])


if __name__ == "__main__":
    unittest.main()
