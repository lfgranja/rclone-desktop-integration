import { describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import {
  cancelCopy,
  confirmCopy,
  listTransfers,
  pendingCopyRequest,
  remoteQuota,
  stopTransfer,
} from '../parity';

describe('parity api', () => {
  it('returns null when no copy is pending and the path when one is', async () => {
    invoke.mockResolvedValueOnce(null);
    await expect(pendingCopyRequest()).resolves.toBeNull();
    invoke.mockResolvedValueOnce('/mnt/rclone/a.txt');
    await expect(pendingCopyRequest()).resolves.toBe('/mnt/rclone/a.txt');
    expect(invoke).toHaveBeenCalledWith('pending_copy_request');
  });

  it('rejects malformed pending copy payloads', async () => {
    for (const payload of [42, '', '   ', {}, []]) {
      invoke.mockResolvedValueOnce(payload);
      await expect(pendingCopyRequest()).rejects.toThrow('invalid pending copy payload');
    }
  });

  it('confirmCopy sends only the app-chosen destination and validates the outcome', async () => {
    invoke.mockResolvedValueOnce({ job_id: '7' });
    await expect(confirmCopy('/tmp/dest/a.txt')).resolves.toEqual({ job_id: '7' });
    expect(invoke).toHaveBeenCalledWith('confirm_copy', {
      destination: '/tmp/dest/a.txt',
      allowOverwrite: false,
    });

    invoke.mockResolvedValueOnce({});
    await expect(confirmCopy('/tmp/dest/a.txt')).resolves.toEqual({ job_id: null });

    invoke.mockResolvedValueOnce({ job_id: 42 });
    await expect(confirmCopy('/tmp/dest/a.txt')).rejects.toThrow(
      'invalid copy outcome payload',
    );
  });

  it('cancelCopy invokes the cancel command', async () => {
    invoke.mockResolvedValueOnce(null);
    await expect(cancelCopy()).resolves.toBeUndefined();
    expect(invoke).toHaveBeenCalledWith('cancel_copy');
  });

  it('listTransfers validates the snapshot shape', async () => {
    invoke.mockResolvedValueOnce({
      transferring: [{ name: 'a.jpg', percentage: 42, bytes_done: 420, size: 1000, job_id: '7', speed_bps: 1546640, eta_seconds: 3 }],
      running_jobs: ['7'],
      finished_jobs: ['3'],
      failed_jobs: ['11'],
    });
    await expect(listTransfers()).resolves.toEqual({
      transferring: [{ name: 'a.jpg', percentage: 42, bytes_done: 420, size: 1000, job_id: '7', speed_bps: 1546640, eta_seconds: 3 }],
      running_jobs: ['7'],
      finished_jobs: ['3'],
      failed_jobs: ['11'],
    });

    invoke.mockResolvedValueOnce({
      transferring: [],
      running_jobs: [],
      finished_jobs: [],
      failed_jobs: [7],
    });
    await expect(listTransfers()).rejects.toThrow('invalid transfers payload');

    invoke.mockResolvedValueOnce({
      transferring: [{ name: 'a.jpg', speed_bps: 12.5 }],
      running_jobs: [],
      finished_jobs: [],
      failed_jobs: [],
    });
    await expect(listTransfers()).rejects.toThrow('invalid transfers payload');

    invoke.mockResolvedValueOnce({
      transferring: [{ name: 'a.jpg', eta_seconds: -1 }],
      running_jobs: [],
      finished_jobs: [],
      failed_jobs: [],
    });
    await expect(listTransfers()).rejects.toThrow('invalid transfers payload');

    invoke.mockResolvedValueOnce({
      transferring: [{ name: 'a.jpg', job_id: true }],
      running_jobs: [],
      finished_jobs: [],
      failed_jobs: [],
    });
    await expect(listTransfers()).rejects.toThrow('invalid transfers payload');

    invoke.mockResolvedValueOnce({
      transferring: [{ name: 'a.jpg', job_id: '' }],
      running_jobs: [],
      finished_jobs: [],
      failed_jobs: [],
    });
    await expect(listTransfers()).rejects.toThrow('invalid transfers payload');

    invoke.mockResolvedValueOnce({
      transferring: [{ name: 'a.jpg', job_id: '   ' }],
      running_jobs: [],
      finished_jobs: [],
      failed_jobs: [],
    });
    await expect(listTransfers()).rejects.toThrow('invalid transfers payload');

    invoke.mockResolvedValueOnce({ transferring: [{ name: 'a.jpg', percentage: 'x' }], running_jobs: [], finished_jobs: [], failed_jobs: [] });
    await expect(listTransfers()).rejects.toThrow('invalid transfers payload');

    invoke.mockResolvedValueOnce({ transferring: [], running_jobs: [7], finished_jobs: [], failed_jobs: [] });
    await expect(listTransfers()).rejects.toThrow('invalid transfers payload');

    invoke.mockResolvedValueOnce({
      transferring: [{ name: 'a.jpg', percentage: 101 }],
      running_jobs: [],
      finished_jobs: [],
      failed_jobs: [],
    });
    await expect(listTransfers()).rejects.toThrow('invalid transfers payload');
  });

  it('stopTransfer rejects an empty identifier without invoking', async () => {
    const callsBefore = invoke.mock.calls.length;
    await expect(stopTransfer('  ')).rejects.toThrow('invalid transfer identifier');
    expect(invoke.mock.calls.length).toBe(callsBefore);

    invoke.mockResolvedValueOnce(null);
    await expect(stopTransfer('7')).resolves.toBeUndefined();
    expect(invoke).toHaveBeenCalledWith('stop_transfer', { jobId: '7' });
  });

  it('remoteQuota validates measures and accepts explicit null', async () => {
    invoke.mockResolvedValueOnce(null);
    await expect(remoteQuota('gdrive:')).resolves.toBeNull();

    invoke.mockResolvedValueOnce({ total: 1000, used: 400 });
    await expect(remoteQuota('gdrive:')).resolves.toEqual({ total: 1000, used: 400 });

    invoke.mockResolvedValueOnce({ total: -1 });
    await expect(remoteQuota('gdrive:')).rejects.toThrow('invalid remote quota payload');
  });
});
