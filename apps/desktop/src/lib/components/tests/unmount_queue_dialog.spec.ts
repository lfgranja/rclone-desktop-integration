import { render } from 'svelte/server';
import { describe, expect, it, vi } from 'vitest';

import type { RemotesStore } from '../../stores/remotes.svelte';
import UnmountQueueDialog from '../UnmountQueueDialog.svelte';

interface Overrides {
  unmountWarning?: RemotesStore['unmountWarning'];
  drainRunning?: boolean;
  drainTimedOut?: boolean;
  drainElapsedMs?: number;
}

function fakeStore(overrides: Overrides = {}): RemotesStore {
  return {
    unmountWarning: null,
    drainRunning: false,
    drainTimedOut: false,
    drainElapsedMs: 0,
    startDrain: vi.fn(async () => {}),
    renewDrain: vi.fn(),
    cancelUnmount: vi.fn(),
    confirmUnmount: vi.fn(async () => null),
    ...overrides,
  } as unknown as RemotesStore;
}

const warning = [
  {
    fs: 'demo:/mnt/rclone/demo',
    mountPoint: '/mnt/rclone/demo',
    observable: true,
    itemCount: 1,
    totalBytes: 6,
    items: [{ id: 1, name: 'a.txt', size: 6, tries: 0, uploading: false }],
  },
];

describe('UnmountQueueDialog', () => {
  it('renders nothing without a warning', () => {
    const { body } = render(UnmountQueueDialog, { props: { store: fakeStore() } });
    expect(body).not.toContain('data-testid="unmount-queue"');
  });

  it('shows real numbers and the three choices', () => {
    const { body } = render(UnmountQueueDialog, {
      props: { store: fakeStore({ unmountWarning: warning }) },
    });
    expect(body).toContain('data-testid="unmount-queue"');
    expect(body).toContain('1 item(ns) · 6 bytes');
    expect(body).toContain('data-testid="unmount-queue-wait"');
    expect(body).toContain('data-testid="unmount-queue-confirm"');
    expect(body).toContain('data-testid="unmount-queue-cancel"');
  });

  it('shows the drain status and hides the wait action while draining', () => {
    const { body } = render(UnmountQueueDialog, {
      props: {
        store: fakeStore({ unmountWarning: warning, drainRunning: true, drainElapsedMs: 2500 }),
      },
    });
    expect(body).toContain('data-testid="unmount-queue-draining"');
    expect(body).toContain('2s');
    expect(body).not.toContain('data-testid="unmount-queue-wait"');
  });

  it('offers renewing after the timeout', () => {
    const { body } = render(UnmountQueueDialog, {
      props: { store: fakeStore({ unmountWarning: warning, drainTimedOut: true }) },
    });
    expect(body).toContain('data-testid="unmount-queue-timeout"');
    expect(body).toContain('data-testid="unmount-queue-renew"');
    expect(body).not.toContain('data-testid="unmount-queue-wait"');
  });
});
