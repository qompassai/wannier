import { describe, expect, it, vi } from 'vitest';
import { load } from '../routes/+page.server';
import { fetchItems, type Item } from './server/api';

const payload: Item[] = [
  { id: 1, name: 'Alpha', detail: 'First item' },
  { id: 2, name: 'Beta', detail: 'Second item' },
];

function mockFetch(ok: boolean, status: number, body: unknown) {
  return vi.fn(async () => ({
    ok,
    status,
    json: async () => body,
  })) as unknown as typeof fetch;
}

describe('fetchItems', () => {
  it('requests {API_BASE}/api/items and returns the mapped items', async () => {
    const fetchMock = mockFetch(true, 200, payload);

    const items = await fetchItems(fetchMock);

    expect(fetchMock).toHaveBeenCalledWith('http://127.0.0.1:8000/api/items');
    expect(items).toEqual(payload);
  });

  it('throws on a non-2xx response', async () => {
    const fetchMock = mockFetch(false, 500, []);

    await expect(fetchItems(fetchMock)).rejects.toThrow('500');
  });
});

describe('load', () => {
  it('returns the fetched items as page data', async () => {
    const fetchMock = mockFetch(true, 200, payload);

    const result = (await load({
      fetch: fetchMock,
    } as unknown as Parameters<typeof load>[0])) as {
      items: Item[];
      error: string | null;
    };

    expect(result.items).toEqual(payload);
    expect(result.error).toBeNull();
  });

  it('returns the error path when the fetch fails', async () => {
    const fetchMock = mockFetch(false, 500, []);

    const result = (await load({
      fetch: fetchMock,
    } as unknown as Parameters<typeof load>[0])) as {
      items: Item[];
      error: string | null;
    };

    expect(result.items).toEqual([]);
    expect(result.error).toContain('500');
  });
});
