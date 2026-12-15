// Presentation formatting for transfer ETAs reported by the daemon.
// The DTO validator already guarantees a non-negative integer when present;
// anything else (absent, zero, non-finite) renders nothing rather than a
// fabricated number — the same rule the speed/zero measures follow.
export function formatEta(etaSeconds: number | undefined): string | null {
  if (etaSeconds === undefined || !Number.isFinite(etaSeconds) || etaSeconds <= 0) {
    return null;
  }
  const total = Math.floor(etaSeconds);
  if (total <= 0) {
    return null;
  }
  if (total < 60) {
    return `~${total}s`;
  }
  if (total < 3600) {
    const minutes = Math.floor(total / 60);
    const seconds = total % 60;
    return `~${minutes}m${String(seconds).padStart(2, '0')}`;
  }
  if (total < 86400) {
    const hours = Math.floor(total / 3600);
    const minutes = Math.floor((total % 3600) / 60);
    return `~${hours}h${String(minutes).padStart(2, '0')}`;
  }
  const days = Math.floor(total / 86400);
  const hours = Math.floor((total % 86400) / 3600);
  return `~${days}d${String(hours).padStart(2, '0')}h`;
}
