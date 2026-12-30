import { defineConfig } from "@playwright/test";

// Every test starts its own gridpland on a folder of its own; `just desk` builds it first.
export default defineConfig({
  testDir: "tests",
  fullyParallel: true,
  timeout: 90_000,
  expect: { timeout: 45_000 },
  workers: 2,
  // A test that measures time runs last, with the machine to itself.
  projects: [
    { name: "desk", grepInvert: /@alone/ },
    { name: "alone", grep: /@alone/, dependencies: ["desk"] },
  ],
  forbidOnly: !!process.env.CI,
  reporter: process.env.CI ? "github" : "list",
  use: { channel: "chrome", locale: "de-DE", trace: "off" },
});
