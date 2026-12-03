<script lang="ts">
  import type { PageData } from './$types';
  import App from '../App.svelte';

  let { data }: { data: PageData } = $props();
</script>

<App initialPaths={data.paths} />
