<script setup lang="ts">
import type { Item } from '../../types/items';
import { parseItems } from '../utils/items';

const config = useRuntimeConfig();
const { data, error } = await useFetch<unknown>('/api/items', {
  baseURL: config.apiBase,
});
const items = computed<Item[]>(() => parseItems(data.value));
</script>

<template>
  <main>
    <h1>Items</h1>
    <p v-if="error" role="alert">Failed to load items.</p>
    <ul v-else>
      <li v-for="item in items" :key="item.id">
        <strong>{{ item.name }}</strong> — {{ item.detail }}
      </li>
    </ul>
  </main>
</template>
