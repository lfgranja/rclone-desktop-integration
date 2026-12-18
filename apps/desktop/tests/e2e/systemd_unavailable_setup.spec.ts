import { expect, test } from '@playwright/test';

interface SetupPanelMock {
  setDiagnostics(diagnostics: unknown): void;
  refresh(): Promise<void>;
}

test('systemd unavailable: no doomed daemon action, manual path copyable', async ({ page }) => {
  await page.goto('/?mock=1&setup=1');
  await page.waitForFunction(() =>
    Boolean((window as Window & { __setupPanel?: unknown }).__setupPanel),
  );

  await page.evaluate(async () => {
    const panel = (window as Window & { __setupPanel?: SetupPanelMock }).__setupPanel;
    panel?.setDiagnostics({
      ready: false,
      family: 'fedora',
      checks: [
        { id: 'rclone_binary', status: 'ok' },
        { id: 'credential_env', status: 'ok' },
        { id: 'credential_file', status: 'ok' },
        { id: 'endpoint', status: 'ok' },
        { id: 'daemon_port', status: 'refused' },
        { id: 'systemd', status: 'unavailable' },
      ],
    });
    await panel?.refresh();
  });

  await expect(page.getByTestId('first-run-setup-checks')).toBeVisible();
  await expect(page.getByText('Systemd de usuário')).toBeVisible();
  await expect(page.getByText('Indisponível')).toBeVisible();
  // The doomed action is not offered, and the manual command stays available.
  await expect(page.getByTestId('first-run-setup-action-daemon-start')).toHaveCount(0);
  await expect(page.getByTestId('first-run-setup-copy').first()).toBeVisible();
});
