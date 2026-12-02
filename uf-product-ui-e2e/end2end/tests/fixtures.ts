import { test as base, expect, type Page } from "@playwright/test";

export type SeedAuthKind =
  | "anonymous"
  | "authenticated_verified"
  | "authenticated_unverified";

export type SeedPageView = {
  app_id: string;
  viewer_key?: string;
  age_secs?: number;
};

export type SeedNotification = {
  title: string;
  message?: string;
  kind?: string;
  url?: string;
  /** Mint with a `sender` whose profile display name is set to this value. */
  sender_name?: string;
  /** Seconds before now for the row's `created_at`. */
  age_secs?: number;
};

export type SeedRecentPage = {
  app_id: string;
  title: string;
  route: string;
  age_secs?: number;
};

export async function seedAuth(
  page: Page,
  auth: SeedAuthKind,
  opts?: {
    page_views?: SeedPageView[];
    /** Distinct Spectra viewer so scenarios do not share usage rows. */
    usage_viewer?: string;
    /** E2e welcome-admin session flag (no Gauge Chronon on this host). */
    welcome_admin?: boolean;
    /** Allow `e2e.permission.allow` via harness PermissionBackend. */
    permission_allow?: boolean;
    /** Notifications to mint (System Valence); empty clears the bell when not appending. */
    notifications?: SeedNotification[];
    /** Keep prior minted rows and append (Photon live-push probes). */
    append?: boolean;
    /**
     * When true, clear Help tour localStorage so spotlight scenarios can assert
     * first-visit behavior. Default false: mark seeded steps seen so other
     * product UI tests are not blocked by the tour overlay.
     */
    help_tour?: boolean;
    /** App ids to feature on Welcome, in order. */
    featured?: string[];
    /** Recent pages for the verified user (Welcome data is reset on every verified seed). */
    recent_pages?: SeedRecentPage[];
    /** App ids the verified user has pinned, in order. */
    pinned?: string[];
    /** Welcome card whose load fails this session ("recent"). */
    welcome_fail?: string;
    /** Delete both users' notification switches, settings and phone first. */
    reset_notification_prefs?: boolean;
  },
) {
  const helpTour = opts?.help_tour ?? false;
  await page.addInitScript((enableTour: boolean) => {
    try {
      if (enableTour) {
        // Clear once per tab session so completing a tour survives reload.
        if (!sessionStorage.getItem("uf.help.e2e_tour_cleared")) {
          localStorage.removeItem("uf.help.tour_steps");
          sessionStorage.setItem("uf.help.e2e_tour_cleared", "1");
        }
        return;
      }
      localStorage.setItem(
        "uf.help.tour_steps",
        JSON.stringify([
          {
            route: "/apps",
            feature_highlight: "apps-search",
            spotlight: "apps-search-input",
            replay: false,
          },
          {
            route: "/apps",
            feature_highlight: "apps-application-cards",
            spotlight: "apps-first-application-card",
            replay: false,
          },
          {
            route: "/apps/:app_name",
            feature_highlight: "app-overview-more-information",
            spotlight: "app-overview-more-information",
            replay: false,
          },
          {
            route: "/apps/:app_name",
            feature_highlight: "app-overview-source-code",
            spotlight: "app-overview-source-code",
            replay: false,
          },
          {
            route: "/apps/:app_name",
            feature_highlight: "app-overview-documentation",
            spotlight: "app-overview-documentation",
            replay: false,
          },
          {
            route: "/apps/:app_name",
            feature_highlight: "app-overview-product-link",
            spotlight: "app-overview-product-link",
            replay: false,
          },
          {
            route: "/welcome",
            feature_highlight: "welcome-start-here",
            spotlight: "welcome-start-here-card",
            replay: false,
          },
          {
            route: "/welcome",
            feature_highlight: "welcome-search",
            spotlight: "welcome-search-row",
            replay: false,
          },
          {
            route: "/welcome",
            feature_highlight: "welcome-waiting",
            spotlight: "welcome-waiting-card",
            replay: false,
          },
          {
            route: "/welcome",
            feature_highlight: "welcome-recent",
            spotlight: "welcome-recent-apps-card",
            replay: false,
          },
          {
            route: "/welcome",
            feature_highlight: "welcome-pinned",
            spotlight: "welcome-pinned-card",
            replay: false,
          },
          {
            route: "/welcome",
            feature_highlight: "welcome-featured",
            spotlight: "welcome-featured-card",
            replay: false,
          },
          {
            route: "/welcome",
            feature_highlight: "welcome-popular",
            spotlight: "welcome-popular-apps-card",
            replay: false,
          },
          {
            route: "/coming-soon",
            feature_highlight: "coming-soon-intro",
            spotlight: null,
            replay: false,
          },
          {
            route: "/notifications",
            feature_highlight: "notifications-bell",
            spotlight: "notification-bell",
            replay: false,
          },
          {
            route: "/notifications",
            feature_highlight: "notifications-tabs",
            spotlight: "notifications-inbox-tabs",
            replay: false,
          },
          {
            route: "/notifications",
            feature_highlight: "notifications-row-menu",
            spotlight: "notifications-inbox-list",
            replay: false,
          },
          {
            route: "/notifications",
            feature_highlight: "notifications-preferences",
            spotlight: "notifications-preferences-button",
            replay: false,
          },
          {
            route: "/notifications",
            feature_highlight: "notifications-nav",
            spotlight: "nav-notifications-inbox",
            replay: false,
          },
          {
            route: "/notifications/preferences",
            feature_highlight: "notification-prefs-kinds",
            spotlight: "notification-prefs-kinds",
            replay: false,
          },
          {
            route: "/notifications/preferences",
            feature_highlight: "notification-prefs-delivery",
            spotlight: "notification-prefs-delivery",
            replay: false,
          },
          {
            route: "/help-fixture/deferred",
            feature_highlight: "deferred-intro",
            spotlight: null,
            replay: false,
          },
          {
            route: "/help-fixture/deferred",
            feature_highlight: "deferred-below-fold",
            spotlight: "help-fixture-below-fold",
            replay: false,
          },
          {
            route: "/help-fixture/deferred",
            feature_highlight: "deferred-mounted",
            spotlight: "help-fixture-mounted",
            replay: false,
          },
          {
            route: "/help-fixture/deferred",
            feature_highlight: "deferred-css-hidden",
            spotlight: "help-fixture-css-hidden",
            replay: false,
          },
        ]),
      );
    } catch {
      /* ignore */
    }
  }, helpTour);

  const res = await page.request.post("/api/test/seed-data", {
    data: {
      auth,
      usage_viewer: opts?.usage_viewer,
      help_tour: helpTour,
      welcome_admin: opts?.welcome_admin ?? false,
      permission_allow: opts?.permission_allow ?? false,
      page_views: opts?.page_views ?? [],
      notifications: opts?.notifications ?? [],
      append: opts?.append ?? false,
      featured: opts?.featured ?? [],
      recent_pages: opts?.recent_pages ?? [],
      pinned: opts?.pinned ?? [],
      welcome_fail: opts?.welcome_fail ?? null,
      reset_notification_prefs: opts?.reset_notification_prefs ?? false,
    },
  });
  if (!res.ok()) {
    const body = await res.text();
    throw new Error(
      `seed-data failed: status=${res.status()} body=${body.slice(0, 2_000)}`,
    );
  }
  return res.json() as Promise<{
    ok: boolean;
    auth: string;
    usage_viewer?: string;
    welcome_admin?: boolean;
    permission_allow?: boolean;
    page_views: number;
    recent_preview?: string[];
    minted?: number;
    notification_ids?: string[];
    append?: boolean;
  }>;
}

