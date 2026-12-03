<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from './Icon.svelte';

  const STORAGE_KEY = 'vfs-observatory-theme';
  let theme = $state<'dark' | 'light'>('dark');

  onMount(() => {
    try {
      const saved = localStorage.getItem(STORAGE_KEY);
      if (saved === 'light' || saved === 'dark') theme = saved;
    } catch {
      // Default dark is valid when storage is unavailable.
    }
  });

  function toggle(): void {
    const current = document.documentElement.dataset.theme === 'light' ? 'light' : 'dark';
    theme = current === 'dark' ? 'light' : 'dark';
    document.documentElement.dataset.theme = theme;
    try {
      localStorage.setItem(STORAGE_KEY, theme);
    } catch {
      // The visual state still changes for this session.
    }
  }
</script>

<button
  class="ds-icon-button theme-toggle"
  type="button"
  aria-label={theme === 'dark' ? 'Ativar tema claro' : 'Ativar tema escuro'}
  title={theme === 'dark' ? 'Tema claro' : 'Tema escuro'}
  data-testid="theme-toggle"
  onclick={toggle}
>
  <Icon name={theme === 'dark' ? 'sun' : 'moon'} size={18} />
</button>

<style>
  .theme-toggle {
    border-color: var(--ds-color-border);
  }
</style>
