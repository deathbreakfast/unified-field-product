import type { Page } from "@playwright/test";
import { test, expect, seedAuth, waitForHydrated } from "./fixtures";

/**
 * Every trailing control must sit inside the app bar on one shared center line.
 * A block wrapper around the trailing Flex once stacked search above the icons
 * and pushed the bell/avatar onto a second row; visibility checks alone missed it.
 */
async function expectAppBarSingleRow(page: Page, testIds: string[]) {
  const bar = await page.getByTestId("app-bar").boundingBox();
  expect(bar, "app-bar bounding box").toBeTruthy();
  const anchor = await page.getByTestId("app-bar-user-menu").boundingBox();
  expect(anchor, "app-bar-user-menu bounding box").toBeTruthy();
  const rowCenter = anchor!.y + anchor!.height / 2;
  for (const id of [...testIds, "app-bar-user-menu"]) {
    const box = await page.getByTestId(id).boundingBox();
    expect(box, `${id} bounding box`).toBeTruthy();
    expect(box!.y, `${id} top inside app bar`).toBeGreaterThanOrEqual(bar!.y - 1);
    expect(box!.y + box!.height, `${id} bottom inside app bar`).toBeLessThanOrEqual(
      bar!.y + bar!.height + 1,
    );
    expect(
      Math.abs(box!.y + box!.height / 2 - rowCenter),
      `${id} shares the trailing row center`,
    ).toBeLessThanOrEqual(4);
  }
}

test.describe("pw-shell", () => {
  test("pw-shell-layout-default-open-wide-happy", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 720 });
    await page.goto("/");
    await expect(page.getByTestId("unified-field-shell-layout")).toBeVisible({
      timeout: 60_000,
    });
    await waitForHydrated(page);
    await expect(page.getByTestId("shell-chrome-home")).toBeVisible();
    await expect(page.getByTestId("shell-chrome-left-nav")).toBeVisible();
  });

  test("pw-shell-layout-default-closed-narrow-sad", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("/");
    await expect(page.getByTestId("unified-field-shell-layout")).toBeVisible({
      timeout: 60_000,
    });
    await waitForHydrated(page);
    await expect(page.getByTestId("shell-chrome-home")).toBeVisible();
    // The left nav stays in the DOM, but no drawer opens on load.
    await expect(page.getByTestId("shell-chrome-left-nav")).toBeHidden();
  });

  test("pw-shell-sidebar-toggle-happy", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 720 });
    await page.goto("/");
    await expect(page.getByTestId("unified-field-shell-layout")).toBeVisible({
      timeout: 60_000,
    });
    await waitForHydrated(page);
    await expect(page.getByTestId("shell-chrome-left-nav")).toBeVisible();
    await page.getByRole("button", { name: /collapse navigation/i }).click();
    await expect(page.getByTestId("shell-chrome-left-nav")).toBeHidden();
    await page.getByRole("button", { name: /expand navigation/i }).click();
    await expect(page.getByTestId("shell-chrome-left-nav")).toBeVisible();
  });

  test("pw-shell-route-change-wide-keeps-sidebar-happy", async ({ page }) => {
    // Seeding marks the Help tour steps seen; its overlay would dismiss the drawer.
    await seedAuth(page, "authenticated_verified");
    await page.setViewportSize({ width: 1280, height: 720 });
    await page.goto("/");
    await expect(page.getByTestId("unified-field-shell-layout")).toBeVisible({
      timeout: 60_000,
    });
    await waitForHydrated(page);
    await expect(page.getByTestId("shell-chrome-left-nav")).toBeVisible();
    await page.getByTestId("nav-apps").click();
    await expect(page).toHaveURL(/\/apps$/);
    await expect(page.getByTestId("shell-chrome-left-nav")).toBeVisible();
  });

  test("pw-shell-host-nav-lists-directory-happy", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    await page.setViewportSize({ width: 1280, height: 720 });
    await page.goto("/");
    await waitForHydrated(page);
    const nav = page.getByTestId("shell-chrome-left-nav");
    await expect(nav).toBeVisible({ timeout: 60_000 });
    // The Apps directory's own `uf_app!` link, drawn by AppNavLinks in the host's nav.
    const directory = nav.getByTestId("nav-directory");
    await expect(directory).toBeVisible();
    await expect(directory).toHaveText(/Directory/);
    await directory.click();
    await expect(page).toHaveURL(/\/apps$/);
    await expect(page.getByTestId("apps-index-page")).toBeVisible({ timeout: 60_000 });
  });

  test("pw-shell-route-change-narrow-closes-drawer-sad", async ({ page }) => {
    // Seeding marks the Help tour steps seen; its overlay would dismiss the drawer.
    await seedAuth(page, "authenticated_verified");
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("/");
    await expect(page.getByTestId("unified-field-shell-layout")).toBeVisible({
      timeout: 60_000,
    });
    await waitForHydrated(page);
    await page.getByRole("button", { name: /expand navigation/i }).click();
    await expect(page.getByTestId("nav-apps")).toBeVisible();
    await page.getByTestId("nav-apps").click();
    await expect(page).toHaveURL(/\/apps$/);
    await expect(page.getByTestId("nav-apps")).toBeHidden();
  });
});

