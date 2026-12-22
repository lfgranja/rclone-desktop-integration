import { expect, test, type Page } from '@playwright/test';

type RemoteLifecycle = 'Invalid' | 'Connected' | 'Disconnected';

interface RemoteLifecycleEntry {
  name: string;
  lifecycle: RemoteLifecycle;
}

interface RemotesPanelMock {
  setRemotes(remotes: RemoteLifecycleEntry[]): void;
  setDelay(ms: number): void;
  setRemoveFailure(message: string | null): void;
  setCreateFailure(message: string | null): void;
  setUpdateFailure(message: string | null): void;
  setConnectFailure(message: string | null): void;
  setMountOptions(schema: unknown): void;
  setProviderSchema(schema: unknown): void;
  lastCreated(): { name: string; provider: string; parameters: Record<string, string> } | null;
  lastSelections(): { block: 'vfs' | 'mount'; field: string; value: string }[];
  setUnmountQueue(entries: unknown): void;
  expiryCalls(): number[];
  setMountProfile(profile: { remote: string; desired: boolean; updatedAt: number }[]): void;
  setReconcileOutcomes(outcomes: { remote: string; outcome: string }[]): void;
  reconcile(): Promise<void>;
  setEntries(entries: unknown): void;
  operationCalls(): string[];
  setCheckReport(report: unknown): void;
  setToolsFailure(message: string | null): void;
  setDisconnectFailure(message: string | null): void;
  refresh(): Promise<void>;
  remove(name: string): Promise<void>;
  connect(name: string): Promise<void>;
  disconnect(name: string): Promise<void>;
}

async function applyRemotes(page: Page, entries: RemoteLifecycleEntry[]): Promise<void> {
  await page.evaluate(async (next: RemoteLifecycleEntry[]) => {
    const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
    if (!panel) return;
    panel.setRemotes(next);
    await panel.refresh();
  }, entries);
}

async function openMockPanel(page: Page): Promise<void> {
  await page.goto('/?mock=1');
  await page.waitForFunction(() =>
    Boolean((window as Window & { __remotesPanel?: unknown }).__remotesPanel),
  );
}

