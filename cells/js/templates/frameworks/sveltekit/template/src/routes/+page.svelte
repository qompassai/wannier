<script lang="ts">
import type { PageProps } from './$types';

// biome-ignore lint/correctness/noUnusedVariables: data is consumed by the template markup, which Biome cannot see
let { data }: PageProps = $props();
</script>

<h1>Items</h1>

{#if data.error}
  <p role="alert">{data.error}</p>
{:else}
  <ul>
    {#each data.items as item (item.id)}
      <li><strong>{item.name}</strong> — {item.detail}</li>
    {/each}
  </ul>
{/if}
