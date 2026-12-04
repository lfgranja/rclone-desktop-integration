import { expect, test, type Page } from '@playwright/test';

type PanelState =
  | 'LocalAvailable'
  | 'RemoteOnly'
  | 'Partial'
  | 'PendingUpload'
  | 'Uploading'
  | 'Error'
  | 'Unavailable'
  | 'Disconnected'
  | 'CacheRestarting'
  | 'Unmanaged';

interface PanelStatus {
  path: string;
  state: PanelState;
  percentage?: number;
  stale?: boolean;
  generation: number;
  observedAt?: number;
}

interface StatusPanelMock {
  setStatuses(statuses: PanelStatus[]): void;
  setDelay(ms: number): void;
  setFailure(message: string | null): void;
  refresh(): Promise<void>;
}

async function applyStatuses(page: Page, statuses: PanelStatus[]): Promise<void> {
  // In the RED scaffold the mock client does not exist yet; the DOM assertions
  // below are the ones that report the missing behaviour.
  await page.evaluate(async (next: PanelStatus[]) => {
    const panel = (window as Window & { __statusPanel?: StatusPanelMock }).__statusPanel;
    if (!panel) return;
    panel.setStatuses(next);
    await panel.refresh();
  }, statuses);
}

async function openMockPanel(page: Page): Promise<void> {
  await page.goto('/?mock=1');
  await page.waitForFunction(() =>
    Boolean((window as Window & { __statusPanel?: unknown }).__statusPanel),
  );
}

