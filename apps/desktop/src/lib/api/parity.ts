import { invoke } from '@tauri-apps/api/core';

export interface TransferView {
  name: string;
  percentage?: number;
  bytes_done?: number;
  size?: number;
  job_id?: string;
  speed_bps?: number;
  eta_seconds?: number;
}

export interface TransferSnapshot {
  transferring: TransferView[];
  running_jobs: string[];
  finished_jobs: string[];
  failed_jobs: string[];
}

export interface RemoteQuota {
  total?: number;
  used?: number;
  free?: number;
  trashed?: number;
  objects?: number;
}

export interface CopyOutcome {
  job_id: string | null;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function optionalNonNegativeInteger(
  record: Record<string, unknown>,
  key: string,
  label = 'invalid parity payload',
): number | undefined {
  const value = record[key];
  if (value === undefined) return undefined;
  if (typeof value !== 'number' || !Number.isFinite(value) || value < 0 || !Number.isInteger(value)) {
    throw new Error(label);
  }
  return value;
}

function isStringArray(value: unknown): value is string[] {
  return Array.isArray(value) && value.every((item) => typeof item === 'string');
}

/**
 * Returns the source path parked by a file-manager download-copy request,
 * or `null` when none is pending. The destination is never part of this
 * payload: it is chosen in the app picker and sent back via `confirmCopy`.
 */
export async function pendingCopyRequest(): Promise<string | null> {
  const result: unknown = await invoke('pending_copy_request');
  if (result === null) return null;
  if (typeof result === 'string' && result.trim().length > 0) return result;
  throw new Error('invalid pending copy payload');
}

/** Executes the parked copy against an app-chosen local destination. */
export async function confirmCopy(
  destination: string,
  allowOverwrite = false,
): Promise<CopyOutcome> {
  const result: unknown = await invoke('confirm_copy', { destination, allowOverwrite });
  if (!isRecord(result)) throw new Error('invalid copy outcome payload');
  const jobId = result.job_id;
  if (jobId === undefined || jobId === null) return { job_id: null };
  if (typeof jobId === 'string' && jobId.length > 0) return { job_id: jobId };
  throw new Error('invalid copy outcome payload');
}

/** Discards any parked download-copy request. */
export async function cancelCopy(): Promise<void> {
  await invoke('cancel_copy');
}

/** Lists endpoint jobs and in-flight transfers (never a pause). */
export async function listTransfers(): Promise<TransferSnapshot> {
  const result: unknown = await invoke('list_transfers');
  if (!isRecord(result)) throw new Error('invalid transfers payload');
  const { transferring, running_jobs: running, finished_jobs: finished, failed_jobs: failed } =
    result;
  if (
    !Array.isArray(transferring) ||
    !isStringArray(running) ||
    !isStringArray(finished) ||
    !isStringArray(failed)
  ) {
    throw new Error('invalid transfers payload');
  }
  const views: TransferView[] = transferring.map((entry: unknown) => {
    if (!isRecord(entry) || typeof entry.name !== 'string') {
      throw new Error('invalid transfers payload');
    }
    const percentage = optionalNonNegativeInteger(entry, 'percentage', 'invalid transfers payload');
    if (percentage !== undefined && percentage > 100) {
      throw new Error('invalid transfers payload');
    }
    const bytesDone = optionalNonNegativeInteger(entry, 'bytes_done', 'invalid transfers payload');
    const size = optionalNonNegativeInteger(entry, 'size', 'invalid transfers payload');
    const jobId = entry.job_id;
    if (
      jobId !== undefined &&
      (typeof jobId !== 'string' || jobId.trim().length === 0)
    ) {
      throw new Error('invalid transfers payload');
    }
    const speedBps = optionalNonNegativeInteger(entry, 'speed_bps', 'invalid transfers payload');
    const etaSeconds = optionalNonNegativeInteger(entry, 'eta_seconds', 'invalid transfers payload');
    return {
      name: entry.name,
      ...(percentage === undefined ? {} : { percentage }),
      ...(bytesDone === undefined ? {} : { bytes_done: bytesDone }),
      ...(size === undefined ? {} : { size }),
      ...(jobId === undefined ? {} : { job_id: jobId }),
      ...(speedBps === undefined ? {} : { speed_bps: speedBps }),
      ...(etaSeconds === undefined ? {} : { eta_seconds: etaSeconds }),
    };
  });
  return {
    transferring: views,
    running_jobs: running,
    finished_jobs: finished,
    failed_jobs: failed,
  };
}

/** Stops one transfer job. Stopping is final; this is never a pause. */
export async function stopTransfer(jobId: string): Promise<void> {
  if (jobId.trim().length === 0) throw new Error('invalid transfer identifier');
  await invoke('stop_transfer', { jobId: jobId.trim() });
}

/** Returns the remote quota snapshot, or `null` when the backend has none. */
export async function remoteQuota(fs: string): Promise<RemoteQuota | null> {
  const result: unknown = await invoke('remote_quota', { fs });
  if (result === null) return null;
  if (!isRecord(result)) throw new Error('invalid remote quota payload');
  const quota: RemoteQuota = {};
  for (const key of ['total', 'used', 'free', 'trashed', 'objects'] as const) {
    const value = optionalNonNegativeInteger(result, key, 'invalid remote quota payload');
    if (value !== undefined) quota[key] = value;
  }
  return quota;
}
