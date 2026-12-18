import { expect, test } from '@playwright/test';

interface RemotesPanelMock {
  setWizardFailure(code: string | null): void;
}

test('a busy OAuth port is named with guidance instead of a generic transport error', async ({
  page,
}) => {
  await page.goto('/?mock=1');
  await page.waitForFunction(() =>
    Boolean((window as Window & { __remotesPanel?: unknown }).__remotesPanel),
  );
  await page.evaluate(() => {
    (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel?.setWizardFailure(
      'oauth_port_unavailable',
    );
  });

  await page.getByTestId('remote-name').fill('gdrive-port-test');
  await page.getByTestId('remote-provider').fill('drive');
  await page.getByTestId('remote-oauth-start').click();

  const error = page.getByTestId('remote-oauth-error');
  await expect(error).toBeVisible();
  await expect(error).toContainText('53682');
  await expect(error).toContainText('fallback manual');
});
