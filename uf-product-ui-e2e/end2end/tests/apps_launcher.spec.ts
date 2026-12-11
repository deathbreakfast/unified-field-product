import type { Page } from "@playwright/test";
import { test, expect, seedAuth, waitForHydrated } from "./fixtures";

async function openLauncher(page: Page) {
  await seedAuth(page, "authenticated_verified");
  await page.goto("/");
  await waitForHydrated(page);
  await page.getByTestId("app-bar-apps").getByRole("button").click();
  await expect(page.getByTestId("apps-launcher-dialog")).toBeVisible({
    timeout: 30_000,
  });
}

function search(page: Page) {
  return page.getByTestId("apps-launcher-search").getByPlaceholder("Search apps");
}

async function dialogHeight(page: Page): Promise<number> {
  const box = await page.getByTestId("apps-launcher-dialog").boundingBox();
  expect(box, "dialog bounding box").toBeTruthy();
  return Math.round(box!.height);
}

test.describe("pw-apps-launcher-rework", () => {
  test("pw-apps-launcher-fixed-height-happy", async ({ page }) => {
    await openLauncher(page);
    const prompt = await dialogHeight(page);

    await search(page).fill("e");
    await expect(
      page.locator("[data-testid^='apps-launcher-result-']").first(),
    ).toBeVisible({ timeout: 30_000 });
    expect(await dialogHeight(page)).toBe(prompt);

    await search(page).fill("zz-no-such-product-app");
    await expect(page.getByTestId("apps-launcher-empty-no-match")).toBeVisible();
    expect(await dialogHeight(page)).toBe(prompt);

    await search(page).fill("");
    await expect(page.getByTestId("apps-launcher-empty-prompt")).toBeVisible();
    expect(await dialogHeight(page)).toBe(prompt);
  });

  test("pw-apps-launcher-row-shows-icon-and-description-happy", async ({ page }) => {
    await openLauncher(page);
    await search(page).fill("Welcome");
    const row = page.getByTestId("apps-launcher-result-welcome");
    await expect(row).toBeVisible({ timeout: 30_000 });
    await expect(row.locator(".orbital-avatar")).toBeVisible();
    await expect(row.getByTestId("apps-launcher-pin")).toHaveText("Pin");
  });

  test("pw-apps-launcher-pin-toggle-happy", async ({ page }) => {
    await openLauncher(page);
    await search(page).fill("Welcome");
    const pin = page
      .getByTestId("apps-launcher-result-welcome")
      .getByTestId("apps-launcher-pin");
    await expect(pin).toHaveText("Pin", { timeout: 30_000 });
    await pin.click();
    await expect(pin).toHaveText("Pinned");
    await expect(page.getByTestId("apps-launcher-dialog")).toBeVisible();
    await pin.click();
    await expect(pin).toHaveText("Pin");
  });

  test("pw-apps-launcher-row-click-opens-app-happy", async ({ page }) => {
    await openLauncher(page);
    await search(page).fill("Welcome");
    await page.getByTestId("apps-launcher-result-welcome").click();
    await expect(page).toHaveURL(/\/welcome\/?$/, { timeout: 60_000 });
  });

  test("pw-apps-launcher-directory-link-happy", async ({ page }) => {
    await openLauncher(page);
    await page.getByTestId("apps-launcher-directory-link").click();
    await expect(page).toHaveURL(/\/apps\/?$/, { timeout: 60_000 });
    await expect(page.getByTestId("apps-launcher-dialog")).toBeHidden();
  });
});
