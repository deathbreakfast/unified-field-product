import { test, expect, seedAuth, waitForHydrated } from "./fixtures";
import type { Page } from "@playwright/test";

/** Fixture kinds registered by the e2e host (`seed.rs`). */
const KIND_ASSIGNED = "welcome.e2e_assigned"; // Welcome · in app only by default
const KIND_MENTIONED = "welcome.e2e_mentioned"; // Welcome · in app and email by default

const PREFS = "/notifications/preferences";

/** Sign in with the defaults restored, open the page and wait for its cards. */
async function openPrefs(
  page: Page,
  auth: "authenticated_verified" | "authenticated_unverified" = "authenticated_verified",
) {
  await seedAuth(page, auth, { reset_notification_prefs: true });
  await page.goto(PREFS, { waitUntil: "domcontentloaded" });
  await waitForHydrated(page);
  await expect(page.getByTestId("notification-prefs-kinds")).toBeVisible({
    timeout: 60_000,
  });
}

/** Open the Welcome app's kinds (Apps sorts first and starts open). */
async function openWelcomeKinds(page: Page) {
  const row = page.getByTestId(`notification-pref-row-${KIND_ASSIGNED}`);
  if (!(await row.isVisible())) {
    await page
      .getByTestId("notification-prefs-kinds")
      .getByText(/^Welcome · 2 kinds$/)
      .click();
  }
  await expect(row).toBeVisible({ timeout: 30_000 });
}

/** The switch input for one kind and channel. */
function channelSwitch(page: Page, kind: string, channel: "in_app" | "email" | "text") {
  return page.getByTestId(`notification-pref-${kind}-${channel}`).locator("input");
}

