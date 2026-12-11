// The built documentation (`just site`), served under its real address from the folder.
import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { extname } from "node:path";

const base = "https://hupe1980.github.io/gridplan/";
const root = new URL("../../site/public/", import.meta.url);
const types = { ".html": "text/html", ".css": "text/css", ".svg": "image/svg+xml", ".webp": "image/webp", ".png": "image/png", ".txt": "text/plain", ".xml": "text/xml" };
const pages = ["", "docs/", ...readdirSync(new URL("docs", root), { withFileTypes: true }).filter((d) => d.isDirectory()).map((d) => `docs/${d.name}/`)];

const file = (url) => {
  const path = url.slice(base.length).replace(/[?#].*/, "");
  return new URL(path === "" || path.endsWith("/") ? `${path}index.html` : path, root);
};

test.use({ offline: false, locale: "en-GB" });
test.beforeEach(async ({ context }) => {
  await context.route("**", (route) => {
    const url = route.request().url();
    if (!url.startsWith(base) || !existsSync(file(url))) return route.abort();
    return route.fulfill({ body: readFileSync(file(url)), contentType: types[extname(file(url).pathname)] });
  });
});

test("every internal link and picture leads somewhere", async ({ page }) => {
  for (const name of pages) {
    const failed = [];
    page.on("requestfailed", (request) => failed.push(request.url()));
    await page.goto(base + name);
    const links = await page.evaluate(() => [...document.querySelectorAll("[href], [src], [srcset]")].flatMap((e) => ["href", "src", "srcset"].map((a) => e.getAttribute(a)).filter(Boolean)).map((link) => new URL(link, location.href).href));
    for (const link of links.filter((link) => link.startsWith(base))) {
      expect(existsSync(file(link)), `${name} → ${link}`).toBe(true);
      const anchor = link.split("#")[1];
      if (anchor) expect(readFileSync(file(link), "utf8"), `${name} → ${link}`).toMatch(new RegExp(`id="?${anchor}["\\s>]`));
    }
    expect(failed, name).toEqual([]);
  }
});

test("every page says what it is, once", async ({ page }) => {
  const seen = new Set();
  for (const name of pages) {
    await page.goto(base + name);
    await expect(page.locator("h1")).toHaveCount(1);
    const title = await page.title();
    const about = await page.locator('meta[name="description"]').getAttribute("content");
    expect(about.length, `${name}: ${about}`).toBeGreaterThan(50);
    expect(about.length, `${name}: ${about}`).toBeLessThan(165);
    for (const text of [title, about]) {
      expect(seen.has(text), text).toBe(false);
      seen.add(text);
    }
    expect(await page.locator('link[rel="canonical"]').getAttribute("href")).toBe(base + name);
    for (const data of await page.locator('script[type="application/ld+json"]').allTextContents()) JSON.parse(data);
  }
});

test("the first page is small", () => {
  const size = ["index.html", "style.css"].map((name) => readFileSync(new URL(name, root)).length);
  expect(size[0] + size[1]).toBeLessThan(32_000);
});

test("a picture grows, closes again, and the live report opens", async ({ page }) => {
  await page.setViewportSize({ width: 1400, height: 900 });
  await page.goto(base);
  const picture = page.locator(".shot").nth(1);
  const small = await picture.getByRole("img").boundingBox();
  await picture.getByRole("button").click();
  const large = page.getByRole("dialog");
  await expect(large).toBeVisible();
  expect((await large.boundingBox()).width).toBeGreaterThan(small.width * 1.5);
  await page.keyboard.press("Escape");
  await expect(large).toBeHidden();
  await page.getByRole("link", { name: "Open it live" }).first().click();
  await expect(page.locator("#answer")).toHaveText(/^Die Straße hält bis 2030/);
});

for (const colorScheme of /** @type {const} */ (["light", "dark"])) {
  for (const width of [360, 1280]) {
    test(`the documentation is accessible and fits, ${colorScheme}, ${width} px`, async ({ page }) => {
      await page.emulateMedia({ colorScheme });
      await page.setViewportSize({ width, height: 800 });
      for (const name of pages) {
        await page.goto(base + name);
        expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth), name).toBeLessThanOrEqual(0);
        const { violations } = await new AxeBuilder({ page }).analyze();
        expect(violations.map((v) => `${name} ${v.id} ${v.nodes[0].target}`)).toEqual([]);
      }
    });
  }
}
