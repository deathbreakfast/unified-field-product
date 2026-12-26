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
    await expect(page.getByTestId("apps-launcher-result-welcome")).toBeVisible({
      timeout: 30_000,
    });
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
    await expect(page.getByTestId("apps-launcher-result-welcome")).toBeVisible();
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
    await expect(page).toHaveURL(/\/apps\/welcome\/?$/, { timeout: 60_000 });
  });

  test("pw-apps-launcher-directory-link-happy", async ({ page }) => {
    await openLauncher(page);
    await expect(page.getByTestId("apps-launcher-directory-link")).toHaveText("All apps");
    await page.getByTestId("apps-launcher-directory-link").click();
    await expect(page).toHaveURL(/\/apps\/?$/, { timeout: 60_000 });
    await expect(page.getByTestId("apps-launcher-dialog")).toBeHidden();
  });

  test("pw-apps-launcher-load-failed-retry-sad", async ({ page }) => {
    // The registry fetch fails until Try again is pressed.
    let failing = true;
    const hits: string[] = [];
    await page.route(/\/api\/get_apps/i, (route) => {
      hits.push(route.request().url());
      if (failing) {
        return route.fulfill({ status: 500, body: "boom" });
      }
      return route.fallback();
    });
    await openLauncher(page);
    const error = page.getByTestId("apps-launcher-error");
    await expect(error, `get_apps requests: ${hits.join(", ")}`).toBeVisible({
      timeout: 30_000,
    });
    await expect(error).toContainText("Couldn't load the apps. Try again in a moment.");
    await expect(error).not.toContainText("connection");
    failing = false;
    await page.getByTestId("apps-launcher-retry").click();
    await expect(page.getByTestId("apps-launcher-result-welcome")).toBeVisible({
      timeout: 30_000,
    });
    await expect(error).toHaveCount(0);
  });
});
