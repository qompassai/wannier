import { fetchItems } from '../src/lib/api';

export const dynamic = 'force-dynamic';

export default async function HomePage() {
  const items = await fetchItems();
  return (
    <main>
      <h1>Items</h1>
      <ul>
        {items.map((item) => (
          <li key={item.id}>
            <strong>{item.name}</strong> — {item.detail}
          </li>
        ))}
      </ul>
    </main>
  );
}
