import { expect, test } from '@playwright/test';

interface ClosePromptMock {
  open(): void;
  decision(): boolean | null;
}

test('the close question keeps or stops explicitly and never promises login persistence', async ({
  page,
}) => {
  await page.goto('/?mock=1');
  await page.waitForFunction(() => Boolean((window as Window & { __closePrompt?: unknown }).__closePrompt));

  await page.evaluate(() => (window as Window & { __closePrompt?: ClosePromptMock }).__closePrompt?.open());
  const question = page.getByTestId('daemon-close-question');
  await expect(question).toBeVisible();
  await expect(question).toContainText('login automático');

  await page.getByTestId('daemon-close-keep').click();
  await expect(question).toBeHidden();
  expect(await page.evaluate(() => (window as Window & { __closePrompt?: ClosePromptMock }).__closePrompt?.decision())).toBe(true);

  await page.evaluate(() => (window as Window & { __closePrompt?: ClosePromptMock }).__closePrompt?.open());
  await page.getByTestId('daemon-close-stop').click();
  await expect(question).toBeHidden();
  expect(await page.evaluate(() => (window as Window & { __closePrompt?: ClosePromptMock }).__closePrompt?.decision())).toBe(false);
});
