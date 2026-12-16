import { provideHttpClient } from '@angular/common/http';
import {
  HttpTestingController,
  provideHttpClientTesting,
} from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { firstValueFrom } from 'rxjs';
import { type Item, ItemsService, mapItems } from './items.service';

describe('ItemsService', () => {
  let service: ItemsService;
  let httpMock: HttpTestingController;

  beforeEach(() => {
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), provideHttpClientTesting()],
    });
    service = TestBed.inject(ItemsService);
    httpMock = TestBed.inject(HttpTestingController);
  });

  afterEach(() => {
    httpMock.verify();
  });

  it('GETs /api/items and maps the payload to Item[]', async () => {
    const resultPromise = firstValueFrom(service.getItems());
    const req = httpMock.expectOne('/api/items');
    expect(req.request.method).toBe('GET');
    req.flush([
      { id: 1, name: 'Alpha', detail: 'First item' },
      { id: 2, name: 'Beta', detail: 'Second item' },
    ]);
    const items: Item[] = await resultPromise;
    expect(items).toEqual([
      { id: 1, name: 'Alpha', detail: 'First item' },
      { id: 2, name: 'Beta', detail: 'Second item' },
    ]);
  });

  it('rejects a malformed payload instead of passing it through', async () => {
    const resultPromise = firstValueFrom(service.getItems());
    const assertion = expect(resultPromise).rejects.toThrow('does not match');
    const req = httpMock.expectOne('/api/items');
    req.flush([{ id: 'one', name: 'Alpha', detail: 'First item' }]);
    await assertion;
  });
});

describe('mapItems', () => {
  it('throws on a non-array payload', () => {
    expect(() => mapItems({ id: 1 })).toThrow('expected a JSON array');
  });
});
