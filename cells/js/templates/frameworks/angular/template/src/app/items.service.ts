import { HttpClient } from '@angular/common/http';
import { Injectable, inject } from '@angular/core';
import { map, type Observable } from 'rxjs';

export interface Item {
  id: number;
  name: string;
  detail: string;
}

/**
 * Validate and map an unknown payload to the Item[] contract.
 * Throws on any shape violation so a malformed API response fails
 * loudly instead of rendering garbage.
 */
export function mapItems(raw: unknown): Item[] {
  if (!Array.isArray(raw)) {
    throw new Error('GET /api/items: expected a JSON array');
  }
  return raw.map((entry: unknown, index: number): Item => {
    if (typeof entry !== 'object' || entry === null) {
      throw new Error(`GET /api/items: item ${index} is not an object`);
    }
    const { id, name, detail } = entry as Record<string, unknown>;
    if (
      typeof id !== 'number' ||
      typeof name !== 'string' ||
      typeof detail !== 'string'
    ) {
      throw new Error(
        `GET /api/items: item ${index} does not match {id, name, detail}`,
      );
    }
    return { id, name, detail };
  });
}

@Injectable({ providedIn: 'root' })
export class ItemsService {
  private readonly http = inject(HttpClient);

  getItems(): Observable<Item[]> {
    return this.http
      .get<unknown>('/api/items')
      .pipe(map((raw) => mapItems(raw)));
  }
}
