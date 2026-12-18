import { test, expect } from '@playwright/test'

test('transcript history opens sessions, filters to my messages, and downloads the archive', async ({
  page,
}) => {
  await page.goto('/')
  await page.getByRole('link', { name: /View transcript history/ }).click()

  await expect(page).toHaveURL(/\/transcripts$/)
  await expect(page.getByRole('heading', { name: 'Transcript history', level: 1 })).toBeVisible()
  await expect(page.locator('body')).toContainText(
    'As a recruiter, you may want to review how I work with an LLM',
  )

  const download = page.getByRole('link', { name: /Download all transcripts/ })
  await expect(download).toHaveAttribute('href', '/transcripts/all.json')
  await expect(download).toHaveAttribute('download', 'opencode-transcripts.json')

  const sessionButtons = page.locator('button.session')
  await expect(sessionButtons.first()).toBeVisible()
  const sessionCount = await sessionButtons.count()
  expect(sessionCount).toBeGreaterThan(0)

  const firstSession = sessionButtons.first()
  const firstTitle = (await firstSession.locator('.session__title').textContent())?.trim()
  await firstSession.click()
  await expect(page.locator('.reader__head h2')).toHaveText(firstTitle ?? '')
  await expect(page.locator('.message').first()).toBeVisible()

  await page.getByLabel('Only show my messages').check()
  await expect(page.locator('.message--assistant')).toHaveCount(0)
  expect(await page.locator('.message--user').count()).toBeGreaterThan(0)

  await page.getByLabel('Only show my messages').uncheck()
  await expect(page.locator('.message--assistant').first()).toBeVisible()

  const response = await page.request.get('/transcripts/all.json')
  expect(response.ok()).toBeTruthy()
  const archive = (await response.json()) as { sessions: unknown[] }
  expect(archive.sessions).toHaveLength(sessionCount)
})