test.describe("pw-app-bar", () => {
  test("pw-app-bar-persists-across-app-navigation-happy", async ({ page }) => {
    // Seeding marks the Help tour steps seen; otherwise /apps opens a spotlight backdrop.
    await seedAuth(page, "authenticated_verified");
    await page.goto("/");
    await waitForHydrated(page);
    const bar = page.getByTestId("app-bar");
    await expect(bar).toBeVisible({ timeout: 60_000 });
    await bar.evaluate((el) => el.setAttribute("data-mounted-marker", "first"));

    const openNav = async (testId: string) => {
      const link = page.getByTestId(testId);
      if (!(await link.isVisible())) {
        await page.getByRole("button", { name: /expand navigation/i }).click();
      }
      await link.click();
    };

    await openNav("nav-apps");
    await expect(page).toHaveURL(/\/apps$/);
    await expect(bar).toContainText("Apps");
    await expect(bar).toHaveAttribute("data-mounted-marker", "first");

    await openNav("nav-welcome");
    await expect(page).toHaveURL(/\/welcome/);
    await expect(bar).toContainText("Welcome");
    await expect(bar).toHaveAttribute("data-mounted-marker", "first");
    await expect(page.getByTestId("unified-field-shell-layout")).toHaveCount(1);
  });

  test("pw-app-bar-default-utilities-happy", async ({ page }) => {
    await page.goto("/");
    await waitForHydrated(page);
    await expect(page.getByTestId("app-bar-trailing")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.getByTestId("app-bar-help")).toBeVisible();
    await expect(page.getByTestId("app-bar-apps")).toBeVisible();
    await expect(page.getByTestId("app-bar-apps").getByRole("button")).toBeEnabled();
    await expect(page.getByTestId("app-bar-appearance")).toBeVisible();
  });

  test("pw-app-bar-utilities-override-happy", async ({ page }) => {
    await page.goto("/utilities-override");
    await waitForHydrated(page);
    await expect(page.getByTestId("utilities-override-page")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.getByTestId("custom-utilities-marker")).toBeVisible();
    await expect(page.getByTestId("app-bar-help")).toHaveCount(0);
    await expect(page.getByTestId("app-bar-apps")).toHaveCount(0);
    await expect(page.getByTestId("app-bar-appearance")).toHaveCount(0);
  });

  test("pw-app-bar-slots-visible-happy", async ({ page }) => {
    await page.goto("/");
    await waitForHydrated(page);
    await expect(page.getByTestId("app-bar-search")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.getByTestId("app-bar-trailing")).toBeVisible();
    await expect(page.getByTestId("app-bar-user-menu")).toBeVisible();
  });

  test("pw-app-bar-trailing-single-row-happy", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await waitForHydrated(page);
    await expect(page.getByTestId("notification-bell")).toBeVisible({
      timeout: 60_000,
    });
    await expectAppBarSingleRow(page, [
      "app-bar-search",
      "app-bar-help",
      "app-bar-apps",
      "app-bar-appearance",
      "notification-bell",
    ]);
  });

  test("pw-app-bar-compact-trailing-single-row-happy", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("/");
    await waitForHydrated(page);
    await expect(page.getByTestId("app-bar-trailing-compact")).toBeVisible({
      timeout: 60_000,
    });
    await expectAppBarSingleRow(page, [
      "app-bar-trailing-compact",
      "notification-bell",
      "app-bar-user-menu",
    ]);
  });

  test("pw-app-bar-mobile-visible-at-top-happy", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("/scroll-chrome");
    await waitForHydrated(page);
    await expect(page.getByTestId("shell-chrome-scroll-fixture")).toBeVisible({
      timeout: 60_000,
    });

    const appBar = page.getByTestId("app-bar");
    const wrapper = page.getByTestId("hide-on-scroll");
    await expect(appBar).toBeVisible();
    await expect(wrapper).not.toHaveAttribute("data-app-bar-scroll-hidden", "true");
    const box = await appBar.boundingBox();
    expect(box).toBeTruthy();
    expect(box!.y).toBeGreaterThanOrEqual(-1);
  });

  test("pw-app-bar-mobile-hide-on-scroll-down-happy", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("/scroll-chrome");
    await waitForHydrated(page);

    const scrollport = page.locator(".orbital-layout__page-scroll").first();
    const wrapper = page.getByTestId("hide-on-scroll");
    const appBar = page.getByTestId("app-bar");

    await scrollport.evaluate((el) => {
      el.scrollTop = 400;
      el.dispatchEvent(new Event("scroll", { bubbles: true }));
    });

    await expect
      .poll(async () => scrollport.evaluate((el) => el.scrollTop))
      .toBeGreaterThanOrEqual(400);

    await expect(wrapper).toHaveAttribute("data-app-bar-scroll-hidden", "true", {
      timeout: 10_000,
    });

    await expect
      .poll(async () => {
        const barBox = await appBar.boundingBox();
        const portBox = await scrollport.boundingBox();
        if (!barBox || !portBox) return false;
        return barBox.y + barBox.height <= portBox.y + 1;
      })
      .toBe(true);
  });

  test("pw-app-bar-mobile-show-on-scroll-up-happy", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("/scroll-chrome");
    await waitForHydrated(page);

    const scrollport = page.locator(".orbital-layout__page-scroll").first();
    const wrapper = page.getByTestId("hide-on-scroll");
    const appBar = page.getByTestId("app-bar");

    await scrollport.evaluate((el) => {
      el.scrollTop = 400;
      el.dispatchEvent(new Event("scroll", { bubbles: true }));
    });
    await expect(wrapper).toHaveAttribute("data-app-bar-scroll-hidden", "true", {
      timeout: 10_000,
    });

    await scrollport.evaluate((el) => {
      el.scrollTop = 200;
      el.dispatchEvent(new Event("scroll", { bubbles: true }));
    });

    await expect(wrapper).not.toHaveAttribute("data-app-bar-scroll-hidden", "true", {
      timeout: 10_000,
    });
    await expect
      .poll(async () => {
        const barBox = await appBar.boundingBox();
        const portBox = await scrollport.boundingBox();
        if (!barBox || !portBox) return false;
        return Math.abs(barBox.y - portBox.y) <= 2;
      })
      .toBe(true);
  });

  test("pw-app-bar-mobile-hide-keeps-bar-mounted-happy", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("/scroll-chrome");
    await waitForHydrated(page);

    const scrollport = page.locator(".orbital-layout__page-scroll").first();
    await scrollport.evaluate((el) => {
      el.scrollTop = 400;
      el.dispatchEvent(new Event("scroll", { bubbles: true }));
    });

    await expect(page.getByTestId("hide-on-scroll")).toHaveAttribute(
      "data-app-bar-scroll-hidden",
      "true",
      { timeout: 10_000 },
    );
    await expect(page.getByTestId("app-bar")).toHaveCount(1);
    await expect(page.getByTestId("app-bar-trailing-compact")).toBeAttached();
    await expect(page.getByTestId("app-bar-user-menu")).toBeAttached();
  });

  test("pw-app-bar-desktop-sticky-no-hide-happy", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/scroll-chrome");
    await waitForHydrated(page);

    const scrollport = page.locator(".orbital-layout__page-scroll").first();
    const wrapper = page.getByTestId("hide-on-scroll");
    const appBar = page.getByTestId("app-bar");

    await scrollport.evaluate((el) => {
      el.scrollTop = 400;
      el.dispatchEvent(new Event("scroll", { bubbles: true }));
    });
    await expect
      .poll(async () => scrollport.evaluate((el) => el.scrollTop))
      .toBeGreaterThanOrEqual(400);

    await expect(wrapper).not.toHaveAttribute("data-app-bar-scroll-hidden", "true");
    const box = await appBar.boundingBox();
    expect(box).toBeTruthy();
    expect(box!.y).toBeGreaterThanOrEqual(-1);
  });
});

