import { test, expect, type Page } from "@playwright/test";

import { seedAuth, waitForHydrated, type SeedRecentPage } from "./fixtures";

/** Fixture kind that asks the reader to act (see `seed.rs`). */
const ASSIGNED = "welcome.e2e_assigned";

const RECENT_APPS: SeedRecentPage = {
  app_id: "apps",
  title: "All apps",
  route: "/apps",
  age_secs: 120,
};

async function openWelcome(page: Page) {
  await page.goto("/welcome", { waitUntil: "domcontentloaded" });
  await waitForHydrated(page);
  await expect(page.getByTestId("welcome-page")).toBeVisible({ timeout: 60_000 });
}

async function expectLayout(page: Page, layout: "first-visit" | "returning") {
  await expect(page.locator("[data-layout]")).toHaveAttribute("data-layout", layout, {
    timeout: 60_000,
  });
}

/** Top edge of each element, in the order given, once all are visible. */
async function tops(page: Page, testIds: string[]): Promise<number[]> {
  const out: number[] = [];
  for (const id of testIds) {
    const el = page.getByTestId(id);
    await expect(el).toBeVisible({ timeout: 60_000 });
    const box = await el.boundingBox();
    out.push(box?.y ?? -1);
  }
  return out;
}

function expectIncreasing(values: number[]) {
  for (let i = 1; i < values.length; i++) {
    expect(values[i], `card ${i} sits below card ${i - 1}`).toBeGreaterThan(values[i - 1]);
  }
}

