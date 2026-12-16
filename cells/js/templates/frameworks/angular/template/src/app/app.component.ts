import { Component, inject, type OnInit, signal } from '@angular/core';
import { type Item, ItemsService } from './items.service';

@Component({
  selector: 'app-root',
  standalone: true,
  template: `
    <h1>Items</h1>
    @if (error()) {
      <p role="alert">{{ error() }}</p>
    } @else if (items() === null) {
      <p>Loading…</p>
    } @else {
      <ul>
        @for (item of items(); track item.id) {
          <li>
            <strong>{{ item.name }}</strong> — {{ item.detail }}
          </li>
        }
      </ul>
    }
  `,
})
export class AppComponent implements OnInit {
  private readonly itemsService = inject(ItemsService);

  protected readonly items = signal<Item[] | null>(null);
  protected readonly error = signal<string | null>(null);

  ngOnInit(): void {
    this.itemsService.getItems().subscribe({
      next: (items) => {
        this.items.set(items);
      },
      error: () => {
        this.error.set('Failed to load items.');
      },
    });
  }
}
