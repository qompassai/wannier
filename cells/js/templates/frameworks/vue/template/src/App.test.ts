import { mount } from '@vue/test-utils';
import { afterEach, describe, expect, it, vi } from 'vitest';
import App from './App.vue';

const payload = [
  { id: 1, name: 'Alpha', detail: 'First item' },
  { id: 2, name: 'Beta', detail: 'Second item' },
];

describe('App', () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('renders the items returned by GET /api/items', async () => {
    const fetchMock = vi.fn(async () => ({
      ok: true,
      status: 200,
      json: async () => payload,
    }));
    vi.stubGlobal('fetch', fetchMock);

    const wrapper = mount(App);
    await vi.waitFor(() => {
      expect(wrapper.findAll('li')).toHaveLength(2);
    });

    expect(fetchMock).toHaveBeenCalledWith('/api/items');
    expect(wrapper.text()).toContain('Alpha');
    expect(wrapper.text()).toContain('Second item');
  });

  it('shows an alert when the fetch fails', async () => {
    const fetchMock = vi.fn(async () => ({
      ok: false,
      status: 500,
      json: async () => [],
    }));
    vi.stubGlobal('fetch', fetchMock);

    const wrapper = mount(App);
    await vi.waitFor(() => {
      expect(wrapper.find('[role="alert"]').exists()).toBe(true);
    });

    expect(wrapper.find('[role="alert"]').text()).toContain('500');
  });
});