test.describe("pw-notification-prefs", () => {
  test("pw-notification-prefs-email-saves-and-survives-reload-happy", async ({ page }) => {
    await openPrefs(page);
    await openWelcomeKinds(page);
    const email = channelSwitch(page, KIND_ASSIGNED, "email");
    await expect(email).not.toBeChecked();
    await email.click();
    await expect(page.getByTestId("notification-prefs-saved")).toBeVisible({
      timeout: 30_000,
    });
    await expect(email).toBeChecked();

    await page.reload({ waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await openWelcomeKinds(page);
    await expect(channelSwitch(page, KIND_ASSIGNED, "email")).toBeChecked({
      timeout: 30_000,
    });
  });

  test("pw-notification-prefs-save-failure-restores-switch-sad", async ({ page }) => {
    await openPrefs(page);
    await openWelcomeKinds(page);
    await page.route(/set_notification_channel/i, (route) =>
      route.fulfill({ status: 500, body: "forced failure" }),
    );
    const email = channelSwitch(page, KIND_MENTIONED, "email");
    await expect(email).toBeChecked();
    await email.click();
    const error = page.getByTestId("notification-prefs-save-error");
    await expect(error).toContainText("Couldn't save “Mentioned” by email.", {
      timeout: 30_000,
    });
    await expect(error).toContainText("The switch is back where it was.");
    await expect(email).toBeChecked();
    await expect(page.getByTestId("notification-prefs-saved")).toHaveCount(0);

    // Try again goes through once the server answers.
    await page.unroute(/set_notification_channel/i);
    await error.getByRole("button", { name: "Try again" }).click();
    await expect(page.getByTestId("notification-prefs-saved")).toBeVisible({
      timeout: 30_000,
    });
    await expect(email).not.toBeChecked();
  });

  test("pw-notification-prefs-unverified-email-verify-first-sad", async ({ page }) => {
    await openPrefs(page, "authenticated_unverified");
    await expect(page.getByTestId("notification-prefs-unverified")).toContainText(
      "Verify unverified@example.com to get notifications by email.",
    );
    await expect(page.getByTestId("notification-prefs-email-status")).toHaveText(
      "Not verified",
    );
    await openWelcomeKinds(page);
    const row = page.getByTestId(`notification-pref-row-${KIND_MENTIONED}`);
    await expect(row.getByText("Verify first")).toBeVisible();
    await expect(page.getByTestId(`notification-pref-${KIND_MENTIONED}-email`)).toHaveCount(0);
    // In app still switches.
    await expect(channelSwitch(page, KIND_MENTIONED, "in_app")).toBeChecked();
  });

  test("pw-notification-prefs-add-phone-enables-text-happy", async ({ page }) => {
    await openPrefs(page);
    await openWelcomeKinds(page);
    const row = page.getByTestId(`notification-pref-row-${KIND_ASSIGNED}`);
    await expect(row.getByText("Add a phone")).toBeVisible();

    await page.getByTestId("notification-prefs-add-phone").click();
    const dialog = page.getByTestId("notification-prefs-phone-dialog");
    await expect(dialog).toBeVisible({ timeout: 30_000 });
    await dialog.getByTestId("notification-prefs-phone-number").locator("input").fill("+14155550142");
    await dialog.getByTestId("notification-prefs-phone-send").click();
    await expect(dialog).toContainText("We texted a 6-digit code to +14155550142.", {
      timeout: 30_000,
    });

    const res = await page.request.get("/api/test/last-phone-code");
    expect(res.ok()).toBeTruthy();
    const { code } = (await res.json()) as { code: string };
    expect(code).toMatch(/^\d{6}$/);
    const wrong = code.slice(0, 5) + ((Number(code[5]) + 1) % 10).toString();

    const codeInput = dialog.getByTestId("notification-prefs-phone-code").locator("input");
    await codeInput.fill(wrong);
    await dialog.getByTestId("notification-prefs-phone-verify").click();
    await expect(dialog).toContainText("That code doesn't match.", { timeout: 30_000 });
    await expect(dialog.getByText("Send a new code", { exact: true })).toBeVisible();

    await codeInput.fill(code);
    await dialog.getByTestId("notification-prefs-phone-verify").click();
    await expect(dialog).toBeHidden({ timeout: 30_000 });
    // Verifying refreshes the switches in place; the Welcome group stays open.
    await expect(row).toBeVisible();
    await expect(page.getByTestId("notification-prefs-phone-status")).toHaveText("Verified");
    await expect(page.getByTestId("notification-prefs-phone-row")).toContainText(
      "+14155550142",
    );

    const text = channelSwitch(page, KIND_ASSIGNED, "text");
    await expect(text).toBeVisible({ timeout: 30_000 });
    await text.click();
    await expect(page.getByTestId("notification-prefs-saved")).toBeVisible({
      timeout: 30_000,
    });
    await page.reload({ waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await openWelcomeKinds(page);
    await expect(channelSwitch(page, KIND_ASSIGNED, "text")).toBeChecked({ timeout: 30_000 });
  });

  test("pw-notification-prefs-digest-and-quiet-hours-save-happy", async ({ page }) => {
    // Room below the pickers for their panel, which opens under the trigger.
    await page.setViewportSize({ width: 1280, height: 1600 });
    await openPrefs(page);
    const delivery = page.getByTestId("notification-prefs-delivery");
    // Each change saves the whole settings row, so let one save land before the next.
    const settingsSaved = () =>
      page.waitForResponse((r) => /set_notification_settings/i.test(r.url()) && r.ok());

    let saved = settingsSaved();
    await delivery.getByText("One email a day at 8:00 AM with everything new").click();
    await saved;
    await expect(delivery.getByTestId("notification-prefs-settings-saved")).toBeVisible({
      timeout: 30_000,
    });

    saved = settingsSaved();
    await delivery.getByTestId("notification-prefs-quiet").locator("input").click();
    await saved;
    const start = delivery.getByTestId("notification-prefs-quiet-start");
    await expect(start.getByRole("button").first()).toBeEnabled({ timeout: 30_000 });
    await start.evaluate((el) => el.scrollIntoView({ block: "center" }));
    await start.getByRole("button").first().click();
    const panel = page.locator(".orbital-time-picker-panel").last();
    await panel
      .locator(".orbital-time-picker-panel__column")
      .first()
      .getByRole("button", { name: "09", exact: true })
      .click();
    await panel.getByRole("button", { name: "PM", exact: true }).click();
    saved = settingsSaved();
    await panel.getByRole("button", { name: "OK" }).click();
    await saved;
    await expect(start.getByRole("button").first()).toContainText("09:00", {
      timeout: 30_000,
    });
    await expect(delivery.getByTestId("notification-prefs-zone")).toContainText(
      "(your browser)",
    );

    await page.reload({ waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    const after = page.getByTestId("notification-prefs-delivery");
    await expect(after).toBeVisible({ timeout: 60_000 });
    await expect(
      after.getByRole("radio", { name: "One email a day at 8:00 AM with everything new" }),
    ).toBeChecked();
    await expect(after.getByTestId("notification-prefs-quiet").locator("input")).toBeChecked();
    await expect(
      after.getByTestId("notification-prefs-quiet-start").getByRole("button").first(),
    ).toContainText("09:00");
  });

  test("pw-notification-prefs-keeps-dialog-happy", async ({ page }) => {
    await openPrefs(page);
    await page.getByTestId("notification-prefs-keeps-link").click();
    const dialog = page.getByTestId("notification-prefs-keeps-dialog");
    await expect(dialog).toBeVisible({ timeout: 30_000 });
    await expect(dialog).toContainText(
      "Read notifications are deleted 90 days after you read them.",
    );
    await dialog.getByTestId("notification-prefs-keeps-close").click();
    await expect(dialog).toBeHidden();
  });

  test("pw-notification-prefs-phone-one-column-happy", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await openPrefs(page);
    const contacts = await page.getByTestId("notification-prefs-contacts").boundingBox();
    const kinds = await page.getByTestId("notification-prefs-kinds").boundingBox();
    const delivery = await page.getByTestId("notification-prefs-delivery").boundingBox();
    expect(contacts && kinds && delivery).toBeTruthy();
    // Cards stack in one column: same left edge, each below the last.
    expect(Math.abs(contacts!.x - kinds!.x)).toBeLessThan(2);
    expect(Math.abs(kinds!.x - delivery!.x)).toBeLessThan(2);
    expect(kinds!.y).toBeGreaterThan(contacts!.y + contacts!.height - 1);
    expect(delivery!.y).toBeGreaterThan(kinds!.y + kinds!.height - 1);
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow).toBeLessThanOrEqual(1);
  });
});
