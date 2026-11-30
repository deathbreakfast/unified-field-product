import type { Page } from "@playwright/test";
import { test, expect, waitForHydrated } from "./fixtures";

// PermissionRequestDialog against the in-memory port on /permission-request.
// The last-draft readout is "<target id>|<on behalf of>|<reason>".

async function openDialog(page: Page, query = "") {
  await page.goto(`/permission-request${query}`);
  await waitForHydrated(page);
  await expect(page.getByTestId("permission-request-fixture")).toBeVisible({
    timeout: 60_000,
  });
  await page.getByTestId("permission-request-trigger").click();
  await expect(page.getByTestId("permission-request-fields")).toBeVisible();
}

const reasonBox = (page: Page) =>
  page.getByTestId("permission-request-reason").locator("textarea");
const lastDraft = (page: Page) => page.getByTestId("permission-request-last-draft");

test.describe("PermissionRequestDialog", () => {
  test("shows the group, who decides, and sends for yourself", async ({ page }) => {
    await openDialog(page);
    await expect(page.getByTestId("permission-request-target")).toContainText("Group");
    await expect(
      page.getByTestId("permission-request-target").locator("input"),
    ).toHaveValue("Service user creators");
    await expect(page.getByTestId("permission-request-goes-to")).toHaveText(
      "Goes to the owners of Service user creators: Mei Tanaka. You'll get a notification when they decide.",
    );
    await expect(page.getByTestId("permission-request-not-yours")).toHaveCount(0);

    await reasonBox(page).fill("I run the team's CLI");
    await page.getByTestId("permission-request-send").click();

    await expect(page.getByTestId("permission-request-fields")).toBeHidden();
    await expect(lastDraft(page)).toHaveText("svc-creators||I run the team's CLI");
    await expect(page.getByTestId("permission-request-sent")).toContainText("Request sent");
    await expect(page.getByTestId("permission-request-sent")).toContainText("Sent just now");
    await expect(page.getByTestId("permission-request-trigger")).toHaveCount(0);
  });

  test("the reason is optional by default", async ({ page }) => {
    await openDialog(page);
    await page.getByTestId("permission-request-send").click();
    await expect(lastDraft(page)).toHaveText("svc-creators||");
  });

  test("a required reason blocks an empty send", async ({ page }) => {
    await openDialog(page, "?require=1");
    await page.getByTestId("permission-request-send").click();
    await expect(page.getByTestId("permission-request-error")).toContainText(
      "Add a reason so the owners can decide.",
    );
    await expect(lastDraft(page)).toHaveText("");
  });

  test("Request for sends on behalf of the chosen service user", async ({ page }) => {
    await openDialog(page);
    const select = page.getByTestId("permission-request-for").locator("select");
    await expect(select).toHaveValue("");
    await select.selectOption("metrics-agent");
    await reasonBox(page).fill("Posts the weekly summary");
    await page.getByTestId("permission-request-send").click();
    await expect(lastDraft(page)).toHaveText(
      "svc-creators|metrics-agent|Posts the weekly summary",
    );
  });

  test("for= preselects an owned service user", async ({ page }) => {
    await openDialog(page, "?for=@CI-Deploy");
    await expect(
      page.getByTestId("permission-request-for").locator("select"),
    ).toHaveValue("ci-deploy");
    await expect(page.getByTestId("permission-request-not-yours")).toHaveCount(0);
  });

  test("for= naming someone else's handle warns and falls back to yourself", async ({ page }) => {
    await openDialog(page, "?for=someone-else");
    await expect(page.getByTestId("permission-request-not-yours")).toContainText(
      "@someone-else isn't one of your active service users.",
    );
    await expect(
      page.getByTestId("permission-request-for").locator("select"),
    ).toHaveValue("");
  });

  test("a failed send keeps the dialog and the reason, and a retry goes through", async ({ page }) => {
    await openDialog(page, "?fail=1");
    await reasonBox(page).fill("Need it for CI");
    await page.getByTestId("permission-request-send").click();

    await expect(page.getByTestId("permission-request-error")).toContainText(
      "The request wasn't sent. Try again.",
    );
    await expect(reasonBox(page)).toHaveValue("Need it for CI");
    await expect(page.getByTestId("permission-request-send")).toBeEnabled();
    await expect(lastDraft(page)).toHaveText("");

    await page.getByTestId("permission-request-send").click();
    await expect(page.getByTestId("permission-request-fields")).toBeHidden();
    await expect(lastDraft(page)).toHaveText("svc-creators||Need it for CI");
  });

  test("Cancel closes without sending", async ({ page }) => {
    await openDialog(page);
    await reasonBox(page).fill("never mind");
    await page.getByTestId("permission-request-cancel").click();
    await expect(page.getByTestId("permission-request-fields")).toBeHidden();
    await expect(lastDraft(page)).toHaveText("");
    await expect(page.getByTestId("permission-request-trigger")).toBeVisible();
  });
});