test.describe("pw-search-picker", () => {
  test("pw-search-picker-select-happy", async ({ page }) => {
    await page.goto("/");
    await waitForHydrated(page);
    await expect(page.getByTestId("shell-chrome-search")).toBeVisible({
      timeout: 60_000,
    });
    const search = page.getByTestId("shell-chrome-search");
    const combobox = search.getByRole("combobox");
    await combobox.click();
    await combobox.fill("Alpha");
    await expect(page.getByRole("option", { name: /Beacon Alpha/i })).toBeVisible({
      timeout: 30_000,
    });
    // An option with no description shows only its kind, never the source id.
    await expect(page.getByRole("option", { name: /Beacon Alpha/i })).not.toContainText(
      "beacons",
    );
    await page.getByRole("option", { name: /Beacon Alpha/i }).click();
    await expect(page.getByTestId("search-selected")).toHaveText("Beacon Alpha");
  });

  test("pw-search-picker-no-match-sad", async ({ page }) => {
    await page.goto("/");
    await waitForHydrated(page);
    await expect(page.getByTestId("shell-chrome-search")).toBeVisible({
      timeout: 60_000,
    });
    const search = page.getByTestId("shell-chrome-search");
    const combobox = search.getByRole("combobox");
    await combobox.click();
    await combobox.fill("zz-no-match");
    // The unfiltered list now shows the disabled "No results" row.
    await expect(page.getByRole("option", { name: /Beacon/i })).toHaveCount(0);
    await expect(page.getByRole("option", { name: "No results" })).toBeVisible();
  });

  test("pw-search-picker-server-match-title-lacks-query-happy", async ({ page }) => {
    await page.goto("/");
    await waitForHydrated(page);
    const combobox = page.getByTestId("server-match-search").getByRole("combobox");
    await expect(combobox).toBeVisible({ timeout: 60_000 });
    await combobox.click();
    await combobox.fill("ops@example.com");
    await expect(page.getByRole("option", { name: /Beacon Gamma/i })).toBeVisible({
      timeout: 30_000,
    });
  });

  test("pw-search-picker-custom-row-renders-happy", async ({ page }) => {
    await page.goto("/");
    await waitForHydrated(page);
    const combobox = page.getByTestId("custom-row-search").getByRole("combobox");
    await expect(combobox).toBeVisible({ timeout: 60_000 });
    await combobox.click();
    const rows = page.getByTestId("custom-row");
    await expect(rows).toHaveCount(2, { timeout: 30_000 });
    await expect(rows.filter({ hasText: "Ada Lovelace" }).getByTestId("custom-row-image")).toHaveCount(1);
    await expect(page.getByText("hidden-by-custom-row")).toHaveCount(0);
  });

  test("pw-search-picker-custom-row-no-image-sad", async ({ page }) => {
    await page.goto("/");
    await waitForHydrated(page);
    const combobox = page.getByTestId("custom-row-search").getByRole("combobox");
    await expect(combobox).toBeVisible({ timeout: 60_000 });
    await combobox.click();
    const plain = page.getByTestId("custom-row").filter({ hasText: "Bo Plain" });
    await expect(plain).toBeVisible({ timeout: 30_000 });
    await expect(plain.getByTestId("custom-row-image")).toHaveCount(0);
  });

  test("pw-search-picker-custom-row-keyboard-select-happy", async ({ page }) => {
    await page.goto("/");
    await waitForHydrated(page);
    const search = page.getByTestId("custom-row-search");
    const combobox = search.getByRole("combobox");
    await expect(combobox).toBeVisible({ timeout: 60_000 });
    await combobox.click();
    await expect(page.getByTestId("custom-row")).toHaveCount(2, { timeout: 30_000 });
    await expect(search.getByTestId("custom-value")).toHaveCount(0);
    await combobox.press("ArrowDown");
    await combobox.press("Enter");
    await expect(search.getByTestId("custom-value")).toHaveText(/Ada Lovelace|Bo Plain/);
    await expect(combobox).toHaveValue(/Ada Lovelace|Bo Plain/);
  });

  test("pw-search-picker-default-rows-have-no-selected-row-sad", async ({ page }) => {
    await page.goto("/");
    await waitForHydrated(page);
    const search = page.getByTestId("shell-chrome-search");
    const combobox = search.getByRole("combobox");
    await expect(combobox).toBeVisible({ timeout: 60_000 });
    await combobox.click();
    await expect(page.getByRole("option", { name: /Beacon Alpha/i })).toBeVisible({ timeout: 30_000 });
    await expect(page.getByTestId("custom-row")).toHaveCount(0);
    await page.getByRole("option", { name: /Beacon Alpha/i }).click();
    await expect(search.getByTestId("search-source-picker-selected")).toHaveCount(0);
  });

  test("pw-search-picker-local-filter-hides-server-match-sad", async ({ page }) => {
    await page.goto("/");
    await waitForHydrated(page);
    const combobox = page
      .getByTestId("server-match-local-filter-search")
      .getByRole("combobox");
    await expect(combobox).toBeVisible({ timeout: 60_000 });
    await combobox.click();
    // A title match proves the row came back from on_search.
    await combobox.fill("Gamma");
    await expect(page.getByRole("option", { name: /Beacon Gamma/i })).toBeVisible({
      timeout: 30_000,
    });
    await combobox.fill("ops@example.com");
    await expect(page.getByRole("option", { name: /Beacon Gamma/i })).toHaveCount(0);
  });
});

