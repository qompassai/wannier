import { describe, expect, it } from 'vitest';
import { parseItems } from '../app/utils/items';

describe('parseItems', () => {
  it('maps a well-formed payload to Item records, dropping extra fields', () => {
    const payload = [
      { id: 1, name: 'Alpha', detail: 'First item', extra: true },
      { id: 2, name: 'Beta', detail: 'Second item' },
    ];
    expect(parseItems(payload)).toEqual([
      { id: 1, name: 'Alpha', detail: 'First item' },
      { id: 2, name: 'Beta', detail: 'Second item' },
    ]);
  });

  it('drops malformed entries instead of passing them through', () => {
    const payload = [
      { id: 1, name: 'Alpha', detail: 'First item' },
      { id: '2', name: 'Beta', detail: 'Second item' },
      { name: 'No id', detail: 'Missing id' },
      null,
      'junk',
    ];
    expect(parseItems(payload)).toEqual([
      { id: 1, name: 'Alpha', detail: 'First item' },
    ]);
  });

  it('returns an empty list for a non-array payload', () => {
    expect(parseItems(null)).toEqual([]);
    expect(parseItems({ items: [] })).toEqual([]);
    expect(parseItems('items')).toEqual([]);
  });
});
