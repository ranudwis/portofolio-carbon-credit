import { test, expect, type Page } from '@playwright/test'

async function enterAdmin(page: Page) {
  await page.goto('/')
  await page.getByRole('button', { name: /admin-main-company/ }).click()
  await expect(page).toHaveURL(/\/portfolio$/)
  await expect(page.getByRole('heading', { name: 'Overview', level: 1 })).toBeVisible()
}

test('overview shows credit position, movement ledger and the project map for ProjectComponentManage', async ({
  page,
}) => {
  await page.route('https://tile.openstreetmap.org/**', (route) => route.abort())
  await enterAdmin(page)

  await expect(page.getByRole('heading', { name: 'Credit position' })).toBeVisible()
  await expect(page.getByRole('heading', { name: 'Holding credit' })).toBeVisible()
  await expect(page.getByRole('heading', { name: 'Retired credit' })).toBeVisible()

  const values = page.locator('.position__value')
  await expect(values).toHaveCount(2)
  const holding = (await values.nth(0).textContent())?.trim()
  const retired = (await values.nth(1).textContent())?.trim()
  expect(holding).not.toBe('0')
  expect(retired).not.toBe('0')

  const band = page.locator('.position__band')
  await expect(band).toContainText('Dummy Forestation')
  await expect(band).toContainText('Vintage')
  await expect(band).toContainText('removal')

  await expect(page.getByRole('heading', { name: 'Credit movement' })).toBeVisible()
  await expect(page.locator('.credit-chart svg')).toBeVisible()
  await expect(page.locator('.event')).toHaveCount(4)
  const events = page.locator('.events')
  await expect(events).toContainText('Issuance · November 2026 report')
  await expect(events).toContainText('Issuance · December 2026 report')
  await expect(events).toContainText('Transfer to Polluting Company')
  await expect(events).toContainText('Retirement')
  await expect(events).toContainText('+')
  await expect(events).toContainText('−')

  await expect(page.getByRole('heading', { name: 'Project map' })).toBeVisible()
  await expect(page.locator('.area-map')).toHaveCount(2)
  await expect(page.locator('.area-map__polygon')).toHaveCount(2)
  await expect(page.locator('.area-map__attrib').first()).toContainText('OpenStreetMap')
})

test('project map is hidden from a user without ProjectComponentManage', async ({ page }) => {
  await page.goto('/')
  await page.getByRole('button', { name: /admin-polluting-company/ }).click()
  await expect(page).toHaveURL(/\/portfolio$/)
  await expect(page.getByRole('heading', { name: 'Overview', level: 1 })).toBeVisible()

  await expect(page.getByRole('heading', { name: 'Credit position' })).toBeVisible()
  const values = page.locator('.position__value')
  await expect(values).toHaveCount(2)
  await expect(values.nth(0)).not.toHaveText('0')
  await expect(values.nth(1)).toHaveText('0')
  await expect(page.getByRole('heading', { name: 'Project map' })).toHaveCount(0)
  await expect(page.locator('.area-map')).toHaveCount(0)
})

test('navigation opens a reserved section sheet and returns to overview', async ({ page }) => {
  await enterAdmin(page)

  const nav = page.getByRole('navigation', { name: 'Workspace sections' })
  await nav.getByRole('link', { name: 'Projects' }).click()
  await expect(page).toHaveURL(/\/portfolio\/projects$/)
  await expect(page.getByRole('heading', { name: 'Projects', level: 1 })).toBeVisible()
  await expect(page.getByRole('heading', { name: 'No screen is wired here yet.' })).toBeVisible()
  await expect(page.locator('.reserved-mark')).toHaveText('Reserved')
  await expect(page).toHaveTitle('Projects · Carbon credit portfolio')
  await expect(nav.locator('a[aria-current="page"]')).toContainText('Projects')

  await page.getByRole('button', { name: 'Back to overview' }).click()
  await expect(page).toHaveURL(/\/portfolio$/)
  await expect(page.getByRole('heading', { name: 'Overview', level: 1 })).toBeVisible()
  await expect(page.getByRole('heading', { name: 'Credit position' })).toBeVisible()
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