test.describe("pw-pages", () => {
  test("pw-coming-soon-page-happy", async ({ page }) => {
    await page.goto("/coming-soon");
    await waitForHydrated(page);
    await expect(page.getByTestId("unified-field-coming-soon-page")).toBeVisible({
      timeout: 60_000,
    });
  });

  test("pw-app-bar-back-link-narrow-happy", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("/coming-soon");
    await waitForHydrated(page);
    const back = page.getByTestId("app-bar-back-link");
    await expect(back).toBeVisible({ timeout: 60_000 });
    await expect(back).toContainText("Back to Home");
  });

  test("pw-app-bar-breadcrumbs-wide-happy", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 720 });
    await page.goto("/coming-soon");
    await waitForHydrated(page);
    await expect(page.getByTestId("unified-field-coming-soon-page")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.getByTestId("app-bar-back-link")).toHaveCount(0);
    await expect(page.getByTestId("app-bar")).toContainText("Coming soon");
  });

  test("pw-not-found-page-happy", async ({ page }) => {
    await page.goto("/404");
    await waitForHydrated(page);
    await expect(page.getByTestId("unified-field-not-found-page")).toBeVisible({
      timeout: 60_000,
    });
  });
});

test.describe("pw-auth-gates", () => {
  test("pw-auth-gate-unauthenticated-sad", async ({ page }) => {
    await seedAuth(page, "anonymous");
    await page.goto("/welcome");
    await waitForHydrated(page);
    // AccessGateDialog portals content; the testid wrapper stays an empty status node.
    await expect(page.getByTestId("auth-required-empty-state")).toBeAttached();
    await expect(page.getByRole("dialog")).toBeVisible({ timeout: 60_000 });
    await expect(page.getByText(/^Sign in to open /)).toBeVisible();
    await expect(page.getByText(/then you'll come back here/)).toBeVisible();
  });

  test("pw-auth-gate-signin-click-happy", async ({ page }) => {
    await seedAuth(page, "anonymous");
    await page.goto("/welcome");
    await waitForHydrated(page);
    await expect(page.getByText(/^Sign in to open /)).toBeVisible({
      timeout: 60_000,
    });
    await page.getByRole("button", { name: "Sign In", exact: true }).click();
    await expect(page).toHaveURL(/\/welcome/);
    await expect(page.getByTestId("auth-dialog-root")).toBeVisible({
      timeout: 30_000,
    });
    await expect(page.getByTestId("harness-auth-dialog-signin")).toBeAttached();
  });

  test("pw-session-expiry-reopens-signin-happy", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    await page.goto("/gate/session-expiry?tab=a");
    await waitForHydrated(page);
    await expect(page.getByTestId("gate-session-expiry-content")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.getByTestId("auth-dialog-root")).toHaveCount(0);
    await page.getByTestId("gate-session-expire").click();
    await expect(page.getByTestId("auth-dialog-root")).toBeVisible({
      timeout: 30_000,
    });
    await expect(page.getByTestId("harness-auth-dialog-signin")).toBeAttached();
    await expect(page).toHaveURL(/\/gate\/session-expiry\?tab=a$/);
  });

  test("pw-session-expiry-signout-no-dialog-sad", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    await page.goto("/gate/session-expiry?tab=a");
    await waitForHydrated(page);
    await expect(page.getByTestId("gate-session-expiry-content")).toBeVisible({
      timeout: 60_000,
    });
    await page.getByTestId("gate-session-sign-out").click();
    await expect(page.getByText(/^Sign in to open /)).toBeVisible({
      timeout: 30_000,
    });
    await expect(page.getByTestId("auth-dialog-root")).toHaveCount(0);
    await expect(page).toHaveURL(/\/gate\/session-expiry\?tab=a$/);
  });

  test("pw-welcome-authenticated-happy", async ({ page }) => {
    // Fresh member: no recent pages, nothing featured, nothing pinned.
    await seedAuth(page, "authenticated_verified", {
      usage_viewer: "e2e-welcome-empty",
    });
    await page.goto("/welcome");
    await waitForHydrated(page);
    await expect(page.getByTestId("auth-required-empty-state")).toHaveCount(0);
    await expect(page.getByTestId("e2e-auth-bootstrap")).toHaveAttribute(
      "data-auth",
      "authenticated_verified",
    );
    await expect(page.getByTestId("welcome-page")).toBeVisible({ timeout: 60_000 });
    await expect(page.locator("[data-layout]")).toHaveAttribute("data-layout", "first-visit", {
      timeout: 60_000,
    });
    await expect(page.getByTestId("welcome-start-here")).toBeVisible();
    await expect(page.getByTestId("welcome-pinned-empty")).toBeVisible({ timeout: 60_000 });
    await expect(page.getByTestId("popular-apps-card")).toBeVisible();
    // Members never see an empty Featured card.
    await expect(page.getByTestId("featured-apps-card")).toHaveCount(0);
    await expect(page.getByTestId("recent-pages-card")).toHaveCount(0);
    await expect(page.getByText("Useful links", { exact: true })).toHaveCount(0);
    await expect(page.getByText("Tips", { exact: true })).toHaveCount(0);
  });

  test("pw-welcome-usage-seeded-happy", async ({ page }) => {
    // Fixture/integ-style UI: seed injects Spectra rows (not emit→fetch E2E).
    const viewer = "e2e-welcome-seeded";
    const seed = await seedAuth(page, "authenticated_verified", {
      usage_viewer: viewer,
      page_views: [
        { app_id: "apps", age_secs: 40 },
        { app_id: "welcome", age_secs: 20 },
        { app_id: "apps", age_secs: 10 },
        // Other viewer: counts toward Popular, never toward this viewer's recents.
        { app_id: "help", viewer_key: "other-user", age_secs: 5 },
      ],
    });
    expect(seed.recent_preview ?? []).toEqual(
      expect.arrayContaining(["apps", "welcome"]),
    );
    expect(seed.recent_preview ?? []).not.toContain("help");

    await page.goto("/welcome");
    await waitForHydrated(page);
    await expect(page.getByTestId("welcome-page")).toBeVisible({ timeout: 60_000 });

    const popular = page.getByTestId("popular-apps-card");
    await expect(popular.getByTestId("app-link-apps")).toBeVisible({ timeout: 60_000 });
    // Fleet popular may include other viewers' apps.
    await expect(popular.getByTestId("app-link-help")).toBeVisible();
    await expect(popular).toContainText("Nobody's own visits are shown.");
  });

  test("pw-welcome-usage-emit-fetch-happy", async ({ page }) => {
    const viewer = "e2e-welcome-emit-fetch";
    await seedAuth(page, "authenticated_verified", {
      usage_viewer: viewer,
    });
    // PageViewTracker saves the page from a server fn call a moment after the
    // page renders; Welcome reads the saved pages once, so wait for that call.
    const pageViewSaved = page.waitForResponse(
      (res) => res.url().includes("record_page_view") && res.request().method() === "POST",
      { timeout: 60_000 },
    );
    await page.goto("/apps", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("apps-index-page")).toBeVisible({
      timeout: 60_000,
    });
    expect((await pageViewSaved).ok()).toBe(true);
    // PageViewTracker saves /apps as the last page in Apps; Welcome lists it.
    await page.goto("/welcome", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("welcome-page")).toBeVisible({ timeout: 60_000 });

    const recent = page.getByTestId("recent-pages-card");
    await expect(recent.getByTestId("recent-page-apps")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.locator("[data-layout]")).toHaveAttribute("data-layout", "returning");
  });

  test("pw-welcome-admin-unauthenticated-sad", async ({ page }) => {
    await seedAuth(page, "anonymous");
    await page.goto("/welcome/admin");
    await waitForHydrated(page);
    await expect(page.getByTestId("auth-required-empty-state")).toBeAttached();
    await expect(page.getByRole("dialog")).toBeVisible({ timeout: 60_000 });
  });

  test("pw-auth-gate-unverified-email-sad", async ({ page }) => {
    await seedAuth(page, "authenticated_unverified");
    await page.goto("/gate/email");
    await waitForHydrated(page);
    await expect(
      page.getByTestId("email-verification-required-empty-state"),
    ).toBeAttached();
    await expect(page.getByRole("dialog")).toBeVisible({ timeout: 60_000 });
    await expect(page.getByText(/^Verify your email to open /)).toBeVisible();
    // This host mounts no Lepton account settings, so the gate says so instead of a dead button.
    await expect(page.getByText(/Account settings aren't on this site/)).toBeVisible();
    await expect(page.getByRole("button", { name: "Account Settings" })).toHaveCount(0);
  });

  test("pw-auth-gate-permission-denied-sad", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    await page.goto("/gate/permission");
    await waitForHydrated(page);
    await expect(page.getByTestId("permission-required-empty-state")).toBeAttached();
    await expect(page.getByRole("dialog")).toBeVisible({ timeout: 60_000 });
    await expect(page.getByText("You need the e2e.permission.deny permission")).toBeVisible();
  });

  test("pw-auth-gate-permission-allow-happy", async ({ page }) => {
    await seedAuth(page, "authenticated_verified", { permission_allow: true });
    await page.goto("/gate/permission-allow");
    await waitForHydrated(page);
    await expect(page.getByTestId("gate-permission-allow-content")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.getByTestId("permission-required-empty-state")).toHaveCount(0);
  });

  test("pw-auth-gate-permission-request-redirect-sad", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    await page.goto("/gate/permission");
    await waitForHydrated(page);
    await expect(page.getByTestId("permission-required-empty-state")).toBeAttached();
    await expect(page.getByRole("dialog")).toBeVisible({ timeout: 60_000 });
    // No Gauge permissions page on this host, so no Request Permission button to a missing page.
    // The host shares a request port instead, so the gate asks in place.
    await expect(page.getByRole("button", { name: "Request Permission" })).toHaveCount(0);
    await expect(page.getByRole("button", { name: "Request access" })).toBeVisible();
    await expect(page.getByText(/^Request it here\./)).toBeVisible();
  });

  test("pw-auth-gate-request-access-in-place-happy", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    await page.goto("/");
    await waitForHydrated(page);
    await page.getByTestId("nav-gate-permission").click();
    await expect(page).toHaveURL(/\/gate\/permission$/);
    await page.getByRole("button", { name: "Request access" }).click({ timeout: 60_000 });
    await expect(page.getByTestId("permission-request-target").locator("input")).toHaveValue(
      "e2e.permission.deny",
      { timeout: 30_000 },
    );
    await page.getByTestId("permission-request-reason").locator("textarea").fill("Reviewing gate copy");
    await page.getByTestId("permission-request-send").click();
    // The gate comes back with the request marked sent, still on the gated page.
    await expect(page.getByTestId("permission-request-sent")).toBeVisible({ timeout: 30_000 });
    await expect(page.getByText("You need the e2e.permission.deny permission")).toBeVisible();
    await expect(page).toHaveURL(/\/gate\/permission$/);
  });

  test("pw-auth-gate-esc-closes-sad", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    await page.goto("/");
    await waitForHydrated(page);
    await page.getByTestId("nav-gate-permission").click();
    await expect(page).toHaveURL(/\/gate\/permission$/);
    await expect(page.getByRole("dialog")).toBeVisible({ timeout: 60_000 });
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toHaveCount(0, { timeout: 30_000 });
    // Esc leaves the way Take me back does: back to the page before the gate.
    await expect(page).toHaveURL(/\/$/, { timeout: 30_000 });
  });

  test("pw-auth-gate-close-button-happy", async ({ page }) => {
    await seedAuth(page, "authenticated_unverified");
    await page.goto("/");
    await waitForHydrated(page);
    await page.getByTestId("nav-gate-email").click();
    await expect(page).toHaveURL(/\/gate\/email$/);
    await expect(page.getByRole("dialog")).toBeVisible({ timeout: 60_000 });
    await page.getByRole("button", { name: "Close", exact: true }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0, { timeout: 30_000 });
    await expect(page).toHaveURL(/\/$/, { timeout: 30_000 });
  });

  test("pw-auth-gate-permission-check-failed-sad", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    // Fail the browser's permission check; reach the gate client-side so the check runs here.
    await page.route(/check_permission_by_name/i, (route) =>
      route.fulfill({ status: 500, body: "check failed" }),
    );
    await page.goto("/");
    await waitForHydrated(page);
    await page.getByTestId("nav-gate-permission").click();
    await expect(page).toHaveURL(/\/gate\/permission$/);
    await expect(page.getByTestId("permission-check-failed")).toBeAttached({ timeout: 60_000 });
    await expect(
      page.getByText("Couldn't check your access. Try again in a moment."),
    ).toBeVisible({ timeout: 60_000 });
    // A failed check is not a denial.
    await expect(page.getByText("You need the e2e.permission.deny permission")).toHaveCount(0);
    await page.unroute(/check_permission_by_name/i);
    await page.getByRole("button", { name: "Try again" }).click();
    await expect(page.getByText("You need the e2e.permission.deny permission")).toBeVisible({
      timeout: 60_000,
    });
  });
});

