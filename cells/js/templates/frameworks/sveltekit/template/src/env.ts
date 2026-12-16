import { defineEnvVars } from '@sveltejs/kit/env';

export const variables = defineEnvVars({
  API_BASE: {
    description: 'Base URL of the Python API tier, called server-side only.',
    schema: (value: string | undefined) => value ?? 'http://127.0.0.1:8000',
  },
});
