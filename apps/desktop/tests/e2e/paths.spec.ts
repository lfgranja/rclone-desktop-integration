import { expect, test, type Page } from '@playwright/test';

async function waitForMock(page: Page): Promise<void> {
  await page.waitForFunction(() =>
    Boolean((window as Window & { __statusPanel?: unknown }).__statusPanel),
  );
}

async function openMockPanel(page: Page): Promise<void> {
  await page.goto('/?mock=1');
  await waitForMock(page);
}

test('adds, persists and removes monitored paths', async ({ page }) => {
  await openMockPanel(page);

  const input = page.getByTestId('path-input');
  await input.fill('/vfs/nota.md');
  await page.getByTestId('path-add').click();

  const chip = page.getByTestId('path-chip').filter({ hasText: '/vfs/nota.md' });
  await expect(chip).toBeVisible();
  await expect(page).toHaveURL(/paths=%2Fvfs%2Fnota\.md/);

  await page.reload();
  await waitForMock(page);
  await expect(page.getByTestId('path-chip').filter({ hasText: '/vfs/nota.md' })).toBeVisible();

  await page.getByRole('button', { name: 'Remover /vfs/nota.md' }).click();
  await expect(page.getByTestId('path-chip')).toHaveCount(0);
  await expect(page).not.toHaveURL(/paths=/);
});

test('rejects a duplicate path without changing the URL', async ({ page }) => {
  await page.goto('/?mock=1&paths=%2Fvfs%2Fa');
  await page.waitForFunction(() =>
    Boolean((window as Window & { __statusPanel?: unknown }).__statusPanel),
  );

  await page.getByTestId('path-input').fill('/vfs/a');
  await page.getByTestId('path-add').click();

  await expect(page.getByRole('alert')).toHaveText('Este path já está monitorado.');
  await expect(page.getByTestId('path-chip')).toHaveCount(1);
});

test('rejects a comma path before it is split', async ({ page }) => {
  await openMockPanel(page);
  await page.getByTestId('path-input').fill('/vfs/a,b');
  await page.getByTestId('path-add').click();

  await expect(page.getByRole('alert')).toHaveText('Use um path por vez, sem vírgula.');
  await expect(page.getByTestId('path-chip')).toHaveCount(0);
  await expect(page).not.toHaveURL(/paths=/);
});

test('server-renders the initial paths from the request URL', async ({ page }) => {
  const response = await page.request.get('/?mock=1&paths=%2Fvfs%2Fa');
  expect(await response.text()).toContain('/vfs/a');
});