test.describe("pw-apps", () => {
  test("pw-apps-index-list-filter-happy", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    await page.goto("/apps", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("apps-index-page")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.getByTestId("app-card-apps")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.getByTestId("app-card-welcome")).toBeVisible();

    const search = page.getByPlaceholder("Search apps");
    await search.fill("Welcome");
    await expect(page.getByTestId("app-card-welcome")).toBeVisible({
      timeout: 30_000,
    });
    await expect(page.getByTestId("app-card-apps")).toHaveCount(0);
  });

  test("pw-apps-index-filter-empty-sad", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    await page.goto("/apps", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("apps-index-page")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.getByTestId("app-card-apps")).toBeVisible({
      timeout: 60_000,
    });

    await page.getByPlaceholder("Search apps").fill("zz-no-such-product-app");
    await expect(page.getByTestId("app-card-apps")).toHaveCount(0, {
      timeout: 30_000,
    });
    await expect(page.getByTestId("app-card-welcome")).toHaveCount(0);
    await expect(page.getByText("No apps match \u201czz-no-such-product-app\u201d")).toBeVisible();
    await expect(page.getByText("No apps registered")).toHaveCount(0);
    await page.getByRole("button", { name: "Clear search" }).click();
    await expect(page.getByTestId("app-card-apps")).toBeVisible({ timeout: 30_000 });
  });

  test("pw-apps-card-open-goes-to-app-happy", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    await page.goto("/apps", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    const card = page.getByTestId("app-card-welcome");
    await expect(card).toBeVisible({ timeout: 60_000 });
    await expect(card.getByRole("link", { name: /^About / })).toHaveAttribute("href", "/apps/welcome");
    // Open skips the details page and goes straight to the app.
    await card.getByRole("link", { name: /^Open / }).click();
    await expect(page).toHaveURL(/\/welcome$/, { timeout: 60_000 });
  });

  test("pw-apps-index-first-page-failed-sad", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    // Fail the browser's first-page fetch; open the directory client-side so it runs here.
    await page.route(/get_apps_page/i, (route) =>
      route.fulfill({ status: 500, body: "registry down" }),
    );
    await page.goto("/");
    await waitForHydrated(page);
    await page.getByTestId("nav-apps").click();
    await expect(page).toHaveURL(/\/apps$/);
    await expect(page.getByTestId("apps-index-error")).toBeVisible({ timeout: 60_000 });
    await expect(page.getByText("Couldn't load the apps. Try again in a moment.")).toBeVisible();
    await expect(page.getByText("No apps registered")).toHaveCount(0);
    await page.unroute(/get_apps_page/i);
    await page.getByRole("button", { name: "Try again" }).click();
    await expect(page.getByTestId("app-card-apps")).toBeVisible({ timeout: 60_000 });
  });

  test("pw-apps-detail-happy", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    // Prefer index → Open over hard-nav to `/apps/apps`: full SSR of the detail
    // page can panic the e2e host (orbital StyleRegistry dispose mid-request).
    await page.goto("/apps", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("app-card-apps")).toBeVisible({
      timeout: 60_000,
    });
    await page.getByTestId("app-card-apps").getByRole("link", { name: /^About / }).click();
    await expect(page.getByTestId("app-detail-page")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.getByTestId("app-detail-not-found")).toHaveCount(0);

    // The app bar trail reads Apps (a link back to the directory), then the app.
    await page.setViewportSize({ width: 1280, height: 720 });
    const bar = page.getByTestId("app-bar");
    // This app is itself called Apps: the current crumb is its name, no href.
    const current = bar.locator('[aria-current="page"]');
    await expect(current).toHaveText("Apps", { timeout: 30_000 });
    await expect(current).not.toHaveAttribute("href", /.*/);
    await expect(bar.locator('a[href="/apps"]')).toHaveText("Apps");
    await expect(page.getByRole("button", { name: /back to apps/i })).toHaveCount(0);
  });

  test("pw-apps-detail-overview-links-happy", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    await page.goto("/apps", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("app-card-apps")).toBeVisible({
      timeout: 60_000,
    });
    await page.getByTestId("app-card-apps").getByRole("link", { name: /^About / }).click();
    await expect(page.getByTestId("app-detail-page")).toBeVisible({
      timeout: 60_000,
    });

    const github = page.getByTestId("app-overview-github");
    await expect(github).toBeVisible({ timeout: 30_000 });
    await expect(github).toHaveAttribute(
      "href",
      "https://github.com/unified-field-dev/unified-field-product",
    );
    const [githubTab] = await Promise.all([
      page.waitForEvent("popup"),
      github.click(),
    ]);
    await expect(githubTab).toHaveURL(
      "https://github.com/unified-field-dev/unified-field-product",
      { timeout: 60_000 },
    );
    await githubTab.close();

    const docs = page.getByTestId("app-overview-docs");
    await expect(docs).toBeVisible();
    await expect(docs).toHaveAttribute("href", "https://docs.rs/uf-apps");
    const [docsTab] = await Promise.all([
      page.waitForEvent("popup"),
      docs.click(),
    ]);
    await expect(docsTab).toHaveURL(/https:\/\/docs\.rs\/uf-apps\/?/, {
      timeout: 60_000,
    });
    await docsTab.close();
  });

  test("pw-apps-detail-overview-links-absent-sad", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    await page.goto("/apps", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("app-card-welcome")).toBeVisible({
      timeout: 60_000,
    });
    await page
      .getByTestId("app-card-welcome")
      .getByRole("link", { name: /^About / })
      .click();
    await expect(page.getByTestId("app-detail-page")).toBeVisible({
      timeout: 60_000,
    });
    // Welcome registers a repository for Help filing; docs.rs still absent (no crate_name).
    await expect(page.getByTestId("app-overview-github")).toBeVisible();
    await expect(page.getByTestId("app-overview-docs")).toHaveCount(0);
  });

  test("pw-apps-detail-unknown-sad", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    await page.goto("/apps/zz-no-such-app", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("app-detail-page")).toBeVisible({
      timeout: 60_000,
    });
    const notFound = page.getByTestId("app-detail-not-found");
    await expect(notFound).toBeVisible({ timeout: 30_000 });
    await expect(notFound).toContainText("No app called zz-no-such-app");
    await notFound.getByTestId("app-detail-browse-apps").click();
    await expect(page).toHaveURL(/\/apps\/?$/, { timeout: 30_000 });
  });

  test("pw-apps-detail-extension-slot-renders-happy", async ({ page }) => {
    // Magnon DESIGN.md M0b P2: DetailExtensionKind::UfAppDetail actually mounts
    // below AppOverviewCard and threads the real app slug as scope_id — this host
    // force-links a test-only probe contribution (detail_extension_fixture.rs).
    await seedAuth(page, "authenticated_verified");

    await page.goto("/apps", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await page.getByTestId("app-card-apps").getByRole("link", { name: /^About / }).click();
    await expect(page.getByTestId("app-detail-page")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.getByTestId("uf-app-detail-extension-probe")).toHaveText("apps", {
      timeout: 30_000,
    });

    await page.goto("/apps", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await page.getByTestId("app-card-welcome").getByRole("link", { name: /^About / }).click();
    await expect(page.getByTestId("app-detail-page")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.getByTestId("uf-app-detail-extension-probe")).toHaveText("welcome", {
      timeout: 30_000,
    });
  });

  test("pw-apps-detail-extension-slot-absent-unknown-sad", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    await page.goto("/apps/zz-no-such-app", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("app-detail-page")).toBeVisible({
      timeout: 60_000,
    });
    const notFound = page.getByTestId("app-detail-not-found");
    await expect(notFound).toBeVisible({ timeout: 30_000 });
    await expect(notFound).toContainText("No app called zz-no-such-app");
    await expect(page.getByTestId("uf-app-detail-extension-probe")).toHaveCount(0);
  });
});