test.describe('status panel (mock client)', () => {
  test('renders the upload percentage when a file is uploading', async ({ page }) => {
    await openMockPanel(page);
    await applyStatuses(page, [
      { path: '/mnt/photos/IMG_0001.jpg', state: 'Uploading', percentage: 40, generation: 1 },
    ]);

    const panel = page.getByTestId('status-panel');
    await expect(panel.getByTestId('status-state')).toHaveText('Uploading', { timeout: 5000 });
    await expect(panel.getByTestId('status-percentage')).toHaveText('40%', { timeout: 5000 });
  });

  test('renders the pending upload state without a percentage', async ({ page }) => {
    await openMockPanel(page);
    await applyStatuses(page, [
      { path: '/mnt/photos/pending.jpg', state: 'PendingUpload', generation: 2 },
    ]);

    const panel = page.getByTestId('status-panel');
    await expect(panel.getByTestId('status-state')).toHaveText('PendingUpload', { timeout: 5000 });
    await expect(panel.getByTestId('status-percentage')).toHaveCount(0);
  });

  test('renders the observed timestamp with an exact ISO datetime and local clock', async ({ page }) => {
    await openMockPanel(page);
    const observedAt = Date.UTC(2024, 2, 4, 12, 34, 56);
    await applyStatuses(page, [
      { path: '/mnt/photos/synced.jpg', state: 'LocalAvailable', generation: 11, observedAt },
    ]);

    const observed = page.getByTestId('status-observed');
    await expect(observed).toHaveAttribute('datetime', new Date(observedAt).toISOString(), {
      timeout: 5000,
    });
    await expect(observed).toHaveText(/^\d{2}:\d{2}:\d{2}$/, { timeout: 5000 });
  });

  test('does not render a zero observedAt as 1970', async ({ page }) => {
    await openMockPanel(page);
    await applyStatuses(page, [
      { path: '/mnt/photos/zero.jpg', state: 'LocalAvailable', generation: 13, observedAt: 0 },
    ]);

    const panel = page.getByTestId('status-panel');
    await expect(panel.getByTestId('status-state')).toHaveText('LocalAvailable', {
      timeout: 5000,
    });
    await expect(panel.getByTestId('status-observed')).toHaveCount(0);
    await expect(panel).not.toContainText('1970');
  });

  test('renders a status without observedAt unchanged', async ({ page }) => {
    await openMockPanel(page);
    await applyStatuses(page, [
      { path: '/mnt/photos/plain.jpg', state: 'LocalAvailable', generation: 12 },
    ]);

    const panel = page.getByTestId('status-panel');
    await expect(panel.getByTestId('status-state')).toHaveText('LocalAvailable', {
      timeout: 5000,
    });
    await expect(panel.getByTestId('status-observed')).toHaveCount(0);
  });

  test('offers a retry action for an unavailable file', async ({ page }) => {
    await openMockPanel(page);
    await applyStatuses(page, [
      { path: '/mnt/photos/offline.jpg', state: 'Unavailable', generation: 3 },
    ]);

    const panel = page.getByTestId('status-panel');
    await expect(panel.getByTestId('status-state')).toHaveText('Unavailable', { timeout: 5000 });
    await expect(panel.getByTestId('status-retry')).toHaveText('Atualizar', { timeout: 5000 });
  });

  test('reflects a status change within 5000 ms of setStatuses and refresh', async ({ page }) => {
    await openMockPanel(page);
    const status = { path: '/mnt/photos/sync.jpg', state: 'LocalAvailable' as const, generation: 4 };
    await applyStatuses(page, [status]);
    const state = page.getByTestId('status-panel').getByTestId('status-state');
    await expect(state).toHaveText('LocalAvailable', { timeout: 5000 });

    await applyStatuses(page, [{ ...status, state: 'RemoteOnly', generation: 5 }]);
    await expect(state).toHaveText('RemoteOnly', { timeout: 5000 });
  });

  test('refreshes automatically without clicking refresh', async ({ page }) => {
    await openMockPanel(page);
    // Deliberately no `refresh()` call: the polling loop must pick this up.
    await page.evaluate((next: PanelStatus[]) => {
      const panel = (window as Window & { __statusPanel?: StatusPanelMock }).__statusPanel;
      if (!panel) return;
      panel.setStatuses(next);
    }, [{ path: '/mnt/photos/auto.jpg', state: 'LocalAvailable', generation: 7 }] as PanelStatus[]);

    await expect(
      page.getByTestId('status-panel').getByTestId('status-state'),
    ).toHaveText('LocalAvailable', { timeout: 6000 });
  });

  test('keeps ping clickable while a delayed refresh is in flight', async ({ page }) => {
    await openMockPanel(page);
    await applyStatuses(page, [
      { path: '/mnt/photos/offline.jpg', state: 'Unavailable', generation: 6 },
    ]);

    // Deliberately do not await the refresh: the ping interaction must happen
    // while the 5000 ms delay is still pending.
    const startedAt = Date.now();
    const refresh = page.evaluate(async (delayMs: number) => {
      const panel = (window as Window & { __statusPanel?: StatusPanelMock }).__statusPanel;
      if (!panel) return;
      panel.setDelay(delayMs);
      await panel.refresh();
    }, 5000);

    const busy = page.getByTestId('status-busy');
    await expect(busy).toBeVisible({ timeout: 1000 });
    await expect(busy).toHaveText('Atualizando…', { timeout: 1000 });
    const ping = page.getByTestId('ping');
    await ping.click();
    await expect(page.getByTestId('ping-count')).toHaveText('1', { timeout: 1000 });
    await expect(page.getByTestId('status-busy')).toBeVisible();
    expect(Date.now() - startedAt).toBeLessThan(5000);
    await refresh;
    await expect(page.getByTestId('status-busy')).toBeHidden();
  });

  test('degrades to an explicit error and recovers after a retry', async ({ page }) => {
    await openMockPanel(page);
    const panel = page.getByTestId('status-panel');
    await applyStatuses(page, [
      { path: '/mnt/photos/sync.jpg', state: 'LocalAvailable', generation: 8 },
    ]);
    await expect(panel.getByTestId('status-tile')).toHaveCount(1, { timeout: 5000 });

    await page.evaluate(async () => {
      const mock = (window as Window & { __statusPanel?: StatusPanelMock }).__statusPanel;
      if (!mock) return;
      mock.setFailure('RC indisponível');
      try {
        await mock.refresh();
      } catch {
        // The failing query is expected; the panel must expose the error state.
      }
    });

    await expect(page.getByTestId('status-error')).toContainText('RC indisponível', {
      timeout: 5000,
    });
    await expect(panel.getByTestId('status-tile')).toHaveCount(0);

    await page.evaluate((next: PanelStatus[]) => {
      const mock = (window as Window & { __statusPanel?: StatusPanelMock }).__statusPanel;
      if (!mock) return;
      mock.setFailure(null);
      mock.setStatuses(next);
    }, [
      { path: '/mnt/photos/sync.jpg', state: 'LocalAvailable', generation: 9 },
    ] as PanelStatus[]);

    await page.getByTestId('status-retry').click();
    await expect(panel.getByTestId('status-tile')).toHaveCount(1, { timeout: 5000 });
    await expect(panel.getByTestId('status-state')).toHaveText('LocalAvailable', {
      timeout: 5000,
    });
    await expect(page.getByTestId('status-error')).toHaveCount(0);
  });

  test('moves focus to the retry action on failure and back to the heading on recovery', async ({
    page,
  }) => {
    await openMockPanel(page);
    const panel = page.getByTestId('status-panel');
    await applyStatuses(page, [
      { path: '/mnt/photos/focus.jpg', state: 'LocalAvailable', generation: 3 },
    ]);
    await page.getByTestId('filter-all').focus();
    await expect(page.getByTestId('filter-all')).toBeFocused();

    await page.evaluate(async () => {
      const mock = (window as Window & { __statusPanel?: StatusPanelMock }).__statusPanel;
      if (!mock) return;
      mock.setFailure('RC indisponível');
      try {
        await mock.refresh();
      } catch {
        // The failing query is expected; the panel must expose the error state.
      }
    });

    await expect(page.getByTestId('status-error')).toBeVisible({ timeout: 5000 });
    await expect(page.getByTestId('status-retry')).toBeFocused();

    await page.evaluate(() => {
      const mock = (window as Window & { __statusPanel?: StatusPanelMock }).__statusPanel;
      if (!mock) return;
      mock.setFailure(null);
      mock.setStatuses([{ path: '/mnt/photos/focus.jpg', state: 'LocalAvailable', generation: 4 }]);
    });
    await page.getByTestId('status-retry').click();
    await expect(page.getByTestId('status-heading')).toBeFocused({ timeout: 5000 });
    await expect(panel.getByTestId('status-tile')).toHaveCount(1, { timeout: 5000 });
  });

  test('does not steal focus from an input outside the panel', async ({ page }) => {
    await openMockPanel(page);
    await applyStatuses(page, [
      { path: '/mnt/photos/typing.jpg', state: 'LocalAvailable', generation: 3 },
    ]);
    const input = page.getByTestId('path-input');
    await input.focus();
    await expect(input).toBeFocused();

    await page.evaluate(async () => {
      const mock = (window as Window & { __statusPanel?: StatusPanelMock }).__statusPanel;
      if (!mock) return;
      mock.setFailure('RC indisponível');
      try {
        await mock.refresh();
      } catch {
        // Expected: the store records the failure without moving the caret.
      }
    });

    await expect(page.getByTestId('status-error')).toBeVisible({ timeout: 5000 });
    await expect(input).toBeFocused();
  });
});
