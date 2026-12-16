export interface Item {
  id: number;
  name: string;
  detail: string;
}

const DEFAULT_API_BASE = 'http://127.0.0.1:8000';

export function apiBase(): string {
  return process.env.API_BASE ?? DEFAULT_API_BASE;
}

function isItem(value: unknown): value is Item {
  if (typeof value !== 'object' || value === null) {
    return false;
  }
  const candidate = value as Record<string, unknown>;
  return (
    typeof candidate.id === 'number' &&
    typeof candidate.name === 'string' &&
    typeof candidate.detail === 'string'
  );
}

export async function fetchItems(
  fetchFn: typeof fetch = fetch,
): Promise<Item[]> {
  const response = await fetchFn(`${apiBase()}/api/items`, {
    cache: 'no-store',
  });
  if (!response.ok) {
    throw new Error(`GET /api/items failed with status ${response.status}`);
  }
  const data: unknown = await response.json();
  if (!Array.isArray(data) || !data.every(isItem)) {
    throw new Error('GET /api/items returned an unexpected payload shape');
  }
  return data;
}
