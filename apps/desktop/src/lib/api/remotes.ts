import { invoke } from '@tauri-apps/api/core';

import { validateSetupAction } from './setup';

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

/** Observable OAuth wizard state crossing the IPC boundary (spec 010 tranche 2). */
export interface OAuthWizardState {
  status: 'idle' | 'running' | 'done' | 'failed';
  authUrl: string | null;
  code: string;
}

const WIZARD_STATUSES = new Set(['idle', 'running', 'done', 'failed']);

/** Codes the wizard may return as failures (closed, spec 010/011). */
export const WIZARD_ERROR_CODES = [
  'already_running',
  'not_running',
  'unsupported_step',
  'auth_url_unavailable',
  'oauth_port_unavailable',
  'transport',
  'failed',
  'name_exists',
] as const;

const WIZARD_CODES = new Set<string>(['started', 'ok', ...WIZARD_ERROR_CODES]);

/**
 * Validates an untrusted wizard payload over IPC: closed status/code
 * vocabularies, and an authorization URL only on the exact rclone
 * loopback origin (the same rule the bridge enforces before opening).
 */
export function validateOAuthWizard(value: unknown): OAuthWizardState {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) {
    throw new Error('invalid oauth wizard payload');
  }
  const { status, authUrl, code } = value as Record<string, unknown>;
  if (
    typeof status !== 'string' ||
    !WIZARD_STATUSES.has(status) ||
    typeof code !== 'string' ||
    !WIZARD_CODES.has(code)
  ) {
    throw new Error('invalid oauth wizard payload');
  }
  if (authUrl !== null && authUrl !== undefined) {
    if (
      typeof authUrl !== 'string' ||
      !authUrl.startsWith('http://127.0.0.1:53682/') ||
      /\s/.test(authUrl)
    ) {
      throw new Error('invalid oauth wizard payload');
    }
  }
  if (status !== 'running' && authUrl) {
    throw new Error('invalid oauth wizard payload');
  }
  return { status: status as OAuthWizardState['status'], authUrl: authUrl ?? null, code };
}

/** Starts the OAuth wizard for a new remote through the bridge. */
export async function oauthWizardStart(draft: RemoteDraft): Promise<OAuthWizardState> {
  return validateOAuthWizard(
    await invoke<unknown>('oauth_wizard_start', {
      name: draft.name,
      remoteType: draft.provider,
      parameters: draft.parameters,
    }),
  );
}

/** Polls the active OAuth wizard flow through the bridge. */
export async function oauthWizardStatus(): Promise<OAuthWizardState> {
  return validateOAuthWizard(await invoke<unknown>('oauth_wizard_status'));
}

/** Cancels the active OAuth wizard flow through the bridge. */
export async function oauthWizardCancel(): Promise<{ ok: boolean; code: string }> {
  return validateSetupAction(await invoke<unknown>('oauth_wizard_cancel'));
}

/** Opens the loopback authorization URL in the browser through the bridge. */
export async function openOAuthUrl(url: string): Promise<{ ok: boolean; code: string }> {
  return validateSetupAction(await invoke<unknown>('open_oauth_url', { url }));
}
