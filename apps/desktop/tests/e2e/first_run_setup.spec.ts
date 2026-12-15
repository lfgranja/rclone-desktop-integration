import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';

interface SetupPanelHandle {
  setDiagnostics(diagnostics: unknown): void;
  refresh(): Promise<void>;
}

const READY_PAYLOAD = {
  ready: true,
  family: 'fedora',
  checks: [
    { id: 'rclone_binary', status: 'ok' },
    { id: 'credential_env', status: 'ok' },
    { id: 'credential_file', status: 'ok' },
    { id: 'endpoint', status: 'ok' },
    { id: 'daemon_port', status: 'accepting' },
  ],
};

async function openSetupPanel(page: Page): Promise<void> {
  await page.goto('/?mock=1&setup=1');
  await page.waitForFunction(() =>
    Boolean((window as Window & { __setupPanel?: unknown }).__setupPanel),
  );
}

test.describe('first-run setup diagnostics (mock client)', () => {
  test('shows missing preconditions with external commands, then ready on recheck', async ({
    page,
  }) => {
    await openSetupPanel(page);

    await expect(page.getByTestId('first-run-setup')).toBeVisible();
    await expect(page.getByTestId('first-run-setup-checks')).toContainText(
      'Variável RCLONE_CREDENTIAL_ROOT',
    );
    await expect(page.getByTestId('first-run-setup')).toContainText('sudo dnf install rclone');
    await expect(page.getByTestId('first-run-setup')).toContainText('chmod 600');

    // The terminal fix is simulated by flipping the deterministic mock;
    // "Verificar de novo" must then show the ready orientation in-place.
    await page.evaluate((payload) => {
      const handle = (window as Window & { __setupPanel?: SetupPanelHandle }).__setupPanel;
      handle?.setDiagnostics(payload);
    }, READY_PAYLOAD);
    await page.getByTestId('first-run-setup-recheck').click();

    await expect(page.getByTestId('first-run-setup-ready')).toBeVisible();
    await expect(page.getByTestId('first-run-setup')).toContainText('Feche e reabra o app');
  });

  test('setup surface has no axe violations', async ({ page }) => {
    await openSetupPanel(page);
    await page.getByTestId('first-run-setup-checks').waitFor();

    const results = await new AxeBuilder({ page }).analyze();
    const summary = results.violations
      .map((v) => `${v.impact ?? 'unknown'} ${v.id} x${v.nodes.length}`)
      .join('; ');
    expect(results.violations, `violations: ${summary || 'none'}`).toEqual([]);
  });
});