test.describe("welcome", () => {
  test("welcome-all-apps-opens-shell-launcher-happy", async ({ page }) => {
    await seedAuth(page, "authenticated_verified", {
      usage_viewer: "e2e-welcome-all-apps",
      featured: ["apps"],
    });
    await openWelcome(page);
    await page.getByTestId("welcome-all-apps").click();
    await expect(page.getByTestId("apps-launcher-dialog")).toBeVisible({ timeout: 30_000 });
    await expect(page.getByTestId("apps-launcher-dialog")).toHaveCount(1);
  });

  test("welcome-first-visit-start-here-featured-happy", async ({ page }) => {
    await seedAuth(page, "authenticated_verified", {
      usage_viewer: "e2e-welcome-first-visit",
      featured: ["apps", "notifications"],
    });
    await openWelcome(page);
    await expectLayout(page, "first-visit");

    await expect(page.getByTestId("welcome-greeting-title")).toContainText("Welcome to");
    const start = page.getByTestId("welcome-start-here");
    await expect(start).toBeVisible();
    await expect(start.getByTestId("welcome-step-verify")).toBeVisible();
    await expect(start.getByTestId("welcome-step-tour")).toContainText("Take the two-minute tour");
    await expect(start.getByTestId("welcome-step-first-app")).toHaveAttribute("data-done", "false");

    const featured = page.getByTestId("featured-apps-card");
    await expect(featured.getByTestId("app-link-apps")).toBeVisible({ timeout: 60_000 });
    await expect(featured.getByTestId("app-link-notifications")).toBeVisible();
    await expect(featured).toContainText("admins");
    await expect(page.getByTestId("welcome-pinned-empty")).toContainText(
      "Pin the apps you use most",
    );
    await expect(page.getByTestId("welcome-waiting")).toHaveCount(0);
  });

  test("welcome-first-visit-shows-once-happy", async ({ page }) => {
    await seedAuth(page, "authenticated_verified", {
      usage_viewer: "e2e-welcome-first-visit-once",
      featured: ["apps"],
    });
    const saved = page.waitForResponse(
      (res) => res.url().includes("set_start_here_hidden") && res.ok(),
      { timeout: 60_000 },
    );
    await openWelcome(page);
    await expectLayout(page, "first-visit");
    await saved;
    // This visit keeps Start here until it's hidden.
    await expect(page.getByTestId("welcome-start-here")).toBeVisible();

    await openWelcome(page);
    await expectLayout(page, "returning");
    await expect(page.getByTestId("welcome-greeting-title")).not.toContainText("Welcome to");
    await expect(page.getByTestId("welcome-start-here")).toHaveCount(0);
  });

  test("welcome-returning-cards-happy", async ({ page }) => {
    await seedAuth(page, "authenticated_verified", {
      usage_viewer: "e2e-welcome-returning",
      recent_pages: [RECENT_APPS],
      pinned: ["apps"],
      notifications: [{ kind: ASSIGNED, title: "Ada Mensah assigned you a task" }],
    });
    await openWelcome(page);
    await expectLayout(page, "returning");

    await expect(page.getByTestId("welcome-greeting-title")).toContainText("Good");
    const waiting = page.getByTestId("welcome-waiting");
    const row = waiting.getByTestId("welcome-waiting-row");
    await expect(row).toHaveCount(1, { timeout: 60_000 });
    await expect(row).toContainText("Ada Mensah assigned you a task");
    await expect(row).toContainText("Assigned to you");
    await expect(row.getByTestId("welcome-waiting-open")).toBeVisible();
    await expect(waiting.getByTestId("welcome-waiting-inbox")).toHaveText(
      "Open inbox (1 unread)",
      { timeout: 60_000 },
    );

    const recent = page.getByTestId("recent-pages-card").getByTestId("recent-page-apps");
    await expect(recent).toBeVisible({ timeout: 60_000 });
    await expect(recent.getByRole("link", { name: "All apps" })).toHaveAttribute("href", "/apps");
    await expect(recent.locator("time")).toHaveAttribute("datetime", /\d{4}-\d{2}-\d{2}T/);

    await expect(page.getByTestId("welcome-pinned").getByTestId("app-link-apps")).toBeVisible();
    await expect(page.getByTestId("welcome-start-here")).toHaveCount(0);
  });

  test("welcome-nothing-waiting-all-clear-happy", async ({ page }) => {
    await seedAuth(page, "authenticated_verified", {
      usage_viewer: "e2e-welcome-all-clear",
      recent_pages: [RECENT_APPS],
    });
    await openWelcome(page);
    await expectLayout(page, "returning");
    await expect(page.getByTestId("welcome-waiting-empty")).toContainText(
      "Nothing is waiting on you.",
      { timeout: 60_000 },
    );
  });

  test("welcome-pin-from-dialog-unpin-from-menu-happy", async ({ page }) => {
    await seedAuth(page, "authenticated_verified", {
      usage_viewer: "e2e-welcome-pin",
      recent_pages: [RECENT_APPS],
      pinned: ["apps"],
    });
    await openWelcome(page);
    await expectLayout(page, "returning");
    const pinned = page.getByTestId("welcome-pinned");
    await expect(pinned.getByTestId("app-link-apps")).toBeVisible({ timeout: 60_000 });

    // Neither pinning nor unpinning may remount the rest of the page.
    await page.getByTestId("recent-pages-card").evaluate((el) => {
      el.setAttribute("data-probe", "kept");
    });

    await page.getByTestId("welcome-pin-app").click();
    const dialog = page.getByTestId("welcome-pin-dialog");
    await expect(dialog).toBeVisible();
    await expect(
      dialog.getByTestId("welcome-pin-row-apps").locator('input[type="checkbox"]'),
    ).toBeChecked({ timeout: 60_000 });
    await dialog
      .getByTestId("welcome-pin-row-notifications")
      .locator('input[type="checkbox"]')
      .check();
    await dialog.getByTestId("welcome-pin-save").click();
    await expect(dialog).toBeHidden({ timeout: 30_000 });
    await expect(pinned.getByTestId("app-link-notifications")).toBeVisible({ timeout: 30_000 });

    await pinned
      .getByTestId("app-link-apps")
      .getByTestId("welcome-pinned-menu-button")
      .click();
    await page.getByText("Unpin", { exact: true }).click();
    await expect(pinned.getByTestId("app-link-apps")).toHaveCount(0);
    await expect(pinned.getByTestId("app-link-notifications")).toBeVisible();
    await expect(page.getByTestId("recent-pages-card")).toHaveAttribute("data-probe", "kept");

    // Saved, not just shown.
    await openWelcome(page);
    await expect(pinned.getByTestId("app-link-notifications")).toBeVisible({ timeout: 60_000 });
    await expect(pinned.getByTestId("app-link-apps")).toHaveCount(0);
  });

  test("welcome-one-card-fails-others-render-sad", async ({ page }) => {
    await seedAuth(page, "authenticated_verified", {
      usage_viewer: "e2e-welcome-one-fails",
      recent_pages: [RECENT_APPS],
      pinned: ["apps"],
      welcome_fail: "recent",
    });
    await openWelcome(page);
    await expectLayout(page, "returning");

    const error = page.getByTestId("recent-pages-error");
    await expect(error).toContainText("Couldn't load your recent pages.", { timeout: 60_000 });
    await expect(error).toContainText("this is a problem on our side.");
    await expect(error.getByTestId("welcome-card-retry")).toBeVisible();
    await expect(page.getByTestId("welcome-pinned").getByTestId("app-link-apps")).toBeVisible();
    await expect(page.getByTestId("welcome-waiting-empty")).toBeVisible();
    await expect(page.getByTestId("popular-apps-card")).toBeVisible();
    await expect(page.getByTestId("welcome-pinned-error")).toHaveCount(0);
  });

  test("welcome-keeps-clear-history-happy", async ({ page }) => {
    await seedAuth(page, "authenticated_verified", {
      usage_viewer: "e2e-welcome-clear",
      recent_pages: [RECENT_APPS],
    });
    await openWelcome(page);
    await expectLayout(page, "returning");
    const recent = page.getByTestId("recent-pages-card");
    await expect(recent.getByTestId("recent-page-apps")).toBeVisible({ timeout: 60_000 });

    await page.getByTestId("welcome-keeps-link").click();
    const keeps = page.getByTestId("welcome-keeps-dialog");
    await expect(keeps).toBeVisible();
    await expect(keeps).toContainText("Pages you open");
    await expect(keeps).toContainText("Kept for 30 days");
    await keeps.getByTestId("welcome-keeps-clear").click();

    const confirm = page.getByTestId("welcome-clear-dialog");
    await expect(confirm).toContainText("This can't be undone.");
    await confirm.getByTestId("welcome-clear-confirm").click();
    await expect(recent.getByTestId("recent-pages-empty")).toBeVisible({ timeout: 30_000 });
    await expect(recent.getByTestId("recent-page-apps")).toHaveCount(0);

    // With no recent pages left, the next visit is a first visit again.
    await openWelcome(page);
    await expectLayout(page, "first-visit");
  });

  test("welcome-phone-returning-order-happy", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await seedAuth(page, "authenticated_verified", {
      usage_viewer: "e2e-welcome-phone-returning",
      recent_pages: [RECENT_APPS],
      pinned: ["apps"],
      featured: ["notifications"],
      notifications: [{ kind: ASSIGNED, title: "Ines Okoro mentioned you" }],
    });
    await openWelcome(page);
    await expectLayout(page, "returning");
    expectIncreasing(
      await tops(page, [
        "welcome-waiting",
        "welcome-pinned",
        "recent-pages-card",
        "featured-apps-card",
        "popular-apps-card",
      ]),
    );
  });

  test("welcome-phone-first-visit-order-happy", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await seedAuth(page, "authenticated_verified", {
      usage_viewer: "e2e-welcome-phone-first",
      featured: ["notifications"],
    });
    await openWelcome(page);
    await expectLayout(page, "first-visit");
    expectIncreasing(
      await tops(page, [
        "welcome-start-here",
        "featured-apps-card",
        "welcome-pinned",
        "popular-apps-card",
      ]),
    );
  });
});
