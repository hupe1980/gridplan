import { defineConfig } from "@playwright/test";

// Every test starts its own gridpland on a folder of its own; `just desk` builds it first.
export default defineConfig({
  testDir: "tests",
  fullyParallel: true,
  timeout: 90_000,
  expect: { timeout: 45_000 },
  // Each service calculates on all cores; the few of a runner are enough for one.
  workers: process.env.CI ? 1 : 2,
  // Tests that measure time run last, one after the other, with the machine to themselves.
  projects: [
    { name: "desk", grepInvert: /@alone/ },
    { name: "alone", grep: /@alone/, fullyParallel: false, dependencies: ["desk"] },
  ],
  forbidOnly: !!process.env.CI,
  reporter: process.env.CI ? "github" : "list",
  use: { channel: "chrome", locale: "de-DE", trace: "off" },
});
