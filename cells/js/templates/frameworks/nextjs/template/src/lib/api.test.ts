import { describe, expect, it, vi } from 'vitest';
import { fetchItems } from './api';

const ITEMS = [
  { id: 1, name: 'Alpha', detail: 'First seeded item' },
  { id: 2, name: 'Beta', detail: 'Second seeded item' },
];

describe('fetchItems', () => {
  it('maps the payload and calls the API base with no-store', async () => {
    const fetchMock = vi.fn(async () => ({
      ok: true,
      status: 200,
      json: async () => ITEMS,
    }));

    const items = await fetchItems(fetchMock as unknown as typeof fetch);

    expect(items).toEqual(ITEMS);
    expect(items[0]?.name).toBe('Alpha');
    expect(fetchMock).toHaveBeenCalledWith('http://127.0.0.1:8000/api/items', {
      cache: 'no-store',
    });
  });

  it('throws on a non-OK response', async () => {
    const fetchMock = vi.fn(async () => ({
      ok: false,
      status: 500,
      json: async () => ({}),
    }));

    await expect(
      fetchItems(fetchMock as unknown as typeof fetch),
    ).rejects.toThrow('500');
  });

  it('throws on a malformed payload', async () => {
    const fetchMock = vi.fn(async () => ({
      ok: true,
      status: 200,
      json: async () => [{ id: 'one', name: 'Alpha' }],
    }));

    await expect(
      fetchItems(fetchMock as unknown as typeof fetch),
    ).rejects.toThrow('unexpected payload shape');
  });
});
