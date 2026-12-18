import { expect, test } from '@playwright/test';

interface RemotesPanelMock {
  setWizardFailure(code: string | null): void;
  setOpenFailure(code: string | null): void;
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

test('a failed browser open keeps the authorization URL copyable with guidance', async ({
  page,
}) => {
  await page.goto('/?mock=1');
  await page.waitForFunction(() =>
    Boolean((window as Window & { __remotesPanel?: unknown }).__remotesPanel),
  );

  await page.getByTestId('remote-name').fill('gdrive-open-test');
  await page.getByTestId('remote-provider').fill('drive');
  await page.getByTestId('remote-oauth-start').click();
  await expect(page.getByTestId('remote-oauth-open')).toBeVisible();

  await page.evaluate(() => {
    (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel?.setOpenFailure(
      'open_failed',
    );
  });
  await page.getByTestId('remote-oauth-open').click();

  await expect(page.getByTestId('remote-oauth-error')).toContainText('copie a URL');
  await expect(page.getByTestId('remote-oauth-auth-url')).toContainText('127.0.0.1:53682');
  await expect(page.getByTestId('remote-oauth-copy')).toBeVisible();
});
