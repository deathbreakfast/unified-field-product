import {
  test,
  expect,
  readHelpVisits,
  seedAuth,
  seenKeys,
  waitForHydrated,
  walkTour,
} from "./fixtures";

async function openHelpMenu(page: import("@playwright/test").Page) {
  const trigger = page.getByTestId("app-bar-help").getByRole("button", { name: /^Help$/i });
  await expect(trigger).toBeVisible();
  await trigger.click();
  await expect(page.getByTestId("help-menu-panel")).toBeVisible();
}

/** Click Next until the step with this body testid shows. */
async function advanceToStep(page: import("@playwright/test").Page, testid: string) {
  const footer = page.locator('[data-testid="spotlight-footer"]:visible');
  const target = page.getByTestId(testid);
  await expect(footer).toBeVisible({ timeout: 60_000 });
  for (let i = 0; i < 10; i++) {
    if (await target.isVisible()) {
      return;
    }
    await footer.getByTestId("spotlight-tour-next").click({ force: true });
    await page.waitForTimeout(300);
  }
  await expect(target).toBeVisible({ timeout: 10_000 });
}

async function completeVisibleTour(page: import("@playwright/test").Page) {
  const footer = page.locator('[data-testid="spotlight-footer"]:visible');
  const next = footer.getByTestId("spotlight-tour-next");
  await expect(footer).toBeVisible({ timeout: 60_000 });
  for (let i = 0; i < 16; i++) {
    if ((await footer.count()) === 0) {
      break;
    }
    // The tour can close between the count and the click; don't wait out the test on it.
    try {
      await next.click({ force: true, timeout: 2_000 });
    } catch {
      continue;
    }
    try {
      await expect(footer).toHaveCount(0, { timeout: 2_000 });
      break;
    } catch {
      /* more steps */
    }
  }
  await expect(footer).toHaveCount(0, { timeout: 30_000 });
  // Progress saves to the server in the background; let it land before the next navigation.
  await page.waitForLoadState("networkidle");
}

