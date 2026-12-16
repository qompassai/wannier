import { readFileSync } from 'node:fs';
import { JSDOM } from 'jsdom';
import { beforeAll, describe, expect, it } from 'vitest';

const html = readFileSync(new URL('../index.html', import.meta.url), 'utf8');
const alpineSource = readFileSync(
  new URL('../assets/alpine.min.js', import.meta.url),
  'utf8',
);

let dom;
let doc;

function tick(ms = 300) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

beforeAll(async () => {
  dom = new JSDOM(html, {
    url: 'http://localhost/',
    runScripts: 'outside-only',
    pretendToBeVisual: true,
  });
  doc = dom.window.document;
  // The page loads Alpine with `defer`; under jsdom we evaluate the
  // same vendored artefact into the window ourselves, before
  // DOMContentLoaded fires, so Alpine's own auto-start runs it -
  // exactly the browser path. If the document was already loaded,
  // start it explicitly.
  dom.window.eval(alpineSource);
  await tick();
  const panel = doc.querySelector('.dropdown-panel');
  if (panel && panel.style.display !== 'none') {
    dom.window.Alpine.start();
    await tick();
  }
});

describe('vendored Alpine over the server-rendered page', () => {
  it('toggles the dropdown panel when the button is clicked', async () => {
    const button = doc.querySelector('.dropdown-button');
    const panel = doc.querySelector('.dropdown-panel');
    expect(button).not.toBeNull();
    expect(panel).not.toBeNull();
    expect(panel.style.display).toBe('none');
    button.click();
    await tick();
    expect(panel.style.display).not.toBe('none');
    button.click();
    await tick();
    expect(panel.style.display).toBe('none');
  });

  it('hides rows that do not match the filter query', async () => {
    const input = doc.querySelector('.filter-input');
    const rows = [...doc.querySelectorAll('.item-row')];
    expect(input).not.toBeNull();
    expect(rows).toHaveLength(4);
    for (const row of rows) {
      expect(row.style.display).not.toBe('none');
    }
    input.value = 'river';
    input.dispatchEvent(new dom.window.Event('input', { bubbles: true }));
    await tick();
    const visible = rows.filter((row) => row.style.display !== 'none');
    const hidden = rows.filter((row) => row.style.display === 'none');
    expect(visible.map((row) => row.dataset.name)).toEqual([
      'River Guide',
      'River Permit',
    ]);
    expect(hidden.map((row) => row.dataset.name)).toEqual([
      'Trail Map',
      'Summit Pass',
    ]);
  });
});