/** Read numeric unread badge from the bell container (0 when absent). */
export async function readBellBadgeCount(page: Page): Promise<number> {
  const region = page.getByTestId("notification-bell-container");
  // One read: the bell stays mounted and the badge can vanish between count() and textContent().
  const texts = await region.locator("span").allTextContents();
  for (const raw of texts) {
    const text = raw.trim();
    if (/^\d+$/.test(text)) {
      return parseInt(text, 10);
    }
  }
  return 0;
}

/** Open the notification bell dropdown menu. */
export async function openBellDropdown(page: Page) {
  await page.getByTestId("notification-bell").getByRole("button").click();
  await expect(page.getByText("Notifications", { exact: true })).toBeVisible({
    timeout: 30_000,
  });
}

/** Pixel width of the open bell dropdown panel (`notification-bell-dropdown`). */
export async function measureBellDropdownWidth(page: Page): Promise<number> {
  const panel = page.getByTestId("notification-bell-dropdown");
  await expect(panel).toBeVisible({ timeout: 30_000 });
  const box = await panel.boundingBox();
  return box?.width ?? 0;
}

/** Wait until Orbital boot overlay dismisses (WASM hydrate + `hide_boot_loader`). */
export async function waitForHydrated(page: Page) {
  await expect(page.locator("html")).toHaveAttribute("data-orbital-hydrated", "true", {
    timeout: 240_000,
  });
  await expect(page.getByTestId("orbital-boot-overlay")).toHaveCount(0, {
    timeout: 60_000,
  });
}

