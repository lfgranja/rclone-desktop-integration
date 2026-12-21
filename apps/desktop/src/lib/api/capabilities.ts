/**
 * IPC client for capability discovery (spec 019).
 *
 * The daemon announces what it can do; the app only hides an action when the
 * daemon actually answered without it. Payloads are untrusted.
 */

import { invoke } from '@tauri-apps/api/core';

/** The daemon's announced RC methods. */
export interface Capabilities {
  methods: string[];
}

/** Features and hashes of one fs. */
export interface RemoteFeatures {
  name: string;
  features: string[];
  hashes: string[];
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function stringList(value: unknown): string[] {
  if (!Array.isArray(value) || value.some((entry) => typeof entry !== 'string')) {
    throw new Error('invalid capabilities payload');
  }
  return value;
}

/** Validates the capabilities payload returned by the bridge. */
export function validateCapabilities(payload: unknown): Capabilities {
  if (!isRecord(payload)) throw new Error('invalid capabilities payload');
  return { methods: stringList(payload.methods) };
}

/** Validates the fs features payload returned by the bridge. */
export function validateRemoteFeatures(payload: unknown): RemoteFeatures {
  if (!isRecord(payload) || typeof payload.name !== 'string') {
    throw new Error('invalid capabilities payload');
  }
  return {
    name: payload.name,
    features: stringList(payload.features),
    hashes: stringList(payload.hashes),
  };
}

/** Reads the RC methods the daemon serves. */
export async function queryCapabilities(): Promise<Capabilities> {
  const result: unknown = await invoke('query_capabilities');
  return validateCapabilities(result);
}

/** Reads the features of one remote. */
export async function queryRemoteFeatures(remote: string): Promise<RemoteFeatures> {
  const result: unknown = await invoke('query_remote_features', { remote });
  return validateRemoteFeatures(result);
}
