<script lang="ts">
  interface Props {
    name: string;
    size?: number;
    label?: string;
    stroke?: number;
  }

  let { name, size = 18, label, stroke = 1.6 }: Props = $props();

  const PATHS: Record<string, string> = {
    check: "m5 12 4 4L19 6",
    upload: "M12 16V4m0 0 4 4m-4-4-4 4M5 20h14",
    clock: "M12 7v5l3 2M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0Z",
    layers: "m12 3 9 5-9 5-9-5 9-5Zm-9 9 9 5 9-5M3 16l9 5 9-5",
    cloud: "M7 18a4 4 0 0 1-.6-7.96A6 6 0 0 1 18 10a4 4 0 0 1 0 8H7Z",
    "cloud-off": "m3 3 18 18M10.7 5.1A6 6 0 0 1 18 10a4 4 0 0 1 1.5 7.7M7 18a4 4 0 0 1-.6-7.96",
    alert: "M12 9v4m0 4h.01M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0Z",
    info: "M12 11v5m0-8h.01M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0Z",
    restart: "M3 12a9 9 0 1 0 3-6.7M3 4v5h5",
    unmanaged: "M4 4h16v16H4zM4 9h16M9 4v16",
    remote: "M4 6h16M4 12h16M4 18h10",
    file: "M6 2h8l4 4v16H6zM14 2v4h4",
    sun: "M12 4V2m0 20v-2m8-8h2M2 12h2m13.66-5.66 1.42-1.42M4.92 19.08l1.42-1.42m0-11.32L4.92 4.92m14.16 14.16-1.42-1.42M16 12a4 4 0 1 1-8 0 4 4 0 0 1 8 0Z",
    moon: "M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8Z",
    refresh: "M20 12a8 8 0 1 1-2.34-5.66M20 4v5h-5",
    "arrow-right": "M5 12h14m-6-6 6 6-6 6",
    filter: "M4 6h16M7 12h10M10 18h4",
    pulse: "M3 12h4l3-7 4 14 3-7h4",
    link: "M10 13a5 5 0 0 0 7 0l2-2a5 5 0 0 0-7-7l-1 1M14 11a5 5 0 0 0-7 0l-2 2a5 5 0 0 0 7 7l1-1",
    external: "M14 3h7v7m0-7L10 14M5 5v14h14",
    spark: "m12 3 1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8L12 3Z",
    grid: "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z",
    close: "M6 6l12 12M18 6 6 18",
  };

  let path = $derived(PATHS[name] ?? PATHS.info);
</script>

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
  role={label ? "img" : undefined}
  aria-label={label}
  aria-hidden={label ? undefined : "true"}
>
  <path d={path} />
</svg>

<style>
  .ds-icon {
    flex: none;
    overflow: visible;
  }
</style>