test.describe('remotes panel (mock client)', () => {
  test('renders lifecycle badges and updates them without a reload', async ({ page }) => {
    await openMockPanel(page);
    await applyRemotes(page, [
      { name: 'alpha', lifecycle: 'Connected' },
      { name: 's3', lifecycle: 'Disconnected' },
    ]);

    const panel = page.getByTestId('remotes-panel');
    const badges = panel.getByTestId('remote-lifecycle');
    await expect(badges).toHaveCount(2, { timeout: 5000 });

    await expect(badges.nth(0)).toHaveText('conectado');
    await expect(badges.nth(0)).toHaveAttribute('data-lifecycle', 'Connected');
    await expect(badges.nth(0)).toHaveAttribute('data-tone', 'success');

    await expect(badges.nth(1)).toHaveText('desconectado');
    await expect(badges.nth(1)).toHaveAttribute('data-lifecycle', 'Disconnected');
    await expect(badges.nth(1)).toHaveAttribute('data-tone', 'warning');

    await applyRemotes(page, [
      { name: 'alpha', lifecycle: 'Invalid' },
      { name: 's3', lifecycle: 'Disconnected' },
    ]);

    await expect(badges.nth(0)).toHaveText('inválido');
    await expect(badges.nth(0)).toHaveAttribute('data-lifecycle', 'Invalid');
    await expect(badges.nth(0)).toHaveAttribute('data-tone', 'danger');
    await expect(panel).toContainText('alpha');
    await expect(panel).toContainText('s3');
  });

  test('loads configured remotes without a manual refresh', async ({ page }) => {
    await openMockPanel(page);
    await page.evaluate(() => {
      const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
      panel?.setRemotes([{ name: 'auto', lifecycle: 'Connected' }]);
    });

    await expect(page.getByTestId('remote-lifecycle')).toHaveText('conectado', {
      timeout: 7000,
    });
  });

  test('creates a remote without a reload', async ({ page }) => {
    await openMockPanel(page);

    const panel = page.getByTestId('remotes-panel');
    await expect(panel.getByTestId('remote-item')).toHaveCount(0);

    await page.getByTestId('remote-name').fill('gama');
    await page.getByTestId('remote-provider').fill('local');
    await page.getByTestId('remote-params').fill('nounc=true');
    await page.getByTestId('remote-create-submit').click();

    await expect(panel.getByTestId('remote-item')).toHaveCount(1);
    await expect(panel).toContainText('gama');
    await expect(panel.getByTestId('remote-lifecycle')).toHaveText('desconectado');
    await expect(page.getByTestId('remote-name')).toHaveValue('');
    await expect(page.getByTestId('remote-provider')).toHaveValue('');
    await expect(page.getByTestId('remote-params')).toHaveValue('');
  });

  test('surfaces the creation error and adds no row', async ({ page }) => {
    await openMockPanel(page);

    await page.evaluate(() => {
      const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
      panel?.setCreateFailure('unable to create rclone remote');
    });

    const panel = page.getByTestId('remotes-panel');
    await page.getByTestId('remote-name').fill('gama');
    await page.getByTestId('remote-provider').fill('local');
    await page.getByTestId('remote-create-submit').click();

    await expect(page.getByTestId('remotes-create-error')).toBeVisible();
    await expect(page.getByTestId('remotes-create-error')).toHaveText(
      'unable to create rclone remote',
    );
    await expect(panel.getByTestId('remote-item')).toHaveCount(0);
  });

  test('removes a remote after confirming the dialog', async ({ page }) => {
    await openMockPanel(page);
    await applyRemotes(page, [
      { name: 'alpha', lifecycle: 'Connected' },
      { name: 's3', lifecycle: 'Disconnected' },
    ]);

    const panel = page.getByTestId('remotes-panel');
    await expect(panel.getByTestId('remote-item')).toHaveCount(2, { timeout: 5000 });

    const messages: string[] = [];
    page.on('dialog', (dialog) => {
      messages.push(dialog.message());
      void dialog.accept();
    });
    await page.getByTestId('remote-remove').first().click();

    await expect(panel.getByTestId('remote-item')).toHaveCount(1);
    await expect(panel).not.toContainText('alpha');
    await expect(panel).toContainText('s3');
    expect(messages).toHaveLength(1);
    expect(messages[0]).toContain('alpha');
  });

  test('keeps the remote when the confirm dialog is dismissed', async ({ page }) => {
    await openMockPanel(page);
    await applyRemotes(page, [
      { name: 'alpha', lifecycle: 'Connected' },
      { name: 's3', lifecycle: 'Disconnected' },
    ]);

    const panel = page.getByTestId('remotes-panel');
    await expect(panel.getByTestId('remote-item')).toHaveCount(2, { timeout: 5000 });

    const messages: string[] = [];
    page.on('dialog', (dialog) => {
      messages.push(dialog.message());
      void dialog.dismiss();
    });
    await page.getByTestId('remote-remove').first().click();

    expect(messages).toHaveLength(1);
    expect(messages[0]).toContain('alpha');
    await expect(panel.getByTestId('remote-item')).toHaveCount(2);
    await expect(panel).toContainText('alpha');
    await expect(panel.getByTestId('remotes-remove-error')).toHaveCount(0);
  });

  test('keeps the remote and surfaces the error when removal fails', async ({ page }) => {
    await openMockPanel(page);
    await applyRemotes(page, [{ name: 'alpha', lifecycle: 'Connected' }]);

    const panel = page.getByTestId('remotes-panel');
    await expect(panel.getByTestId('remote-item')).toHaveCount(1, { timeout: 5000 });

    await page.evaluate(() => {
      const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
      panel?.setRemoveFailure('falha ao remover');
    });

    page.on('dialog', (dialog) => dialog.accept());
    await page.getByTestId('remote-remove').first().click();

    await expect(panel.getByTestId('remotes-remove-error')).toHaveText('falha ao remover');
    await expect(panel.getByTestId('remote-item')).toHaveCount(1);
    await expect(panel).toContainText('alpha');

    // The removal error must outlive the 2 s lifecycle poll.
    await page.waitForTimeout(2600);
    await expect(panel.getByTestId('remotes-remove-error')).toHaveText('falha ao remover');
    await expect(panel.getByTestId('remote-item')).toHaveCount(1);
  });

  test('edits a remote without a reload', async ({ page }) => {
    await openMockPanel(page);
    await applyRemotes(page, [{ name: 'alpha', lifecycle: 'Connected' }]);

    const panel = page.getByTestId('remotes-panel');
    await expect(panel.getByTestId('remote-item')).toHaveCount(1, { timeout: 5000 });

    await page.getByTestId('remote-edit').first().click();
    await expect(page.getByTestId('remote-edit-params')).toBeVisible();
    await page.getByTestId('remote-edit-params').fill('nounc=true');
    await page.getByTestId('remote-edit-submit').click();

    await expect(page.getByTestId('remotes-update-error')).toHaveCount(0);
    await expect(page.getByTestId('remote-edit-params')).toHaveCount(0);
    await expect(panel.getByTestId('remote-item')).toHaveCount(1);
    await expect(panel).toContainText('alpha');
  });

  test('surfaces the update error while keeping the row', async ({ page }) => {
    await openMockPanel(page);
    await applyRemotes(page, [{ name: 'alpha', lifecycle: 'Connected' }]);

    const panel = page.getByTestId('remotes-panel');
    await expect(panel.getByTestId('remote-item')).toHaveCount(1, { timeout: 5000 });

    await page.evaluate(() => {
      const panelMock = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
      panelMock?.setUpdateFailure('unable to update rclone remote');
    });

    await page.getByTestId('remote-edit').first().click();
    await page.getByTestId('remote-edit-params').fill('nounc=true');
    await page.getByTestId('remote-edit-submit').click();

    await expect(page.getByTestId('remotes-update-error')).toHaveText(
      'unable to update rclone remote',
    );
    await expect(panel.getByTestId('remote-item')).toHaveCount(1);
    await expect(panel).toContainText('alpha');
  });

  test('keeps the remote name readable and the actions grouped at a narrow width', async ({
    page,
  }) => {
    await page.setViewportSize({ width: 320, height: 800 });
    await openMockPanel(page);
    await applyRemotes(page, [{ name: 'alpha', lifecycle: 'Connected' }]);

    const item = page.getByTestId('remote-item').first();
    await expect(item).toHaveCount(1, { timeout: 5000 });

    const name = item.getByTestId('remote-name-text');
    const edit = item.getByTestId('remote-edit');
    const remove = item.getByTestId('remote-remove');

    // The name must not collapse to a sliver when the actions share the row.
    const nameBox = await name.boundingBox();
    expect(nameBox).not.toBeNull();
    expect(nameBox!.width).toBeGreaterThanOrEqual(40);
    await expect(name).toHaveText('alpha');

    // Actions stay together: same row, remove to the right of edit.
    const editBox = await edit.boundingBox();
    const removeBox = await remove.boundingBox();
    expect(editBox).not.toBeNull();
    expect(removeBox).not.toBeNull();
    expect(Math.abs(editBox!.y - removeBox!.y)).toBeLessThan(2);
    expect(removeBox!.x).toBeGreaterThan(editBox!.x);

    // The row must not overflow horizontally.
    const overflow = await item.evaluate((element) => element.scrollWidth - element.clientWidth);
    expect(overflow).toBeLessThanOrEqual(1);
  });

  test('connects a disconnected remote and refreshes lifecycle', async ({ page }) => {
    await openMockPanel(page);
    await applyRemotes(page, [{ name: 's3', lifecycle: 'Disconnected' }]);

    const panel = page.getByTestId('remotes-panel');
    await panel.getByTestId('remote-connect').click();

    await expect(panel.getByTestId('remote-lifecycle')).toHaveText('conectado');
    await expect(page.getByTestId('remote-disconnect')).toBeVisible();
  });

  test('disconnects a connected remote and refreshes lifecycle', async ({ page }) => {
    await openMockPanel(page);
    await applyRemotes(page, [{ name: 's3', lifecycle: 'Connected' }]);

    const panel = page.getByTestId('remotes-panel');
    await panel.getByTestId('remote-disconnect').click();

    await expect(panel.getByTestId('remote-lifecycle')).toHaveText('desconectado');
    await expect(page.getByTestId('remote-connect')).toBeVisible();
  });

  test('shows a fixed mount error when connect fails', async ({ page }) => {
    await openMockPanel(page);
    await applyRemotes(page, [{ name: 's3', lifecycle: 'Disconnected' }]);
    await page.evaluate(() => {
      window.__remotesPanel?.setConnectFailure('unable to mount rclone remote');
    });

    const panel = page.getByTestId('remotes-panel');
    await panel.getByTestId('remote-connect').click();

    await expect(page.getByTestId('remotes-mount-error')).toHaveText(
      'unable to mount rclone remote',
    );
    await expect(panel.getByTestId('remote-lifecycle')).toHaveText('desconectado');
  });

  test('runs the OAuth wizard entirely from the GUI (mock flow)', async ({ page }) => {
    await openMockPanel(page);
    await applyRemotes(page, []);

    await page.getByTestId('remote-name').fill('drive-wiz');
    await page.getByTestId('remote-provider').fill('drive');
    await expect(page.getByTestId('remote-oauth-wizard')).toBeVisible();
    await expect(page.getByTestId('remote-oauth-wizard')).toContainText('client_id');

    await page.getByTestId('remote-oauth-start').click();
    await expect(page.getByTestId('remote-oauth-waiting')).toBeVisible();
    await page.getByTestId('remote-oauth-open').click();

    // Mock completes on the second status poll (component polls every 2s).
    await expect(page.getByTestId('remote-oauth-done')).toBeVisible({ timeout: 10000 });
    await expect(page.getByTestId('remotes-panel')).toContainText('drive-wiz');
  });

  test('mounts with options from the dialog', async ({ page }) => {
    await openMockPanel(page);
    await applyRemotes(page, [{ name: 'alpha', lifecycle: 'Disconnected' }]);
    await page.evaluate(() => {
      const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
      panel?.setMountOptions({
        vfs: [
          {
            name: 'vfs-cache-mode',
            fieldName: 'CacheMode',
            kind: 'enum',
            default: 'off',
            help: 'Cache mode',
            advanced: false,
            examples: ['off', 'writes'],
          },
        ],
        mount: [
          {
            name: 'read-only',
            fieldName: 'ReadOnly',
            kind: 'bool',
            default: 'false',
            help: 'Mount read only',
            advanced: false,
            examples: [],
          },
        ],
      });
    });

    await page.getByTestId('remote-options').first().click();
    const dialog = page.getByTestId('mount-options');
    await expect(dialog.getByTestId('mount-option-CacheMode')).toBeVisible();
    await dialog.getByTestId('mount-option-CacheMode').selectOption('writes');
    await dialog.getByTestId('mount-option-ReadOnly').selectOption('true');
    await dialog.getByTestId('mount-with-options').click();

    await expect(page.getByTestId('remote-lifecycle')).toHaveText('conectado');
    await expect(page.getByTestId('mount-options')).toHaveCount(0);
    const selections = await page.evaluate(() => {
      const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
      return panel?.lastSelections() ?? [];
    });
    expect(selections).toEqual([
      { block: 'vfs', field: 'CacheMode', value: 'writes' },
      { block: 'mount', field: 'ReadOnly', value: 'true' },
    ]);
  });

  test('warns before unmounting pending uploads and drains on request', async ({ page }) => {
    await openMockPanel(page);
    await applyRemotes(page, [{ name: 'alpha', lifecycle: 'Connected' }]);
    await page.evaluate(() => {
      const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
      panel?.setUnmountQueue([
        {
          fs: 'alpha:/mnt/rclone/alpha',
          mountPoint: '/mnt/rclone/alpha',
          observable: true,
          itemCount: 1,
          totalBytes: 6,
          items: [{ id: 1, name: 'a.txt', size: 6, tries: 0, uploading: false }],
        },
      ]);
    });

    await page.getByTestId('remote-disconnect').first().click();
    await expect(page.getByTestId('unmount-queue')).toBeVisible();
    await expect(page.getByTestId('unmount-queue-summary')).toContainText('1 item(ns)');

    await page.getByTestId('unmount-queue-wait').click();
    await expect(page.getByTestId('unmount-queue')).toHaveCount(0, { timeout: 10000 });
    await expect(page.getByTestId('remote-lifecycle')).toHaveText('desconectado');
    const calls = await page.evaluate(() => {
      const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
      return panel?.expiryCalls() ?? [];
    });
    expect(calls).toEqual([1]);
  });

  test('shows the mount profile and the reconciliation outcomes', async ({ page }) => {
    await openMockPanel(page);
    await page.evaluate(() => {
      const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
      panel?.setMountProfile([{ remote: 'alpha', desired: true, updatedAt: 1 }]);
      panel?.setReconcileOutcomes([{ remote: 'alpha', outcome: 'mounted' }]);
    });
    await page.evaluate(async () => {
      const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
      await panel?.reconcile();
    });

    await expect(page.getByTestId('mount-profile-item')).toContainText('alpha');
    await expect(page.getByTestId('mount-reconcile-outcome')).toContainText('alpha: mounted');
  });

  test('renders the provider options and sends the typed parameters', async ({ page }) => {
    await openMockPanel(page);
    await applyRemotes(page, []);
    await page.evaluate(() => {
      const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
      panel?.setProviderSchema({
        name: 's3',
        prefix: 's3',
        options: [
          { name: 'provider', kind: 'enum', required: false, advanced: false, sensitive: false, default: '', help: '', examples: ['AWS', 'Minio'] },
          { name: 'access_key_id', kind: 'string', required: true, advanced: false, sensitive: false, default: '', help: '', examples: [] },
        ],
      });
    });

    await page.getByTestId('remote-provider').fill('s3');
    await page.getByTestId('remote-provider').dispatchEvent('change');
    await expect(page.getByTestId('provider-option-provider')).toBeVisible();
    await page.getByTestId('provider-option-provider').selectOption('AWS');

    await page.getByTestId('remote-name').fill('typed');
    await page.getByTestId('provider-option-access_key_id').fill('KEY');
    await page.getByTestId('remote-create-submit').click();
    await expect(page.getByTestId('remotes-panel')).toContainText('typed');
    const created = await page.evaluate(() => {
      const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
      return panel?.lastCreated() ?? null;
    });
    expect(created?.parameters).toEqual({ provider: 'AWS', access_key_id: 'KEY' });
  });

  test('browses a remote and confirms a delete', async ({ page }) => {
    await openMockPanel(page);
    await applyRemotes(page, [{ name: 'alpha', lifecycle: 'Disconnected' }]);
    await page.evaluate(() => {
      const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
      panel?.setEntries([{ path: 'a.txt', name: 'a.txt', size: 6, isDir: false }]);
    });

    await page.getByTestId('remote-browse').first().click();
    await expect(page.getByTestId('browser-entry')).toContainText('a.txt');

    await page.getByTestId('browser-delete').click();
    await expect(page.getByTestId('browser-delete')).toHaveText('Confirmar apagar?');
    const armed = await page.evaluate(() => {
      const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
      return panel?.operationCalls() ?? [];
    });
    expect(armed.some((call) => call.startsWith('delete:'))).toBe(false);

    await page.getByTestId('browser-delete').click();
    const executed = await page.evaluate(() => {
      const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
      return panel?.operationCalls() ?? [];
    });
    expect(executed).toContain('delete:a.txt');
  });

  test('runs the read-only tools and confirms a link revoke', async ({ page }) => {
    await openMockPanel(page);
    await applyRemotes(page, [{ name: 'alpha', lifecycle: 'Disconnected' }]);
    await page.evaluate(() => {
      const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
      panel?.setCheckReport({
        hashType: 'md5',
        success: true,
        status: '0 differences found',
        differ: [],
        missingOnSrc: [],
        missingOnDst: [],
        errors: [],
      });
    });

    await page.getByTestId('remote-tools').first().click();
    await page.getByTestId('tools-path').fill('src');
    await page.getByTestId('tools-verify').click();
    await expect(page.getByTestId('tools-check')).toContainText('0 differences found');

    await page.getByTestId('tools-revoke').click();
    await expect(page.getByTestId('tools-revoke')).toHaveText('Confirmar revogar?');
    const armed = await page.evaluate(() => {
      const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
      return panel?.operationCalls() ?? [];
    });
    expect(armed).not.toContain('revoke-link');
    await page.getByTestId('tools-revoke').click();
    const executed = await page.evaluate(() => {
      const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
      return panel?.operationCalls() ?? [];
    });
    expect(executed).toContain('revoke-link');
  });
});
