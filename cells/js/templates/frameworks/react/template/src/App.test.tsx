import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import App from './App';

const ITEMS = [
  { id: 1, name: 'Alpha', detail: 'First seeded item' },
  { id: 2, name: 'Beta', detail: 'Second seeded item' },
];

function stubFetchOk() {
  const fetchMock = vi.fn(async () => ({
    ok: true,
    status: 200,
    json: async () => ITEMS,
  }));
  vi.stubGlobal('fetch', fetchMock);
  return fetchMock;
}

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

describe('App', () => {
  it('shows the loading state, then renders the fetched items', async () => {
    const fetchMock = stubFetchOk();

    render(<App />);

    expect(screen.getByText(/loading items/i)).toBeTruthy();
    expect(await screen.findByText('Alpha')).toBeTruthy();
    expect(await screen.findByText('Beta')).toBeTruthy();
    expect(screen.getByText(/second seeded item/i)).toBeTruthy();
    expect(screen.queryByText(/loading items/i)).toBeNull();
    expect(fetchMock).toHaveBeenCalledWith(
      '/api/items',
      expect.objectContaining({ signal: expect.any(AbortSignal) }),
    );
  });

  it('renders an error line when the fetch fails', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn(async () => ({
        ok: false,
        status: 500,
        json: async () => ({}),
      })),
    );

    render(<App />);

    const alert = await screen.findByRole('alert');
    expect(alert.textContent).toContain('500');
  });
});
