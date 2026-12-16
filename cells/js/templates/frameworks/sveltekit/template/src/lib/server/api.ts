import { API_BASE } from '$app/env/private';

export interface Item {
  id: number;
  name: string;
  detail: string;
}

export async function fetchItems(
  fetchFn: typeof fetch = fetch,
): Promise<Item[]> {
  const response = await fetchFn(`${API_BASE}/api/items`);
  if (!response.ok) {
    throw new Error(`GET /api/items failed: ${response.status}`);
  }
  return (await response.json()) as Item[];
}
