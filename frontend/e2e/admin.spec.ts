import { test, expect, type Page } from '@playwright/test'

async function enterAdmin(page: Page) {
  await page.goto('/')
  await page.getByRole('button', { name: /admin-main-company/ }).click()
  await expect(page).toHaveURL(/\/portfolio$/)
  await expect(page.getByRole('heading', { name: 'Overview', level: 1 })).toBeVisible()
}

test('register index opens a reserved section sheet and returns to overview', async ({ page }) => {
  await enterAdmin(page)

  await expect(page.getByRole('heading', { name: 'Register index' })).toBeVisible()
  await expect(page.locator('.index-row')).toHaveCount(7)
  await expect(page.locator('.section-head__meta')).toContainText('7 sections')
  await expect(page.locator('.section-head__meta')).toContainText('0 wired')

  await page.locator('.index-row').filter({ hasText: 'Projects' }).click()
  await expect(page).toHaveURL(/\/portfolio\/projects$/)
  await expect(page.getByRole('heading', { name: 'Projects', level: 1 })).toBeVisible()
  await expect(page.getByRole('heading', { name: 'No screen is wired here yet.' })).toBeVisible()
  await expect(page.locator('.reserved-mark')).toHaveText('Reserved')
  await expect(page).toHaveTitle('Projects · Carbon credit portfolio')

  const activeNav = page
    .getByRole('navigation', { name: 'Workspace sections' })
    .locator('a[aria-current="page"]')
  await expect(activeNav).toContainText('Projects')

  await page.getByRole('button', { name: 'Back to overview' }).click()
  await expect(page).toHaveURL(/\/portfolio$/)
  await expect(page.getByRole('heading', { name: 'Overview', level: 1 })).toBeVisible()
})

test('account menu signs out with the keyboard', async ({ page }) => {
  await enterAdmin(page)

  const trigger = page.getByRole('button', { name: /Account menu for Admin of Main Company/ })
  await trigger.focus()
  await page.keyboard.press('Enter')
  await expect(page.getByRole('menuitem', { name: 'Sign out' })).toBeVisible()
  await page.keyboard.press('ArrowDown')
  await page.keyboard.press('Enter')

  await expect(page).toHaveURL(/\/$/)
  await expect(page.getByRole('heading', { name: 'Choose a demo user' })).toBeVisible()
})

test('mobile drawer navigates sections and returns focus to the menu button', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 })
  await enterAdmin(page)

  await expect(page.locator('.admin-shell__spine')).toBeHidden()
  const openNav = page.getByRole('button', { name: 'Open navigation' })
  await openNav.click()

  const drawer = page.getByRole('dialog')
  await expect(drawer).toBeVisible()
  await expect(page.getByRole('button', { name: 'Close navigation' })).toBeFocused()

  await drawer.getByRole('link', { name: 'Data' }).click()
  await expect(page).toHaveURL(/\/portfolio\/data$/)
  await expect(page.getByRole('heading', { name: 'Data', level: 1 })).toBeVisible()
  await expect(drawer).toHaveCount(0)
  await expect(openNav).toBeFocused()
})
