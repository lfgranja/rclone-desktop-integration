<script lang="ts">
  import {
    Activity,
    ArrowRight,
    Check,
    Clock,
    Cloud,
    CloudOff,
    Copy,
    ExternalLink,
    File,
    Filter,
    Info,
    Layers,
    LayoutGrid,
    Link,
    Moon,
    RefreshCw,
    RotateCcw,
    Server,
    Sparkles,
    Sun,
    TriangleAlert,
    Upload,
    X,
  } from 'lucide-svelte';

  interface Props {
    name: string;
    size?: number;
    label?: string;
    stroke?: number;
  }

  let { name, size = 18, label, stroke = 1.6 }: Props = $props();

  // lucide-svelte glyphs (24x24 stroke, currentColor) behind the same name
  // API every panel already uses. `unmanaged` has no faithful lucide
  // equivalent (window with header + sidebar divider) and keeps its
  // original custom path below. Unknown names fall back to `info`, as before.
  const LUCIDE: Record<string, typeof Info> = {
    check: Check,
    copy: Copy,
    upload: Upload,
    clock: Clock,
    layers: Layers,
    cloud: Cloud,
    'cloud-off': CloudOff,
    alert: TriangleAlert,
    info: Info,
    restart: RotateCcw,
    remote: Server,
    file: File,
    sun: Sun,
    moon: Moon,
    refresh: RefreshCw,
    'arrow-right': ArrowRight,
    filter: Filter,
    pulse: Activity,
    link: Link,
    external: ExternalLink,
    spark: Sparkles,
    grid: LayoutGrid,
    close: X,
  };

  const Current = $derived(LUCIDE[name] ?? Info);
</script>

{#if name === 'unmanaged'}
  <svg
    class="ds-icon"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width={stroke}
    stroke-linecap="round"
    stroke-linejoin="round"
    role={label ? 'img' : undefined}
    aria-label={label}
    aria-hidden={label ? undefined : 'true'}
  >
    <path d="M4 4h16v16H4zM4 9h16M9 4v16" />
  </svg>
{:else}
  <Current
    class="ds-icon"
    {size}
    strokeWidth={stroke}
    role={label ? 'img' : undefined}
    aria-label={label}
    aria-hidden={label ? undefined : 'true'}
  />
{/if}

<style>
  /* :global because the scoped hash only lands on the literal unmanaged
     <svg>; lucide components receive the class unhashed (ACR round 1). */
  :global(.ds-icon) {
    flex: none;
    overflow: visible;
  }
</style>
