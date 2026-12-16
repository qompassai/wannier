import type { Item } from '../../types/items';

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

export function parseItems(payload: unknown): Item[] {
  if (!Array.isArray(payload)) {
    return [];
  }
  return payload
    .filter(isItem)
    .map((item) => ({ id: item.id, name: item.name, detail: item.detail }));
}
