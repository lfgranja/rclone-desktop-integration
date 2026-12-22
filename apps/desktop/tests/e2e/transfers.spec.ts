import { expect, test, type Page } from '@playwright/test';

interface TransfersPanelMock {
  setHistory(history: unknown[]): void;
  setActionFailure(message: string | null): void;
  actionCalls(): { reset: number; unmountAll: number };
}

const historyItem = {
  name: 'a.bin',
  size: 6,
  bytes: 6,
  error: '',
  what: 'transferring',
  group: 'job/1',
  srcFs: null,
  dstFs: null,
};

async function openMockPanel(page: Page): Promise<void> {
  await page.goto('/?mock=1');
  await page.waitForFunction(() =>
    Boolean((window as Window & { __transfersPanel?: unknown }).__transfersPanel),
  );
}

function panelMock(page: Page) {
  return page.getByTestId('transfers-panel');
}

test.describe('transfers history (spec 016)', () => {
  test('shows the daemon history and resets it only after confirmation', async ({ page }) => {
    await openMockPanel(page);
    await page.evaluate((item) => {
      const panel = (window as Window & { __transfersPanel?: TransfersPanelMock })
        .__transfersPanel;
      panel?.setHistory([item]);
    }, historyItem);

    const panel = panelMock(page);
    await expect(panel.getByTestId('transfer-history')).toContainText('a.bin', {
      timeout: 10000,
    });

    await panel.getByTestId('reset-stats').click();
    await expect(panel.getByTestId('reset-stats')).toHaveText('Confirmar reset?');
    const armed = await page.evaluate(() => {
      const p = (window as Window & { __transfersPanel?: TransfersPanelMock }).__transfersPanel;
      return p?.actionCalls() ?? { reset: -1, unmountAll: -1 };
    });
    expect(armed.reset).toBe(0);
    await panel.getByTestId('reset-stats').click();
    await expect(panel.getByTestId('transfer-history-empty')).toBeVisible({ timeout: 10000 });
  });

  test('keeps the action error visible instead of pretending success', async ({ page }) => {
    await openMockPanel(page);
    await page.evaluate(() => {
      const panel = (window as Window & { __transfersPanel?: TransfersPanelMock })
        .__transfersPanel;
      panel?.setActionFailure('unable to unmount all remotes');
    });

    const panel = panelMock(page);
    await panel.getByTestId('unmount-all').click();
    await panel.getByTestId('unmount-all').click();
    await expect(panel.getByTestId('transfer-action-error')).toContainText(
      'unable to unmount all remotes',
    );
  });

  test('applies a bandwidth limit through the panel', async ({ page }) => {
    await openMockPanel(page);
    const panel = panelMock(page);
    await expect(panel.getByTestId('bandwidth-current')).toContainText('sem limite', {
      timeout: 10000,
    });

    await panel.getByTestId('bandwidth-input').fill('1M');
    await panel.getByTestId('bandwidth-apply').click();

    await expect(panel.getByTestId('bandwidth-current')).toContainText('1M');
  });
});