/** One expected tour step: the `help-step-*` testid and its spotlight id (null when centered). */
export type TourStep = { testid: string; anchor: string | null };

/** A row of `uf.help.tour_steps` in localStorage. */
export type HelpVisit = {
  route: string;
  feature_highlight: string;
  spotlight: string | null;
  replay: boolean;
};

/** Parsed `uf.help.tour_steps` (empty when unset). */
export async function readHelpVisits(page: Page): Promise<HelpVisit[]> {
  return page.evaluate(() => {
    try {
      return JSON.parse(localStorage.getItem("uf.help.tour_steps") ?? "[]");
    } catch {
      return [];
    }
  });
}

/** `feature_highlight` keys marked seen (`replay: false`) for `route`, sorted. */
export function seenKeys(visits: HelpVisit[], route: string): string[] {
  return visits
    .filter((v) => v.route === route && !v.replay)
    .map((v) => v.feature_highlight)
    .sort();
}

/**
 * Walk the open tour, asserting each step in order: the step body is visible,
 * an anchored step's element is visible and in the viewport, a centered step's
 * panel sits near the viewport center, and no `forbidden` step renders. Ends
 * when the footer is gone and returns the visit rows.
 */
export async function walkTour(
  page: Page,
  expected: TourStep[],
  forbidden: string[] = [],
): Promise<HelpVisit[]> {
  const footer = page.locator('[data-testid="spotlight-footer"]:visible');
  await expect(footer).toBeVisible({ timeout: 60_000 });
  for (const step of expected) {
    const body = page.getByTestId(step.testid);
    await expect(body).toBeVisible({ timeout: 30_000 });
    if (step.anchor) {
      const anchor = page.locator(`#${step.anchor}`);
      await expect(anchor).toBeVisible();
      await expect(anchor).toBeInViewport({ timeout: 10_000 });
    } else {
      const panel = page.locator(".orbital-popover-shell.orbital-spotlight").filter({
        has: body,
      });
      const box = await panel.boundingBox();
      const vp = page.viewportSize();
      expect(box).toBeTruthy();
      expect(vp).toBeTruthy();
      if (box && vp) {
        expect(Math.abs(box.x + box.width / 2 - vp.width / 2)).toBeLessThan(vp.width * 0.2);
        expect(Math.abs(box.y + box.height / 2 - vp.height / 2)).toBeLessThan(vp.height * 0.25);
      }
    }
    for (const id of forbidden) {
      await expect(page.getByTestId(id)).toHaveCount(0);
    }
    await footer.getByTestId("spotlight-tour-next").click({ force: true });
  }
  await expect(footer).toHaveCount(0, { timeout: 30_000 });
  return readHelpVisits(page);
}

export const test = base;
export { expect };
