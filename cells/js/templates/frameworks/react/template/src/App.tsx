import { useEffect, useState } from 'react';
import { fetchItems, type Item } from './api';

type LoadState =
  | { status: 'loading' }
  | { status: 'ready'; items: Item[] }
  | { status: 'error'; message: string };

export default function App() {
  const [state, setState] = useState<LoadState>({ status: 'loading' });

  useEffect(() => {
    const controller = new AbortController();
    fetchItems(controller.signal)
      .then((items) => {
        setState({ status: 'ready', items });
      })
      .catch((error: unknown) => {
        if (controller.signal.aborted) {
          return;
        }
        setState({
          status: 'error',
          message: error instanceof Error ? error.message : 'Unknown error',
        });
      });
    return () => {
      controller.abort();
    };
  }, []);

  return (
    <main>
      <h1>Items</h1>
      {state.status === 'loading' && <p>Loading items…</p>}
      {state.status === 'error' && (
        <p role="alert">Failed to load items: {state.message}</p>
      )}
      {state.status === 'ready' && (
        <ul>
          {state.items.map((item) => (
            <li key={item.id}>
              <strong>{item.name}</strong> — {item.detail}
            </li>
          ))}
        </ul>
      )}
    </main>
  );
}
