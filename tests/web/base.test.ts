// @vitest-environment jsdom
import { expect, test } from "vitest";

test("mounted web requests and local state stay under the app path", async () => {
  history.replaceState(null, "", "/receipts/?view=home");
  const { appPath, storageKey } = await import("../../src/web/src/base");
  expect(appPath("/api/auth/login")).toBe("/receipts/api/auth/login");
  expect(appPath("/receipt_master.apk")).toBe("/receipts/receipt_master.apk");
  expect(storageKey("theme")).toBe("receipt-master:/receipts/:theme");
});