test.describe("help-spotlight", () => {
  test("help-spotlight-once-anon", async ({ page }) => {
    await seedAuth(page, "anonymous", { help_tour: true });
    await page.goto("/coming-soon", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("help-tour-player")).toBeAttached();
    await expect(page.getByTestId("help-step-coming-soon")).toBeVisible({ timeout: 60_000 });
    await completeVisibleTour(page);

    await page.goto("/coming-soon", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("help-step-coming-soon")).toHaveCount(0);
    await expect(page.locator('[data-testid="spotlight-footer"]:visible')).toHaveCount(0);
  });

  test("help-spotlight-once-authed", async ({ page }) => {
    await seedAuth(page, "authenticated_verified", { help_tour: true });
    await page.goto("/apps", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("help-step-apps-search")).toBeVisible({ timeout: 60_000 });
    await completeVisibleTour(page);

    await page.reload({ waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("help-step-apps-search")).toHaveCount(0);
  });

  test("help-spotlight-replay-current-route", async ({ page }) => {
    await seedAuth(page, "anonymous", { help_tour: true });
    await page.goto("/coming-soon", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("help-step-coming-soon")).toBeVisible({ timeout: 60_000 });
    await completeVisibleTour(page);
    await expect(page.getByTestId("help-step-coming-soon")).toHaveCount(0);

    await openHelpMenu(page);
    await page.getByTestId("help-menu-replay-tour").click({ force: true });
    await expect(page.getByTestId("help-step-coming-soon")).toBeVisible({ timeout: 60_000 });
  });

  test("help-spotlight-replay-does-not-affect-other-route", async ({ page }) => {
    await seedAuth(page, "authenticated_verified", { help_tour: true, featured: ["apps"] });
    await page.goto("/welcome", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await advanceToStep(page, "help-step-welcome-featured");
    await completeVisibleTour(page);

    await page.goto("/apps", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("help-step-apps-search")).toBeVisible({ timeout: 60_000 });
    await completeVisibleTour(page);

    await openHelpMenu(page);
    await page.getByTestId("help-menu-replay-tour").click({ force: true });
    await expect(page.getByTestId("help-step-apps-search")).toBeVisible({ timeout: 60_000 });
    await completeVisibleTour(page);

    await page.goto("/welcome", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("help-step-welcome-featured")).toHaveCount(0);
  });

  test("help-spotlight-mobile-viewport", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await seedAuth(page, "anonymous", { help_tour: true });
    await page.goto("/coming-soon", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("help-step-coming-soon")).toBeVisible({ timeout: 60_000 });
    await expect(page.locator('[data-testid="spotlight-footer"]:visible')).toBeVisible();
    await completeVisibleTour(page);

    await openHelpMenu(page);
    await expect(page.getByTestId("help-menu-report-bug")).toBeVisible();
  });

  test("help-spotlight-unanchored-centered", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 720 });
    await seedAuth(page, "anonymous", { help_tour: true });
    await page.goto("/coming-soon", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);

    const step = page.getByTestId("help-step-coming-soon");
    await expect(step).toBeVisible({ timeout: 60_000 });
    await expect(page.locator('[data-testid="spotlight-header"]:visible')).toHaveText(
      "Coming Soon Intro",
    );

    const panel = page.locator(".orbital-popover-shell.orbital-spotlight").filter({
      has: step,
    });
    await expect(panel).toBeVisible();
    const box = await panel.boundingBox();
    expect(box).toBeTruthy();
    const vp = page.viewportSize();
    expect(vp).toBeTruthy();
    if (!box || !vp) {
      return;
    }
    const centerX = box.x + box.width / 2;
    const centerY = box.y + box.height / 2;
    // Viewport-centered (no `spotlight` id) — allow layout chrome slack.
    expect(Math.abs(centerX - vp.width / 2)).toBeLessThan(vp.width * 0.2);
    expect(Math.abs(centerY - vp.height / 2)).toBeLessThan(vp.height * 0.25);
  });
  test("help-spotlight-apps-application-cards", async ({ page }) => {
    await seedAuth(page, "authenticated_verified", { help_tour: true });
    await page.goto("/apps", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("help-step-apps-search")).toBeVisible({ timeout: 60_000 });
    const footer = page.locator('[data-testid="spotlight-footer"]:visible');
    await footer.getByTestId("spotlight-tour-next").click({ force: true });
    await expect(page.getByTestId("help-step-apps-application-cards")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.locator("#apps-first-application-card")).toBeVisible();
  });

  test("help-spotlight-app-detail-more-information", async ({ page }) => {
    await seedAuth(page, "authenticated_verified", { help_tour: true });
    await page.goto("/apps/welcome", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("help-step-app-overview-more-information")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.locator("#app-overview-more-information")).toBeVisible();
  });

  test("help-spotlight-skips-signin-gate", async ({ page }) => {
    await seedAuth(page, "anonymous", { help_tour: true });
    await page.goto("/welcome", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("auth-required-empty-state")).toBeAttached();
    await expect(page.getByText(/^Sign in to open /)).toBeVisible({ timeout: 60_000 });
    await expect(page.getByTestId("help-step-welcome-featured")).toHaveCount(0);
    await expect(page.locator('[data-testid="spotlight-footer"]:visible')).toHaveCount(0);

    await page.goto("/apps", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("auth-required-empty-state")).toBeAttached();
    await expect(page.getByTestId("help-step-apps-search")).toHaveCount(0);
    await expect(page.locator('[data-testid="spotlight-footer"]:visible')).toHaveCount(0);
  });

  test("help-spotlight-skips-permission-gate", async ({ page }) => {
    await seedAuth(page, "authenticated_verified", { help_tour: true });
    await page.goto("/gate/permission", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("permission-required-empty-state")).toBeAttached();
    await expect(page.getByText("You need the e2e.permission.deny permission")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.getByTestId("help-step-gate-permission")).toHaveCount(0);
    await expect(page.locator('[data-testid="spotlight-footer"]:visible')).toHaveCount(0);
  });

  test("help-spotlight-welcome-anchored-featured", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 720 });
    await seedAuth(page, "authenticated_verified", { help_tour: true, featured: ["apps"] });
    await page.goto("/welcome", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await advanceToStep(page, "help-step-welcome-featured");
    await expect(page.locator("#welcome-featured-card")).toBeVisible();
  });
});

