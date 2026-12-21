/**
 * Capability map of the session (spec 019).
 *
 * Fail-open by design: until the daemon answers, every action stays visible.
 * No state is persisted - the map dies with the session.
 */

import type { Capabilities } from '../api/capabilities';

export interface CapabilitiesClient {
  capabilities(): Promise<Capabilities>;
}

export interface CapabilitiesStore {
  /** Whether the daemon already answered. */
  readonly known: boolean;
  /** The announced method paths. */
  readonly methods: string[];
  /** Loads the map once; failures leave it unknown. */
  load(): Promise<void>;
  /** Whether an action is available (unknown answers true). */
  supports(method: string): boolean;
}

export function createCapabilitiesStore(client: CapabilitiesClient): CapabilitiesStore {
  let methods = $state<string[]>([]);
  let inFlight: Promise<void> | null = null;

  const known = $derived(methods.length > 0);

  function supports(method: string): boolean {
    return methods.length === 0 || methods.includes(method);
  }

  async function load(): Promise<void> {
    if (methods.length > 0) return;
    inFlight ??= client
      .capabilities()
      .then((capabilities) => {
        methods = [...capabilities.methods];
      })
      .catch(() => {
        // Unobservable: keep the map empty so nothing is hidden.
        methods = [];
      })
      .finally(() => {
        inFlight = null;
      });
    await inFlight;
  }

  return {
    get known() {
      return known;
    },
    get methods() {
      return methods;
    },
    load,
    supports,
  };
}

/** Deterministic client for mock mode and tests. */
export class MockCapabilitiesClient implements CapabilitiesClient {
  #methods: string[] = [];

  setMethods(methods: string[]): void {
    this.#methods = [...methods];
  }

  async capabilities(): Promise<Capabilities> {
    return { methods: [...this.#methods] };
  }
}
