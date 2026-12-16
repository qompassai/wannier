import { createHash } from 'node:crypto';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { JSDOM } from 'jsdom';
import { describe, expect, it } from 'vitest';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const read = (rel) => readFileSync(join(root, rel), 'utf8');
const sha256 = (rel) =>
  createHash('sha256')
    .update(readFileSync(join(root, rel)))
    .digest('hex');

const indexHtml = read('index.html');
const mainPy = read('main.py');
const configToml = read('pyscript.toml');

// The vendored-artefact record of record is docs/FRAMEWORK-CHOICE.md
// in the cell; these constants mirror it and the coordinator's gate
// greps all three places for the same values.
const CORE_JS_SHA256 = 'e3c6992c6625630423d8e720ebba6cfe1d2ad7a9e4be7224a1e4a3c52edc8d07';
const CORE_CSS_SHA256 = '4a3d70ab34376a646ccfc1216cd79b9c31e80bc3816e2496d2d4d0136e811165';
const PYODIDE_URL = 'https://cdn.jsdelivr.net/pyodide/v314.0.2/full/pyodide.mjs';

describe('pyscript items browser wiring', () => {
  it('loads the vendored core as a module script plus its stylesheet', () => {
    const dom = new JSDOM(indexHtml);
    const doc = dom.window.document;
    const script = doc.querySelector('script[type="module"][src="assets/pyscript/core.js"]');
    expect(script).not.toBeNull();
    const css = doc.querySelector('link[rel="stylesheet"][href="assets/pyscript/core.css"]');
    expect(css).not.toBeNull();
    expect(existsSync(join(root, 'assets', 'pyscript', 'core.js'))).toBe(true);
    expect(existsSync(join(root, 'assets', 'pyscript', 'core.css'))).toBe(true);
  });

  it('vendors the exact @pyscript/core 0.7.31 dist artefacts', () => {
    expect(sha256('assets/pyscript/core.js')).toBe(CORE_JS_SHA256);
    expect(sha256('assets/pyscript/core.css')).toBe(CORE_CSS_SHA256);
  });

  it('wires the py script tag to the shipped main.py and pyscript.toml', () => {
    const dom = new JSDOM(indexHtml);
    const py = dom.window.document.querySelector('script[type="py"]');
    expect(py).not.toBeNull();
    expect(py.getAttribute('src')).toBe('./main.py');
    expect(py.getAttribute('config')).toBe('./pyscript.toml');
    expect(existsSync(join(root, 'main.py'))).toBe(true);
    expect(existsSync(join(root, 'pyscript.toml'))).toBe(true);
  });

  it('pins the interpreter URL in pyscript.toml to Pyodide 314.0.2', () => {
    const match = configToml.match(/^interpreter\s*=\s*"([^"]+)"/m);
    expect(match).not.toBeNull();
    expect(match[1]).toBe(PYODIDE_URL);
    expect(match[1]).toContain('v314.0.2');
    expect(configToml).toMatch(/^packages\s*=\s*\[\s*\]/m);
  });

  it('ships a main.py that fetches /api/items and wires the refresh button', () => {
    expect(mainPy).toContain('fetch("/api/items")');
    expect(mainPy).toContain('items_from_payload');
    expect(mainPy).toContain('@when("click", "#refresh")');
    const dom = new JSDOM(indexHtml);
    const button = dom.window.document.querySelector('#refresh');
    expect(button).not.toBeNull();
    expect(button.tagName).toBe('BUTTON');
    expect(dom.window.document.querySelector('#items')).not.toBeNull();
  });
});
