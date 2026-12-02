<script lang="ts">
  interface Props {
    size?: number;
  }

  let { size = 34 }: Props = $props();
</script>

<svg
  class="brand-mark"
  width={size}
  height={size}
  viewBox="0 0 34 34"
  fill="none"
  aria-hidden="true"
>
  <circle cx="17" cy="17" r="13.25" stroke="currentColor" stroke-opacity="0.28" stroke-width="1" />
  <circle cx="17" cy="17" r="8.25" stroke="currentColor" stroke-opacity="0.5" stroke-width="1" />
  <path d="M4.6 20.8c3.8-7.3 20.9-7.3 24.8 0" stroke="var(--ds-color-brand)" stroke-width="1.4" stroke-linecap="round" />
  <path d="M4.6 13.2c3.8 7.3 20.9 7.3 24.8 0" stroke="var(--ds-color-accent)" stroke-width="1.2" stroke-linecap="round" stroke-opacity="0.85" />
  <circle cx="17" cy="17" r="3.1" fill="var(--ds-color-brand)" />
  <circle cx="17" cy="17" r="1.1" fill="var(--ds-color-brand-ink)" />
</svg>

<style>
  .brand-mark {
    flex: none;
    color: var(--ds-color-text);
  }
</style>
