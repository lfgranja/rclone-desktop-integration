<script lang="ts">
  // Canonical states follow CanonicalState in the feature plan (FR-002).
  // This scaffold tile uses one canonical label; no RC/network access here.
  let state = $state('Unavailable');
</script>

<main>
  <article data-testid="status-tile">
    <span class="canonical-state">{state}</span>
  </article>
</main>
