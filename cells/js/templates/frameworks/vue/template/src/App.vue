<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { fetchItems, type Item } from './api';

const items = ref<Item[]>([]);
const error = ref<string | null>(null);

onMounted(async () => {
  try {
    items.value = await fetchItems();
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err);
  }
});
</script>

<template>
  <main>
    <h1>Items</h1>
    <p v-if="error" role="alert">{{ error }}</p>
    <ul v-else>
      <li v-for="item in items" :key="item.id">
        <strong>{{ item.name }}</strong> — {{ item.detail }}
      </li>
    </ul>
  </main>
</template>
