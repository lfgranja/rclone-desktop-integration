import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';

import TransfersPanel from '../TransfersPanel.svelte';
import type { RemoteQuota, TransferSnapshot } from '../../api/parity';
import {
  MockTransfersClient,
  createTransfersStore,
  type TransfersStore,
} from '../../stores/transfers.svelte';

const EMPTY: TransferSnapshot = { transferring: [], running_jobs: [], finished_jobs: [], failed_jobs: [] };

async function panelWith(
  snapshot: TransferSnapshot,
  quotas: Record<string, RemoteQuota | null> = {},
): Promise<string> {
  const client = new MockTransfersClient();
  client.setSnapshot(snapshot);
  client.setQuotas(quotas);
  const store: TransfersStore = createTransfersStore(client);
  await store.setRemoteNames(Object.keys(quotas));
  return render(TransfersPanel, { props: { store } }).body;
}

describe('TransfersPanel', () => {
  it('renders fixture transfers, a Parar action, concluded jobs and quotas', async () => {
    const body = await panelWith(
      {
        transferring: [{ name: 'a.jpg', percentage: 42, bytes_done: 420, size: 1000 }],
        running_jobs: ['7'],
        finished_jobs: ['9'],
        failed_jobs: ['13'],
      },
      { 'gdrive:': { total: 1000, used: 400, free: 600, trashed: 10, objects: 3 } },
    );

    expect(body).toContain('a.jpg');
    expect(body).toContain('42%');
    expect(body).toContain('>Parar<');
    expect(body).toContain('Concluídos');
    expect(body).toContain('Falharam');
    expect(body).toContain('13');
    expect(body).toContain('gdrive:');
    expect(body).toContain('1000 B');
    expect(body).toContain('3 objetos');
    // FR-007/FR-009: no pause/resume or expiry-validity wording on this surface.
    expect(body).not.toMatch(/paus|retomar|resume/i);
    expect(body).not.toMatch(/expir|válid|vence/i);
    // The fixture row carries no job link, so only the jobs list has Parar.
    expect(body.match(/>Parar</g)).toHaveLength(1);
  });

  it('renders an inline Parar on rows linked to a daemon job', async () => {
    const body = await panelWith(
      {
        transferring: [
          { name: 'linked.bin', percentage: 10, job_id: '7', speed_bps: 1546640, eta_seconds: 3 },
          { name: 'unlinked.bin', percentage: 20 },
          { name: 'slow.bin', percentage: 5, eta_seconds: 3725 },
          { name: 'zero.bin', percentage: 30, speed_bps: 0, eta_seconds: 0 },
        ],
        running_jobs: ['7'],
        finished_jobs: [],
        failed_jobs: [],
      },
      { 'gdrive:': { total: 1000, used: 400, free: 600 } },
    );

    expect(body).toContain('linked.bin');
    expect(body).toContain('unlinked.bin');
    expect(body).toContain('1.5 MiB/s');
    expect(body).toContain('~3s');
    expect(body).toContain('~1h02');
    expect(body).not.toContain('~3725s');
    // Zero measures render nothing rather than a fabricated rate.
    expect(body).toContain('zero.bin');
    expect(body).not.toContain('~0s');
    expect(body).not.toContain('0 B/s');
    // One inline Parar on the linked row plus the jobs-list Parar for job 7.
    expect(body.match(/>Parar</g)).toHaveLength(2);
    // The inline button belongs to the linked row, not the unlinked one.
    const linkedAt = body.indexOf('linked.bin');
    const inlinePararAt = body.indexOf('>Parar<');
    const unlinkedAt = body.indexOf('unlinked.bin');
    expect(linkedAt).toBeGreaterThanOrEqual(0);
    expect(inlinePararAt).toBeGreaterThan(linkedAt);
    expect(inlinePararAt).toBeLessThan(unlinkedAt);
    expect(body).toContain('Parar transferência linked.bin');
  });

  it('shows explicit unavailability instead of numbers for a quota-less remote', async () => {
    const body = await panelWith(EMPTY, {
      'gdrive:': { total: 1000, used: 400 },
      'local:': null,
    });

    expect(body).toContain('gdrive:');
    expect(body).toContain('1000 B');
    expect(body).toContain('local:');
    expect(body).toContain('indisponível');
  });

  it('renders honest empty states with no transfers and no quotas', async () => {
    const body = await panelWith(EMPTY);

    expect(body).toContain('Nenhuma transferência em curso.');
    expect(body).toContain('Nenhuma cota carregada.');
  });

  it('shows the failure instead of stale transfers after a failed refresh', async () => {
    const client = new MockTransfersClient();
    client.setSnapshot({
      transferring: [{ name: 'a.jpg', percentage: 42 }],
      running_jobs: ['7'],
      finished_jobs: [],
        failed_jobs: [],
    });
    const store = createTransfersStore(client);
    await store.refresh();
    client.setFailure('backend down');
    await store.refresh().catch(() => {});

    const body = render(TransfersPanel, { props: { store } }).body;
    expect(body).toContain('backend down');
    expect(body).not.toContain('a.jpg');
    expect(body).not.toContain('Parar');
    expect(body).toContain('Nenhuma cota carregada.');
  });

  it('hides the daemon sections the capability map does not announce', () => {
    const store = createTransfersStore(new MockTransfersClient());
    const { body } = render(TransfersPanel, { props: { store, supports: () => false } });
    expect(body).not.toContain('transfer-history-empty');
    expect(body).not.toContain('Histórico do daemon');
    expect(body).not.toContain('data-testid="unmount-all"');
    expect(body).not.toContain('data-testid="reset-stats"');
  });

  it('renders the bandwidth control honestly', async () => {
    const client = new MockTransfersClient();
    client.setBandwidthState({ rate: '1Mi:2Mi', bytesPerSecond: 2097152, tx: 1048576, rx: 2097152 });
    const store = createTransfersStore(client);
    await store.loadBandwidth();

    const { body } = render(TransfersPanel, { props: { store } });

    expect(body).toContain('1Mi:2Mi');
    expect(body).toContain('envio 1048576 B/s');
    expect(body).toContain('recebimento 2097152 B/s');
    expect(body).toContain('data-testid="bandwidth-input"');
    expect(body).toContain('Vale até o daemon reiniciar');
  });

  it('renders an unlimited bandwidth as no limit', async () => {
    const client = new MockTransfersClient();
    client.setBandwidthState({ rate: 'off', bytesPerSecond: -1, tx: -1, rx: -1 });
    const store = createTransfersStore(client);
    await store.loadBandwidth();

    const { body } = render(TransfersPanel, { props: { store } });

    expect(body).toContain('sem limite');
    expect(body).not.toContain('-1 B/s');
  });

  it('does not invent bandwidth numbers when the limit is unknown', async () => {
    const client = new MockTransfersClient();
    client.setBandwidthFailure('bandwidth unavailable');
    const store = createTransfersStore(client);
    await store.loadBandwidth();

    const { body } = render(TransfersPanel, { props: { store } });

    expect(body).toContain('desconhecido');
    expect(body).not.toContain('B/s');
    expect(body).toContain('bandwidth unavailable');
    expect(body).toContain('role="alert"');
  });
});
