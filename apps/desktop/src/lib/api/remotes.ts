import { invoke } from '@tauri-apps/api/core';

export type RemoteLifecycle = 'Invalid' | 'Connected' | 'Disconnected';

/** Projects the lifecycle of a configured remote without shelling out to rclone. */
export async function remoteLifecycle(
  name: string,
  paths: readonly string[],
): Promise<RemoteLifecycle> {
  const result = await invoke<string>('remote_lifecycle', { name, paths: [...paths] });
  if (result !== 'Invalid' && result !== 'Connected' && result !== 'Disconnected') {
    throw new Error(`invalid remote lifecycle: ${result}`);
  }
  return result;
}

/** Lists configured remote names through the read-only Tauri bridge. */
export async function listRemotes(): Promise<string[]> {
  const result = await invoke<unknown>('list_remotes');
  if (!Array.isArray(result) || !result.every((item) => typeof item === 'string')) {
    throw new Error('invalid remote list payload');
  }
  return result;
}
