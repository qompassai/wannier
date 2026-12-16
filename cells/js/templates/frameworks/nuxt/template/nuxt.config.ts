// Nuxt configuration for the items browser.
// https://nuxt.com/docs/api/configuration/nuxt-config
export default defineNuxtConfig({
  compatibilityDate: '2026-12-15',
  devtools: { enabled: false },
  nitro: {
    devProxy: {
      '/api': {
        target: 'http://127.0.0.1:8000',
        changeOrigin: true,
      },
    },
  },
  runtimeConfig: {
    apiBase: 'http://127.0.0.1:8000',
  },
});
