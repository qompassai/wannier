export interface Item {
  id: number;
  name: string;
  detail: string;
}

export async function fetchItems(): Promise<Item[]> {
  const response = await fetch('/api/items');
  if (!response.ok) {
    throw new Error(`GET /api/items failed: ${response.status}`);
  }
  return (await response.json()) as Item[];
}
