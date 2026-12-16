<script lang="ts">
  import { fetchItems, type Item } from './api';

  let items = $state<Item[]>([]);
  let error = $state<string | null>(null);

  $effect(() => {
    let cancelled = false;
    fetchItems()
      .then((result) => {
        if (!cancelled) {
          items = result;
        }
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          error = err instanceof Error ? err.message : String(err);
        }
      });
    return () => {
      cancelled = true;
    };
  });
</script>

<main>
  <h1>Items</h1>
  {#if error}
    <p role="alert">{error}</p>
  {:else}
    <ul>
      {#each items as item (item.id)}
        <li><strong>{item.name}</strong> — {item.detail}</li>
      {/each}
    </ul>
  {/if}
</main>
