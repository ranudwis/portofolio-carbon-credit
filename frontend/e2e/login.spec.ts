import { test, expect } from '@playwright/test'

test('login page explains the browser-local backend and lists seeded users', async ({ page }) => {
  await page.goto('/')

  const heading = page.getByRole('heading', { level: 1 })
  await expect(heading).toContainText('Carbon credit')
  await expect(heading).toContainText('portfolio')

  const copy = page.locator('body')
  await expect(copy).toContainText('full-stack portfolio app')
  await expect(copy).toContainText('Rust compiled to WebAssembly')
  await expect(copy).toContainText('recompiled as a backend service for production')
  await expect(copy).toContainText('does not sync across devices or browsers')
  await expect(copy).toContainText('Login is kept in this tab only')

  const github = page.getByRole('link', { name: /View source on GitHub/ })
  await expect(github).toHaveAttribute(
    'href',
    'https://github.com/ranudwis/portofolio-carbon-credit',
  )
  await expect(github).toHaveAttribute('target', '_blank')

  await expect(page.getByRole('heading', { name: 'Main Company' })).toBeVisible()
  await expect(page.getByRole('heading', { name: 'Polluting Company' })).toBeVisible()
  await expect(page.getByRole('button', { name: /admin-main-company/ })).toBeVisible()
  await expect(page.getByRole('button', { name: /admin-polluting-company/ })).toBeVisible()
})

test('clicking a username opens a session that lives only in this tab', async ({
  page,
  context,
}) => {
  await page.goto('/')

  await page.getByRole('button', { name: /admin-main-company/ }).click()
  await expect(page).toHaveURL(/\/portfolio$/)
  await expect(page.getByRole('heading', { name: 'Overview', level: 1 })).toBeVisible()
  await expect(page.locator('body')).toContainText('Main Company')
  await expect(page.locator('body')).toContainText('Admin of Main Company')
  await expect(page.locator('body')).toContainText('admin-main-company')

  // The same tab keeps its session across a reload.
  await page.reload()
  await expect(page).toHaveURL(/\/portfolio$/)
  await expect(page.getByRole('heading', { name: 'Overview', level: 1 })).toBeVisible()

  // A new tab in the same browser does not inherit the login.
  const secondTab = await context.newPage()
  await secondTab.goto('/')
  await expect(secondTab).toHaveURL(/\/$/)
  await expect(secondTab.getByRole('heading', { name: 'Choose a demo user' })).toBeVisible()
  await secondTab.close()

  await page.getByRole('button', { name: /Account menu for Admin of Main Company/ }).click()
  await page.getByRole('menuitem', { name: 'Sign out' }).click()
  await expect(page).toHaveURL(/\/$/)
  await expect(page.getByRole('heading', { name: 'Choose a demo user' })).toBeVisible()
})

test('a user from the second tenant can sign in', async ({ page }) => {
  await page.goto('/')
  await page.getByRole('button', { name: /admin-polluting-company/ }).click()
  await expect(page).toHaveURL(/\/portfolio$/)
  await expect(page.getByRole('heading', { name: 'Overview', level: 1 })).toBeVisible()
  await expect(page.locator('body')).toContainText('Polluting Company')
  await expect(page.locator('body')).toContainText('Admin of Polluting Company')
})

test('mobile layout keeps the register usable', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 })
  await page.goto('/')

  await expect(page.getByRole('heading', { level: 1 })).toBeVisible()
  const userButton = page.getByRole('button', { name: /admin-main-company/ })
  await userButton.scrollIntoViewIfNeeded()
  await userButton.click()
  await expect(page).toHaveURL(/\/portfolio$/)
  await expect(page.getByRole('heading', { name: 'Overview', level: 1 })).toBeVisible()
  await expect(page.getByRole('button', { name: 'Open navigation' })).toBeVisible()
})
