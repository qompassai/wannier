import { cleanup, render, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import App from './App.svelte';

const payload = [
  { id: 1, name: 'Alpha', detail: 'First item' },
  { id: 2, name: 'Beta', detail: 'Second item' },
];

describe('App', () => {
  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
  });

  it('renders the items returned by GET /api/items', async () => {
    const fetchMock = vi.fn(async () => ({
      ok: true,
      status: 200,
      json: async () => payload,
    }));
    vi.stubGlobal('fetch', fetchMock);

    render(App);

    expect(await screen.findByText('Alpha')).toBeTruthy();
    expect(await screen.findByText('Beta')).toBeTruthy();
    expect(document.body.textContent).toContain('First item');
    expect(document.body.textContent).toContain('Second item');
    expect(fetchMock).toHaveBeenCalledWith('/api/items');
    expect(document.querySelectorAll('li')).toHaveLength(2);
  });

  it('shows an alert when the fetch fails', async () => {
    const fetchMock = vi.fn(async () => ({
      ok: false,
      status: 500,
      json: async () => [],
    }));
    vi.stubGlobal('fetch', fetchMock);

    render(App);

    const alert = await screen.findByRole('alert');
    expect(alert.textContent).toContain('500');
  });
});
