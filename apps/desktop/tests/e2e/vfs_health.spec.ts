import { expect, test, type Page } from '@playwright/test';

interface VfsHealthEntry {
  fs: string;
  mountPoint: string;
  cache: Record<string, unknown>;
  disk: Record<string, unknown>;
}

interface VfsHealthPanelMock {
  setEntries(entries: VfsHealthEntry[]): void;
  setFailure(message: string | null): void;
  setDelay(ms: number): void;
  refresh(): Promise<void>;
}

async function openMockPanel(page: Page): Promise<void> {
  await page.goto('/?mock=1');
  await page.waitForFunction(() =>
    Boolean((window as Window & { __vfsHealth?: unknown }).__vfsHealth),
  );
}

async function applyEntries(page: Page, entries: VfsHealthEntry[]): Promise<void> {
  await page.evaluate(async (next: VfsHealthEntry[]) => {
    const panel = (window as Window & { __vfsHealth?: VfsHealthPanelMock }).__vfsHealth;
    if (!panel) return;
    panel.setEntries(next);
    await panel.refresh();
  }, entries);
}

test.describe('vfs health panel (mock client)', () => {
  test('renders honest labels per mount', async ({ page }) => {
    await openMockPanel(page);
    await applyEntries(page, [
      {
        fs: 'gdrive:',
        mountPoint: '/mnt/g',
        cache: {
          kind: 'active',
          cacheMode: 'writes',
          bytesUsed: 2048,
          maxSize: 4096,
          files: 3,
          erroredFiles: 1,
          uploadsQueued: 2,
          uploadsInProgress: 1,
          outOfSpace: true,
        },
        disk: { kind: 'measured', free: 1024, available: 512, total: 4096 },
      },
      { fs: 'onedrive:', mountPoint: '/mnt/o', cache: { kind: 'off' }, disk: { kind: 'notCached' } },
      {
        fs: 'dropbox:',
        mountPoint: '/mnt/d',
        cache: { kind: 'ambiguous' },
        disk: { kind: 'unavailable' },
      },
      {
        fs: 's3:',
        mountPoint: '/mnt/s',
        cache: { kind: 'unavailable' },
        disk: { kind: 'unavailable' },
      },
    ]);

    const panel = page.getByTestId('vfs-health-panel');
    const entries = panel.getByTestId('vfs-health-entry');
    await expect(entries).toHaveCount(4, { timeout: 5000 });
    await expect(entries.nth(0)).toContainText('2.0 KiB de 4.0 KiB (estimativa do cleaner)');
    await expect(entries.nth(0)).toContainText('cache sem espaço');
    await expect(entries.nth(0)).toContainText('1 com erro');
    await expect(entries.nth(1)).toContainText('sem cache em disco');
    await expect(entries.nth(2)).toContainText('ambíguo');
    await expect(entries.nth(3)).toContainText('indisponível');
  });

  test('clears entries and shows the error when the query fails', async ({ page }) => {
    await openMockPanel(page);
    await page.evaluate(async () => {
      const panel = (window as Window & { __vfsHealth?: VfsHealthPanelMock }).__vfsHealth;
      if (!panel) return;
      panel.setFailure('daemon fora');
      try {
        await panel.refresh();
      } catch {
        // the panel surfaces the failure through the store
      }
    });

    const panel = page.getByTestId('vfs-health-panel');
    await expect(panel.getByRole('alert')).toHaveText('daemon fora');
    await expect(panel.getByTestId('vfs-health-entry')).toHaveCount(0);
  });
});
