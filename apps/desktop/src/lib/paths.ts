/**
 * Monitored-path URL contract. Paths are a comma-separated `paths` query
 * parameter. Entry discovery happens only through the Tauri command (entry
 * names under the configured mount root); nothing is persisted locally.
 */
export function parsePaths(raw: string | null | undefined): string[] {
  if (!raw) return [];

  const seen = new Set<string>();
  const result: string[] = [];
  for (const part of raw.split(',')) {
    const path = part.trim();
    if (path.length === 0 || seen.has(path)) continue;
    seen.add(path);
    result.push(path);
  }
  return result;
}

export function pathsFromSearch(search: string): string[] {
  return parsePaths(new URLSearchParams(search).get('paths'));
}

export function normalizePaths(paths: readonly string[]): string[] {
  return parsePaths(paths.join(','));
}

/** Replace the URL in place so adding a path never reloads the panel. */
export function replacePathsInLocation(paths: readonly string[]): void {
  if (typeof window === 'undefined') return;

  const normalized = normalizePaths(paths);
  const url = new URL(window.location.href);
  if (normalized.length > 0) {
    url.searchParams.set('paths', normalized.join(','));
  } else {
    url.searchParams.delete('paths');
  }
  window.history.replaceState(window.history.state, '', `${url.pathname}${url.search}${url.hash}`);
}
