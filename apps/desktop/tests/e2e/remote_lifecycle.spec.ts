import { expect, test, type Page } from '@playwright/test';

type RemoteLifecycle = 'Invalid' | 'Connected' | 'Disconnected';

interface RemoteLifecycleEntry {
  name: string;
  lifecycle: RemoteLifecycle;
}

interface PanelStatus {
  path: string;
  state: string;
  percentage?: number;
  generation: number;
}

interface RemotesPanelMock {
  setRemotes(remotes: RemoteLifecycleEntry[]): void;
  refresh(): Promise<void>;
}

interface StatusPanelMock {
  setStatuses(statuses: PanelStatus[]): void;
  refresh(): Promise<void>;
}

async function openMockPanel(page: Page): Promise<void> {
  await page.goto('/?mock=1');
  await page.waitForFunction(
    () =>
      Boolean((window as Window & { __remotesPanel?: unknown }).__remotesPanel) &&
      Boolean((window as Window & { __statusPanel?: unknown }).__statusPanel),
  );
}

async function setRemotes(page: Page, entries: RemoteLifecycleEntry[]): Promise<void> {
  await page.evaluate(async (next: RemoteLifecycleEntry[]) => {
    const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
    if (!panel) return;
    panel.setRemotes(next);
    await panel.refresh();
  }, entries);
}

async function setStatuses(page: Page, statuses: PanelStatus[]): Promise<void> {
  await page.evaluate(async (next: PanelStatus[]) => {
    const panel = (window as Window & { __statusPanel?: StatusPanelMock }).__statusPanel;
    if (!panel) return;
    panel.setStatuses(next);
    panel.refresh().catch(() => {});
    await new Promise<void>((resolve) => {
      setTimeout(resolve, 50);
    });
  }, statuses);
}

test.describe('remote lifecycle (FR-018, mock client)', () => {
  test('disconnect invalidates the panel states and reconnect refreshes them', async ({ page }) => {
    await openMockPanel(page);
    await setRemotes(page, [{ name: 'demo', lifecycle: 'Connected' }]);
    await setStatuses(page, [
      { path: '/mnt/rclone/demo/a.txt', state: 'LocalAvailable', generation: 1 },
    ]);
    await expect(page.getByTestId('status-state')).toHaveText('LocalAvailable');

    // Disconnect: the mount point comes back from the bridge and every state
    // under it is replaced by Disconnected instead of keeping the old value.
    await page.getByTestId('remote-disconnect').click();
    await expect(page.getByTestId('remote-lifecycle')).toHaveAttribute(
      'data-lifecycle',
      'Disconnected',
    );
    // Below the 2 s poll interval: this proves the disconnect invalidation,
    // not a lucky poll.
    await expect(page.getByTestId('status-state')).toHaveText('Disconnected', { timeout: 1000 });

    // Reconnect: the panel is refreshed immediately, so the new truth shows
    // without waiting for the next poll.
    await setStatuses(page, [
      { path: '/mnt/rclone/demo/a.txt', state: 'Partial', generation: 2 },
    ]);
    await page.getByTestId('remote-connect').click();
    await expect(page.getByTestId('remote-lifecycle')).toHaveAttribute(
      'data-lifecycle',
      'Connected',
    );
    // Below the 2 s poll interval: the reconnect hook must refresh eagerly.
    await expect(page.getByTestId('status-state')).toHaveText('Partial', { timeout: 1000 });
  });
});
