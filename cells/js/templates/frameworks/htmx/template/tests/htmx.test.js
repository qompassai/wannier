import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { JSDOM } from 'jsdom';
import { describe, expect, it } from 'vitest';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const indexHtml = readFileSync(join(root, 'index.html'), 'utf8');
const fragmentHtml = readFileSync(join(root, 'partials', 'items.html'), 'utf8');
const htmxSource = readFileSync(join(root, 'assets', 'htmx.min.js'), 'utf8');

function sleep(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

// A minimal XMLHttpRequest stub: htmx 2 issues requests through XHR.
// It records every opened request and answers with the items fragment.
class StubXHR {
  static instances = [];

  constructor() {
    this.upload = { addEventListener() {}, removeEventListener() {} };
    this.listeners = new Map();
    this.headers = {};
    this.readyState = 0;
    this.status = 0;
    this.responseText = '';
    StubXHR.instances.push(this);
  }

  open(method, url) {
    this.method = method;
    this.url = url;
  }

  setRequestHeader(name, value) {
    this.headers[name] = value;
  }

  getResponseHeader(name) {
    return name.toLowerCase() === 'content-type' ? 'text/html' : null;
  }

  getAllResponseHeaders() {
    return 'content-type: text/html\r\n';
  }

  overrideMimeType() {}

  addEventListener(type, fn) {
    if (!this.listeners.has(type)) this.listeners.set(type, []);
    this.listeners.get(type).push(fn);
  }

  removeEventListener() {}

  emit(type) {
    const event = { type, lengthComputable: false, loaded: 0, total: 0 };
    for (const fn of this.listeners.get(type) ?? []) fn.call(this, event);
    const handler = this[`on${type}`];
    if (typeof handler === 'function') handler.call(this, event);
  }

  send() {
    setTimeout(() => {
      this.readyState = 4;
      this.status = 200;
      this.responseText = fragmentHtml;
      this.response = fragmentHtml;
      this.emit('readystatechange');
      this.emit('load');
      this.emit('loadend');
    }, 0);
  }
}

describe('htmx items browser wiring', () => {
  it('wires the load trigger and the reload button to /items/', () => {
    const dom = new JSDOM(indexHtml);
    const doc = dom.window.document;
    const region = doc.querySelector('#items');
    expect(region).not.toBeNull();
    expect(region.getAttribute('hx-get')).toBe('/items/');
    expect(region.getAttribute('hx-trigger')).toBe('load');
    expect(region.getAttribute('hx-swap')).toBe('innerHTML');
    const button = doc.querySelector('button');
    expect(button.getAttribute('hx-get')).toBe('/items/');
    expect(button.getAttribute('hx-target')).toBe('#items');
    expect(button.getAttribute('hx-swap')).toBe('innerHTML');
    const script = doc.querySelector('script[src="assets/htmx.min.js"]');
    expect(script).not.toBeNull();
  });

  it('ships partials/items.html as a fragment, not a page', () => {
    const dom = new JSDOM(fragmentHtml);
    expect(dom.window.document.querySelector('html')).not.toBeNull();
    expect(fragmentHtml.toLowerCase()).not.toContain('<html');
    expect(dom.window.document.querySelector('ul.items')).not.toBeNull();
  });

  it('vendors htmx 2.0.11', () => {
    expect(htmxSource).toContain('version:"2.0.11"');
  });

  it('issues the /items/ request on click and swaps the fragment into #items', async () => {
    StubXHR.instances = [];
    const dom = new JSDOM(indexHtml, {
      runScripts: 'dangerously',
      url: 'http://localhost/',
    });
    dom.window.XMLHttpRequest = StubXHR;
    const script = dom.window.document.createElement('script');
    script.textContent = htmxSource;
    dom.window.document.body.appendChild(script);
    expect(dom.window.htmx.version).toBe('2.0.11');
    dom.window.htmx.process(dom.window.document.body);
    await sleep(150);
    const afterLoad = StubXHR.instances.length;
    expect(afterLoad).toBeGreaterThan(0);
    expect(StubXHR.instances[0].url).toContain('/items/');
    dom.window.document.querySelector('button').click();
    await sleep(200);
    expect(StubXHR.instances.length).toBeGreaterThan(afterLoad);
    const last = StubXHR.instances[StubXHR.instances.length - 1];
    expect(last.method).toBe('GET');
    expect(last.url).toContain('/items/');
    const region = dom.window.document.querySelector('#items');
    expect(region.innerHTML).toContain('Alpha widget');
    expect(region.querySelector('ul.items')).not.toBeNull();
  });
});