test.describe("help-spotlight-welcome-notifications", () => {
  test("help-spotlight-welcome-first-visit-steps", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await seedAuth(page, "authenticated_verified", { help_tour: true, featured: ["apps"] });
    await page.goto("/welcome", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    const visits = await walkTour(
      page,
      [
        { testid: "help-step-welcome-start-here", anchor: "welcome-start-here-card" },
        { testid: "help-step-welcome-search", anchor: "welcome-search-row" },
        { testid: "help-step-welcome-pinned", anchor: "welcome-pinned-card" },
        { testid: "help-step-welcome-featured", anchor: "welcome-featured-card" },
        { testid: "help-step-welcome-popular", anchor: "welcome-popular-apps-card" },
      ],
      ["help-step-welcome-waiting", "help-step-welcome-recent"],
    );
    expect(seenKeys(visits, "/welcome")).toEqual([
      "welcome-featured",
      "welcome-pinned",
      "welcome-popular",
      "welcome-search",
      "welcome-start-here",
    ]);
  });

  test("help-spotlight-welcome-returning-steps", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await seedAuth(page, "authenticated_verified", {
      help_tour: true,
      featured: ["apps"],
      pinned: ["apps"],
      recent_pages: [{ app_id: "apps", title: "Apps", route: "/apps" }],
    });
    await page.goto("/welcome", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await walkTour(
      page,
      [
        { testid: "help-step-welcome-search", anchor: "welcome-search-row" },
        { testid: "help-step-welcome-waiting", anchor: "welcome-waiting-card" },
        { testid: "help-step-welcome-recent", anchor: "welcome-recent-apps-card" },
        { testid: "help-step-welcome-pinned", anchor: "welcome-pinned-card" },
        { testid: "help-step-welcome-featured", anchor: "welcome-featured-card" },
        { testid: "help-step-welcome-popular", anchor: "welcome-popular-apps-card" },
      ],
      ["help-step-welcome-start-here"],
    );
  });

  test("help-spotlight-notifications-inbox-steps", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await seedAuth(page, "authenticated_verified", {
      help_tour: true,
      notifications: [{ kind: "welcome.e2e_assigned", title: "Ada Mensah assigned you a task" }],
    });
    await page.goto("/notifications", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await advanceToStep(page, "help-step-notifications-tabs");
    await expect(page.locator("#notifications-inbox-tabs")).toBeVisible();
    await advanceToStep(page, "help-step-notifications-row-menu");
    await expect(page.locator("#notifications-inbox-list")).toBeVisible();
    await advanceToStep(page, "help-step-notifications-preferences");
    await expect(page.locator("#notifications-preferences-button")).toBeVisible();
  });

  test("help-spotlight-notification-preferences-steps", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await seedAuth(page, "authenticated_verified", { help_tour: true });
    await page.goto("/notifications/preferences", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await advanceToStep(page, "help-step-notification-prefs-kinds");
    await expect(page.locator("#notification-prefs-kinds")).toBeVisible();
    await advanceToStep(page, "help-step-notification-prefs-delivery");
    await expect(page.locator("#notification-prefs-delivery")).toBeVisible();
  });
});

test.describe("help-tour-finish", () => {
  test("help-tour-finish-mark-seen-ok", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 720 });
    const statuses: number[] = [];
    const consoleErrors: string[] = [];
    page.on("response", (r) => {
      if (r.url().includes("help_mark_steps_seen")) statuses.push(r.status());
    });
    page.on("console", (m) => {
      if (m.type() === "error") consoleErrors.push(m.text());
    });
    await seedAuth(page, "authenticated_verified", { help_tour: true, featured: ["apps"] });
    await page.goto("/welcome", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await advanceToStep(page, "help-step-welcome-featured");
    await completeVisibleTour(page);
    await expect.poll(() => statuses.length, { timeout: 15_000 }).toBeGreaterThan(0);
    expect(statuses.every((s) => s === 200)).toBe(true);
    await page.getByTestId("nav-notifications-inbox").click({ force: true }).catch(() => {});
    expect(consoleErrors.filter((e) => /closure invoked recursively/.test(e))).toEqual([]);
  });
});

