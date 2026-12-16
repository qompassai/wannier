import { fetchItems, type Item } from '#lib/server/api';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ fetch }) => {
  try {
    const items: Item[] = await fetchItems(fetch);
    return { items, error: null as string | null };
  } catch (err) {
    return {
      items: [] as Item[],
      error: err instanceof Error ? err.message : 'Failed to load items',
    };
  }
};
