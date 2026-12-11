import { defineConfig } from "@playwright/test";

// Reports opened from disk, as a planner does. `just report-test` writes them first. The
// browser is the Chrome on this machine or on the runner: no download.
export default defineConfig({
  testDir: ".",
  testMatch: "*.spec.mjs",
  fullyParallel: true,
  workers: 2,
  timeout: 120_000,
  expect: { timeout: 90_000 },
  forbidOnly: !!process.env.CI,
  reporter: process.env.CI ? "github" : "list",
  use: { channel: "chrome", locale: "de-DE", offline: true, trace: "off" },
});
