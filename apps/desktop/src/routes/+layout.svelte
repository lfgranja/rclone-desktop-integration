<script lang="ts">
  import { onMount } from 'svelte';
  import '../lib/styles/tokens.css';
  import '../lib/styles/base.css';
  import '../lib/styles/components.css';

  let { children } = $props();

  const STORAGE_KEY = 'vfs-observatory-theme';

  onMount(() => {
    try {
      const saved = localStorage.getItem(STORAGE_KEY);
      if (saved === 'light' || saved === 'dark') {
        document.documentElement.dataset.theme = saved;
      }
    } catch {
      // Storage can be unavailable in hardened webviews; dark remains the default.
    }
  });
</script>

{@render children()}
