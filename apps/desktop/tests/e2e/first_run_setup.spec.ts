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
      'Raiz da credencial resolvida',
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

  test('keeps the diagnostics panel out of the rail track and centered', async ({ page }) => {
    for (const width of [1160, 800]) {
      await page.setViewportSize({ width, height: 928 });
      await openSetupPanel(page);
      // clientWidth excludes a classic scrollbar, so the symmetry check is not
      // shifted by the panel being taller than the viewport.
      const clientWidth = await page.evaluate(() => document.documentElement.clientWidth);

      const box = await page.locator('main.workspace--setup').boundingBox();
      if (!box) throw new Error('workspace--setup not rendered');

      // Regression: the ≤1180px media rule redefined `.frame` after
      // `.frame--setup` and squeezed the pre-flight into the 248px rail track.
      expect(box.width, `workspace width at ${width}px`).toBeGreaterThan(600);
      // The design cap is 46rem (736px): an upper bound catches a full-bleed
      // regression that the symmetry check alone would accept.
      expect(box.width, `workspace max width at ${width}px`).toBeLessThanOrEqual(737);
      const rightMargin = clientWidth - box.x - box.width;
      expect(Math.abs(box.x - rightMargin), `centering at ${width}px`).toBeLessThanOrEqual(2);
    }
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

  test('fixes the core preconditions entirely from the GUI (mock actions)', async ({ page }) => {
    await openSetupPanel(page);

    await page.getByTestId('first-run-setup-action-binary').click();
    await expect(page.getByTestId('first-run-setup-action-binary')).toHaveCount(0);

    await page.getByTestId('first-run-setup-action-credential').click();
    // Credential + endpoint now hold: the ready orientation offers the
    // supervised daemon start while the port still refuses.
    await expect(page.getByTestId('first-run-setup-ready')).toBeVisible();
    await page.getByTestId('first-run-setup-action-daemon-start').click();

    await expect(page.getByTestId('first-run-setup-action-daemon-start')).toHaveCount(0);
    await expect(page.getByTestId('first-run-setup')).toContainText('Tudo pronto');
    await expect(page.getByTestId('first-run-setup-action-error')).toHaveCount(0);
  });
});
