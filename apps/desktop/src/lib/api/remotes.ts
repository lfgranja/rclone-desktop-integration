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

/** One mount option the daemon announces (spec 014). */
export interface MountOption {
  name: string;
  fieldName: string;
  kind: 'bool' | 'int' | 'string' | 'duration' | 'size' | 'enum' | 'unknown';
  default: string;
  help: string;
  advanced: boolean;
  examples: string[];
}

/** The mount option schema crossing the IPC boundary (spec 014). */
export interface MountOptionsSchema {
  vfs: MountOption[];
  mount: MountOption[];
}

/** One changed option sent back for validation and mount (spec 014). */
export interface MountSelection {
  block: 'vfs' | 'mount';
  field: string;
  value: string;
}

const MOUNT_OPTION_KINDS = new Set([
  'bool',
  'int',
  'string',
  'duration',
  'size',
  'enum',
  'unknown',
]);

function validateMountOption(item: unknown): MountOption {
  if (typeof item !== 'object' || item === null) throw new Error('invalid mount options payload');
  const record = item as Record<string, unknown>;
  const { name, fieldName, kind, default: fallback, help, advanced, examples } = record;
  if (typeof name !== 'string' || name === '') throw new Error('invalid mount options payload');
  if (typeof fieldName !== 'string' || fieldName === '') {
    throw new Error('invalid mount options payload');
  }
  if (typeof kind !== 'string' || !MOUNT_OPTION_KINDS.has(kind)) {
    throw new Error('invalid mount options payload');
  }
  if (typeof fallback !== 'string' || typeof help !== 'string' || typeof advanced !== 'boolean') {
    throw new Error('invalid mount options payload');
  }
  if (!Array.isArray(examples) || examples.some((item) => typeof item !== 'string')) {
    throw new Error('invalid mount options payload');
  }
  return {
    name,
    fieldName,
    kind: kind as MountOption['kind'],
    default: fallback,
    help,
    advanced,
    examples: [...examples] as string[],
  };
}

function validateMountBlock(value: unknown): MountOption[] {
  if (!Array.isArray(value)) throw new Error('invalid mount options payload');
  return value.map(validateMountOption);
}

/** Reads the mount option schema through the Tauri bridge (spec 014). */
export async function queryMountOptions(): Promise<MountOptionsSchema> {
  const result: unknown = await invoke('query_mount_options');
  if (typeof result !== 'object' || result === null) {
    throw new Error('invalid mount options payload');
  }
  const record = result as Record<string, unknown>;
  return { vfs: validateMountBlock(record.vfs), mount: validateMountBlock(record.mount) };
}

/** Mounts a remote applying the chosen options through the Tauri bridge (spec 014). */
export async function connectRemoteWithOptions(
  name: string,
  selections: MountSelection[],
): Promise<void> {
  await invoke('mount_remote_with_options', { name, selections });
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

/** One option a provider announces (spec 018). */
export interface ProviderOption {
  name: string;
  kind: 'bool' | 'int' | 'string' | 'enum' | 'unknown';
  required: boolean;
  advanced: boolean;
  sensitive: boolean;
  default: string;
  help: string;
  examples: string[];
}

/** The options one provider announces (spec 018). */
export interface ProviderSchema {
  name: string;
  prefix: string;
  options: ProviderOption[];
}

const PROVIDER_OPTION_KINDS = new Set(['bool', 'int', 'string', 'enum', 'unknown']);

function validateProviderOption(value: unknown): ProviderOption {
  if (typeof value !== 'object' || value === null) {
    throw new Error('invalid provider options payload');
  }
  const record = value as Record<string, unknown>;
  if (typeof record.name !== 'string' || !PROVIDER_OPTION_KINDS.has(String(record.kind))) {
    throw new Error('invalid provider options payload');
  }
  if (
    typeof record.required !== 'boolean' ||
    typeof record.advanced !== 'boolean' ||
    typeof record.sensitive !== 'boolean'
  ) {
    throw new Error('invalid provider options payload');
  }
  if (typeof record.default !== 'string' || typeof record.help !== 'string') {
    throw new Error('invalid provider options payload');
  }
  if (!Array.isArray(record.examples) || record.examples.some((e) => typeof e !== 'string')) {
    throw new Error('invalid provider options payload');
  }
  return {
    name: record.name,
    kind: record.kind as ProviderOption['kind'],
    required: record.required,
    advanced: record.advanced,
    sensitive: record.sensitive,
    default: record.default,
    help: record.help,
    examples: record.examples,
  };
}

/** Reads the options one provider announces (spec 018). */
export async function queryProviderOptions(provider: string): Promise<ProviderSchema> {
  const result: unknown = await invoke('query_provider_options', { provider });
  if (typeof result !== 'object' || result === null) {
    throw new Error('invalid provider options payload');
  }
  const record = result as Record<string, unknown>;
  if (typeof record.name !== 'string' || typeof record.prefix !== 'string' || !Array.isArray(record.options)) {
    throw new Error('invalid provider options payload');
  }
  return { name: record.name, prefix: record.prefix, options: record.options.map(validateProviderOption) };
}