test.describe("pw-apps-launcher", () => {
  test("pw-apps-launcher-open-empty-happy", async ({ page }) => {
    await page.goto("/");
    await waitForHydrated(page);
    await page.getByTestId("app-bar-apps").getByRole("button").click();
    await expect(page.getByTestId("apps-launcher-dialog")).toBeVisible({
      timeout: 30_000,
    });
    // Every registered app is listed before anything is typed.
    await expect(page.getByTestId("apps-launcher-result-welcome")).toBeVisible({
      timeout: 30_000,
    });
    await expect(page.getByTestId("apps-launcher-result-apps")).toBeVisible();
    await expect(page.getByTestId("apps-launcher-directory-link")).toHaveText("All apps");
  });

  test("pw-apps-launcher-typeahead-filter-happy", async ({ page }) => {
    await page.goto("/");
    await waitForHydrated(page);
    await page.getByTestId("app-bar-apps").getByRole("button").click();
    await expect(page.getByTestId("apps-launcher-dialog")).toBeVisible({
      timeout: 30_000,
    });
    const search = page
      .getByTestId("apps-launcher-search")
      .getByPlaceholder("Search apps");
    await search.fill("Welcome");
    await expect(page.getByTestId("apps-launcher-result-welcome")).toBeVisible({
      timeout: 30_000,
    });
    await expect(page.getByTestId("apps-launcher-result-apps")).toHaveCount(0);
  });

  test("pw-apps-launcher-filter-empty-sad", async ({ page }) => {
    await page.goto("/");
    await waitForHydrated(page);
    await page.getByTestId("app-bar-apps").getByRole("button").click();
    await expect(page.getByTestId("apps-launcher-dialog")).toBeVisible({
      timeout: 30_000,
    });
    await page
      .getByTestId("apps-launcher-search")
      .getByPlaceholder("Search apps")
      .fill("zz-no-such-product-app");
    await expect(page.getByTestId("apps-launcher-empty-no-match")).toBeVisible({
      timeout: 30_000,
    });
    await expect(page.locator("[data-testid^='apps-launcher-result-']")).toHaveCount(0);
  });

  test("pw-apps-launcher-select-navigate-happy", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    await page.goto("/");
    await waitForHydrated(page);
    await page.getByTestId("app-bar-apps").getByRole("button").click();
    await expect(page.getByTestId("apps-launcher-dialog")).toBeVisible({
      timeout: 30_000,
    });
    await page
      .getByTestId("apps-launcher-search")
      .getByPlaceholder("Search apps")
      .fill("Welcome");
    await expect(page.getByTestId("apps-launcher-result-welcome")).toBeVisible({
      timeout: 30_000,
    });
    await page.getByTestId("apps-launcher-result-welcome").click();
    // Same page the directory card's link opens.
    await expect(page).toHaveURL(/\/apps\/welcome\/?$/, { timeout: 60_000 });
    await expect(page.getByTestId("apps-launcher-dialog")).toBeHidden();
  });

  test("pw-apps-launcher-dismiss-esc-happy", async ({ page }) => {
    await page.goto("/");
    await waitForHydrated(page);
    await page.getByTestId("app-bar-apps").getByRole("button").click();
    await expect(page.getByTestId("apps-launcher-dialog")).toBeVisible({
      timeout: 30_000,
    });
    await page.keyboard.press("Escape");
    // Dialog keeps the surface in the DOM when closed; assert not visible.
    await expect(page.getByTestId("apps-launcher-dialog")).toBeHidden({
      timeout: 30_000,
    });
    await expect(page.getByTestId("apps-launcher-result-welcome")).toBeHidden();
    await expect(page).toHaveURL(/\/$/);
  });

  test("pw-apps-launcher-mobile-open-empty-happy", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("/");
    await waitForHydrated(page);
    await page.getByTestId("app-bar-apps").getByRole("button").click();
    await expect(page.getByTestId("apps-launcher-dialog")).toBeVisible({
      timeout: 30_000,
    });
    // Below Md the launcher is AdaptiveSheet's bottom sheet, not a centred Dialog.
    const sheet = page.locator(".orbital-overlay-drawer--position-bottom");
    await expect(sheet).toBeVisible();
    await expect(sheet.getByTestId("apps-launcher-dialog")).toBeVisible();
    const box = await sheet.boundingBox();
    expect(box, "sheet bounding box").toBeTruthy();
    expect(box!.y + box!.height).toBeGreaterThanOrEqual(844 - 2);
    await expect(page.getByTestId("apps-launcher-result-welcome")).toBeVisible({
      timeout: 30_000,
    });
    await expect(page.getByTestId("apps-launcher-result-apps")).toBeVisible();
  });

  test("pw-apps-launcher-mobile-select-navigate-happy", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await seedAuth(page, "authenticated_verified");
    await page.goto("/");
    await waitForHydrated(page);
    await page.getByTestId("app-bar-apps").getByRole("button").click();
    await expect(page.getByTestId("apps-launcher-dialog")).toBeVisible({
      timeout: 30_000,
    });
    await page
      .getByTestId("apps-launcher-search")
      .getByPlaceholder("Search apps")
      .fill("Welcome");
    await expect(page.getByTestId("apps-launcher-result-welcome")).toBeVisible({
      timeout: 30_000,
    });
    await page.getByTestId("apps-launcher-result-welcome").click();
    // Same page the directory card's link opens.
    await expect(page).toHaveURL(/\/apps\/welcome\/?$/, { timeout: 60_000 });
    await expect(page.getByTestId("apps-launcher-dialog")).toBeHidden();
  });
});

test.describe("auth-and-notifications-routes", () => {
  test("pw-auth-index-redirects-to-signin", async ({ page }) => {
    await page.goto("/auth", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page).toHaveURL(/\/auth\/signin\/?/, { timeout: 60_000 });
    await expect(page.getByText("Coming Soon", { exact: true })).toHaveCount(0);
  });
});
