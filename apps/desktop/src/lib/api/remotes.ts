import { invoke } from '@tauri-apps/api/core';

export type RemoteLifecycle = 'Invalid' | 'Connected' | 'Disconnected';

export interface RemoteLifecycleEntry {
  name: string;
  lifecycle: RemoteLifecycle;
}

export interface RemoteDraft {
  name: string;
  provider: string;
  parameters: Record<string, string>;
}

function isRemoteLifecycle(value: unknown): value is RemoteLifecycle {
  return value === 'Invalid' || value === 'Connected' || value === 'Disconnected';
}

/** Projects the lifecycle of a configured remote without shelling out to rclone. */
export async function remoteLifecycle(
  name: string,
  paths: readonly string[],
): Promise<RemoteLifecycle> {
  const result = await invoke<string>('remote_lifecycle', { name, paths: [...paths] });
  if (!isRemoteLifecycle(result)) {
    throw new Error(`invalid remote lifecycle: ${result}`);
  }
  return result;
}

/** Creates a configured remote through the Tauri bridge. */
export async function createRemote(draft: RemoteDraft): Promise<void> {
  await invoke('create_remote', {
    name: draft.name,
    provider: draft.provider,
    parameters: draft.parameters,
  });
}

/** Updates the parameters of a configured remote through the Tauri bridge. */
export async function updateRemote(
  name: string,
  parameters: Record<string, string>,
): Promise<void> {
  await invoke('update_remote', { name, parameters });
}

/** Lists configured remote names through the read-only Tauri bridge. */
export async function listRemotes(): Promise<string[]> {
  const result = await invoke<unknown>('list_remotes');
  if (!Array.isArray(result) || !result.every((item) => typeof item === 'string')) {
    throw new Error('invalid remote list payload');
  }
  return result;
}

/** Removes a configured remote through the Tauri bridge. */
export async function removeRemote(name: string): Promise<void> {
  await invoke('remove_remote', { name });
}

/** Lists every configured remote together with its projected lifecycle. */
export async function remoteLifecycles(): Promise<RemoteLifecycleEntry[]> {
  const result = await invoke<unknown>('remote_lifecycles');
  if (!Array.isArray(result)) {
    throw new Error('invalid remote lifecycles payload');
  }
  return result.map((item) => {
    if (typeof item !== 'object' || item === null) {
      throw new Error('invalid remote lifecycles payload');
    }
    const { name, lifecycle } = item as Record<string, unknown>;
    if (typeof name !== 'string' || !isRemoteLifecycle(lifecycle)) {
      throw new Error('invalid remote lifecycles payload');
    }
    return { name, lifecycle };
  });
}

/** Mounts a configured remote at its derived mount point through the Tauri bridge. */
export async function connectRemote(name: string): Promise<void> {
  await invoke('mount_remote', { name });
}

/**
 * Unmounts the mount point derived for a configured remote through the Tauri
 * bridge. Resolves with that mount point so callers can invalidate the
 * statuses shown under it (FR-018).
 */
export async function disconnectRemote(name: string): Promise<string> {
  const result = await invoke<unknown>('unmount_remote', { name });
  if (typeof result !== 'string' || result.trim() === '') {
    throw new Error('invalid mount point payload');
  }
  return result;
}