test.describe("help-spotlight-deferred", () => {
  const ROUTE = "/help-fixture/deferred";
  const INTRO = { testid: "help-step-deferred-intro", anchor: null };
  const BELOW_FOLD = {
    testid: "help-step-deferred-below-fold",
    anchor: "help-fixture-below-fold",
  };
  const MOUNTED = { testid: "help-step-deferred-mounted", anchor: "help-fixture-mounted" };
  const CSS_HIDDEN = {
    testid: "help-step-deferred-css-hidden",
    anchor: "help-fixture-css-hidden",
  };
  const footer = (page: import("@playwright/test").Page) =>
    page.locator('[data-testid="spotlight-footer"]:visible');

  async function openFixture(page: import("@playwright/test").Page) {
    await page.setViewportSize({ width: 1280, height: 720 });
    await seedAuth(page, "anonymous", { help_tour: true });
    await page.goto(ROUTE, { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("help-fixture-deferred")).toBeVisible();
  }

  /** First visit: intro + below-fold only. */
  async function walkInitialTour(page: import("@playwright/test").Page) {
    return walkTour(page, [INTRO, BELOW_FOLD], [MOUNTED.testid, CSS_HIDDEN.testid]);
  }

  test("help-spotlight-only-visible-anchors", async ({ page }) => {
    await openFixture(page);
    await expect(page.locator("#help-fixture-mounted")).toHaveCount(0);
    await expect(page.locator("#help-fixture-css-hidden")).toBeHidden();

    const visits = await walkInitialTour(page);
    expect(seenKeys(visits, ROUTE)).toEqual(["deferred-below-fold", "deferred-intro"]);
  });

  test("help-spotlight-anchor-mounts-later", async ({ page }) => {
    await openFixture(page);
    await walkInitialTour(page);

    await page.getByTestId("help-fixture-reveal-mount").click();
    const visits = await walkTour(page, [MOUNTED], [INTRO.testid, CSS_HIDDEN.testid]);
    expect(seenKeys(visits, ROUTE)).toEqual([
      "deferred-below-fold",
      "deferred-intro",
      "deferred-mounted",
    ]);
  });

  test("help-spotlight-css-hidden-anchor-waits", async ({ page }) => {
    await openFixture(page);
    await walkInitialTour(page);

    const hidden = page.locator("#help-fixture-css-hidden");
    await expect(hidden).toBeAttached();
    await expect(hidden).toBeHidden();
    await expect(page.getByTestId(CSS_HIDDEN.testid)).toHaveCount(0);
    await expect(footer(page)).toHaveCount(0);
    expect(seenKeys(await readHelpVisits(page), ROUTE)).not.toContain("deferred-css-hidden");

    await page.getByTestId("help-fixture-reveal-css").click();
    const visits = await walkTour(page, [CSS_HIDDEN], [INTRO.testid, MOUNTED.testid]);
    expect(seenKeys(visits, ROUTE)).toContain("deferred-css-hidden");
  });

  test("help-spotlight-never-visible-stays-pending", async ({ page }) => {
    await openFixture(page);
    await walkInitialTour(page);

    await page.reload({ waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("help-fixture-deferred")).toBeVisible();
    // Two poll intervals would have opened a tour by now if one were presentable.
    await page.waitForTimeout(1_500);
    await expect(footer(page)).toHaveCount(0);
    const seen = seenKeys(await readHelpVisits(page), ROUTE);
    expect(seen).not.toContain("deferred-mounted");
    expect(seen).not.toContain("deferred-css-hidden");

    await page.getByTestId("help-fixture-reveal-mount").click();
    await walkTour(page, [MOUNTED], [INTRO.testid, BELOW_FOLD.testid, CSS_HIDDEN.testid]);
  });

  test("help-spotlight-replay-respects-visibility", async ({ page }) => {
    await openFixture(page);
    await walkInitialTour(page);
    await page.getByTestId("help-fixture-reveal-mount").click();
    await walkTour(page, [MOUNTED]);
    await page.getByTestId("help-fixture-reveal-css").click();
    await walkTour(page, [CSS_HIDDEN]);

    // Reload resets the toggles; only the intro and below-fold anchors are on screen.
    await page.reload({ waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(footer(page)).toHaveCount(0);
    await openHelpMenu(page);
    await page.getByTestId("help-menu-replay-tour").click({ force: true });
    await walkInitialTour(page);

    await page.getByTestId("help-fixture-reveal-mount").click();
    await walkTour(page, [MOUNTED], [CSS_HIDDEN.testid]);
  });
});

test.describe("help-report", () => {
  async function openReportDialog(
    page: import("@playwright/test").Page,
    menuTestId: string,
    dialogTestId: string,
  ) {
    await openHelpMenu(page);
    await page.getByTestId(menuTestId).click({ force: true });
    const dialog = page.getByTestId(dialogTestId);
    await expect(dialog).toBeVisible();
    return dialog;
  }

  test("help-report-bug-intro-and-form", async ({ page }) => {
    await seedAuth(page, "authenticated_verified", { help_tour: true });
    await page.goto("/apps", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    if ((await page.getByTestId("help-step-apps-search").count()) > 0) {
      await completeVisibleTour(page);
    }

    const dialog = await openReportDialog(
      page,
      "help-menu-report-bug",
      "help-report-dialog-bug",
    );
    const openGithub = dialog.getByTestId("help-report-open-github").getByRole("link");
    await expect(openGithub).toBeVisible({ timeout: 30_000 });
    await expect(openGithub).toHaveAttribute("href", /\/issues\/new\?labels=bug/);
    const noAccount = dialog.getByTestId("help-report-no-account");
    await expect(noAccount).toBeEnabled();
    await noAccount.click();
    await expect(dialog.getByTestId("help-report-submit")).toBeVisible({
      timeout: 30_000,
    });
    await expect(dialog.getByPlaceholder("Short summary")).toBeVisible();
  });

  test("help-report-feature-intro-and-form", async ({ page }) => {
    await seedAuth(page, "authenticated_verified", { help_tour: true });
    await page.goto("/apps", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    if ((await page.getByTestId("help-step-apps-search").count()) > 0) {
      await completeVisibleTour(page);
    }

    const dialog = await openReportDialog(
      page,
      "help-menu-request-feature",
      "help-report-dialog-feature",
    );
    const openGithub = dialog.getByTestId("help-report-open-github").getByRole("link");
    await expect(openGithub).toBeVisible({ timeout: 30_000 });
    await expect(openGithub).toHaveAttribute(
      "href",
      /\/issues\/new\?labels=enhancement/,
    );
    const noAccount = dialog.getByTestId("help-report-no-account");
    await expect(noAccount).toBeEnabled();
    await noAccount.click();
    await expect(dialog.getByTestId("help-report-submit")).toBeVisible({
      timeout: 30_000,
    });
    await expect(dialog.getByPlaceholder("Short summary")).toBeVisible();
  });

  test("help-report-security-private-copy", async ({ page }) => {
    await seedAuth(page, "authenticated_verified", { help_tour: true });
    await page.goto("/apps", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    if ((await page.getByTestId("help-step-apps-search").count()) > 0) {
      await completeVisibleTour(page);
    }

    const dialog = await openReportDialog(
      page,
      "help-menu-report-security",
      "help-report-dialog-security",
    );
    await expect(dialog.getByText(/Do not use public issues/i)).toBeVisible();
    const openGithub = dialog.getByTestId("help-report-open-github").getByRole("link");
    await expect(openGithub).toBeVisible({ timeout: 30_000 });
    await expect(openGithub).toHaveAttribute("href", /\/security\/advisories\/new/);
    await expect(openGithub).not.toHaveAttribute("href", /\/issues/);
    const noAccount = dialog.getByTestId("help-report-no-account");
    await expect(noAccount).toBeEnabled();
    await noAccount.click();
    await expect(dialog.getByTestId("help-report-submit")).toBeVisible({
      timeout: 30_000,
    });
    await expect(dialog.getByPlaceholder("Short summary")).toBeVisible();
  });

  test("help-report-missing-repository", async ({ page }) => {
    await seedAuth(page, "authenticated_verified", { help_tour: true });
    // `/coming-soon` is host-only (no uf_app! repository) — sad path for TM-report-sad.
    await page.goto("/coming-soon", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    if ((await page.getByTestId("help-step-coming-soon").count()) > 0) {
      await completeVisibleTour(page);
    }

    const dialog = await openReportDialog(
      page,
      "help-menu-report-bug",
      "help-report-dialog-bug",
    );
    const missing = dialog.getByTestId("help-report-repo-missing");
    await expect(missing).toBeVisible({ timeout: 30_000 });
    await expect(missing).toContainText("You can't file reports from this page yet.");
    await expect(missing).not.toContainText("app registration");
    await expect(
      missing.getByTestId("help-report-copy-link").getByRole("button", { name: /copy page link/i }),
    ).toBeVisible();
    await expect(dialog.getByTestId("help-report-open-github")).toHaveCount(0);
    await expect(dialog.getByTestId("help-report-no-account")).toBeDisabled();
  });

  test("help-report-shell-page-host-repository-happy", async ({ page }) => {
    await seedAuth(page, "authenticated_verified");
    // `/` is a shell page no registered app owns, so reports go to the host's repo.
    await page.goto("/", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);

    const dialog = await openReportDialog(
      page,
      "help-menu-report-bug",
      "help-report-dialog-bug",
    );
    const openGithub = dialog.getByTestId("help-report-open-github").getByRole("link");
    await expect(openGithub).toBeVisible({ timeout: 30_000 });
    await expect(openGithub).toHaveAttribute(
      "href",
      /github\.com\/unified-field-dev\/unified-field-product\/issues\/new/,
    );
    await expect(dialog.getByTestId("help-report-repo-target")).toHaveText(
      "Reports from this page go to unified-field-dev/unified-field-product.",
    );
    await expect(dialog.getByTestId("help-report-repo-missing")).toHaveCount(0);
    await expect(dialog.getByTestId("help-report-no-account")).toBeEnabled();
  });
});
