import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { readFileSync, writeFileSync } from "node:fs";
import { gunzipSync, gzipSync } from "node:zlib";

const at = (name) => new URL(`reports/${name}`, import.meta.url).href;

async function open(page, name) {
  const heard = [];
  page.on("request", (request) => { if (!/^file:/.test(request.url())) heard.push(request.url()); });
  page.on("pageerror", (error) => heard.push(error.message));
  page.on("console", (message) => heard.push(message.text()));
  await page.goto(at(name));
  await expect(page.locator("#order tbody tr").first()).toBeVisible();
  return heard;
}

test("the area says which street comes first and opens its report", async ({ page }) => {
  const heard = await open(page, "Musterstadt/area.html");
  await expect(page.locator("#answer")).toHaveText(/^2026 halten noch 10 von 12 Straßen, 2045 /);
  await expect(page.locator("#because")).toContainText("Zuerst: Dorfstraße, 2026.");
  await expect(page.locator("#because")).toContainText("Bei 1 weiteren sind die Kosten unbekannt. Für 1 Straße hält keine Maßnahme bis 2045; gezählt ist die, die am längsten hält.");
  await expect(page.locator("#refused")).toContainText("Zechenweg.json: nicht gefunden");
  const row = (text) => page.locator("#order tbody tr", { hasText: text });
  await expect(row("Dorfstraße")).toContainText("beschlossen, ab 2028 · Beginn bis 01/2026Damit hält die Straße nur bis 2030.Schon 2026 reißt eine Grenze, vor der Inbetriebnahme.");
  await expect(row("Birkenallee")).toContainText("baut nichts · beschlossen, ab 2027");
  await expect(row("Kirchweg")).toContainText("Kosten unbekannt · beschlossen, ab 2029");
  await expect(page.locator("#order tbody tr")).toHaveCount(12);
  await page.getByRole("link", { name: "Dorfstraße" }).click();
  await expect(page.locator("#answer")).toHaveText(/^Die Straße hält schon 2026 nicht/);
  await page.getByRole("link", { name: "← Alle Straßen" }).click();
  await expect(page.locator("#answer")).toHaveText(/^2026 halten noch 10 von 12 Straßen/);
  expect(heard).toEqual([]);
});

test("what has to be built stands by period, and what is missing from the sums beside them", async ({ page }) => {
  await open(page, "Musterstadt/area.html");
  const table = page.locator("#build");
  await expect(table.locator("tbody th")).toHaveText(["bis 2026", "2027 bis 2030", "2031 bis 2035", "2036 bis 2040", "2041 bis 2045"]);
  const cells = table.locator("tbody tr").nth(1).locator("td");
  await expect(cells).toHaveText(["5 Straßen3 beschlossen", "3 × 400 kVA90.000 €", "1.396 m209.400 €", "299.400 €", "1 Kabel unbekannter Länge, 1 Maßnahme ohne bekannte Kosten, 3 Straßen, deren Maßnahme nicht bis zum letzten Jahr reicht"]);
  await expect(table.locator("tbody tr").first()).toContainText("1 Straße1 × 400 kVA30.000 €480 m72.000 €102.000 €");
});

test("work begins before it is in service, and what is missing names its streets", async ({ page }) => {
  await open(page, "Musterstadt/area.html");
  const starts = page.locator("#starts tbody tr");
  // The second year of the picture less 24 months for a transformer, 18 for a cable alone.
  await expect(starts.first()).toHaveText("20241 Straße102.000 €");
  await expect(starts.nth(2)).toHaveText("20271 Straße1 beschlossen–1 Maßnahme ohne bekannte Kosten");
  const missing = page.locator("#missing tbody tr");
  await expect(missing).toHaveCount(1);
  await expect(missing.first()).toHaveText("Das Netz nennt die Länge des Kabels nichtKosten unbekannt1 StraßeKirchwegin den Netzdateien");
});

test("a name is never markup and a link stays in the folder", async ({ page }) => {
  const heard = await open(page, "traps/area.html");
  await expect(page).toHaveTitle("traps · gridplan");
  await expect(page.locator("#order")).toContainText("=1<img src=x");
  expect(await page.locator("img").count()).toBe(0);
  const link = await page.locator("#order a").evaluate((a) => /** @type {HTMLAnchorElement} */ (a).href);
  expect(link.startsWith(at("traps/"))).toBe(true);
  await page.locator("#order a").click();
  await expect(page.locator("#compare button").first()).toBeVisible();
  expect(heard).toEqual([]);
});

test("many streets stay readable and can be searched", async ({ page }) => {
  const html = readFileSync(new URL("reports/Musterstadt/area.html", import.meta.url), "utf8");
  const many = html.replace(/(id="data">)([^<]*)/, (_, start, data) => {
    const { area, reports } = JSON.parse(gunzipSync(Buffer.from(data, "base64")).toString());
    area.streets = Array.from({ length: 250 }, () => area.streets).flat();
    for (const year of area.years) for (const key of ["broken", "first", "open"]) year[key] *= 250;
    return start + gzipSync(JSON.stringify({ area, reports })).toString("base64");
  });
  writeFileSync(new URL("reports/Musterstadt/many.html", import.meta.url), many);
  const heard = await open(page, "Musterstadt/many.html");
  await expect(page.locator("#answer")).toHaveText(/^2026 halten noch 2.500 von 3.000 Straßen/);
  await expect(page.locator("#dot")).toContainText("Jeder Punkt steht für 30 Straßen");
  await expect(page.locator("#when svg").first().locator("circle")).toHaveCount(100);
  await expect(page.locator("#order tbody tr")).toHaveCount(100);
  await expect(page.locator("#order-rest")).toContainText("Das sind die ersten 100 von 3.000.");
  await page.getByRole("searchbox").fill("nowhere");
  await expect(page.locator("#order-rest")).toHaveText("Keine Straße passt dazu.");
  const { violations } = await new AxeBuilder({ page }).analyze();
  expect(violations.map((v) => `${v.id}: ${v.nodes[0].html}`)).toEqual([]);
  expect(heard).toEqual([]);
});

for (const colorScheme of /** @type {const} */ (["light", "dark"])) {
  for (const width of [360, 1280]) {
    test(`no accessibility violation at ${width} px, ${colorScheme}`, async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      await page.emulateMedia({ colorScheme });
      await open(page, "Musterstadt/area.html");
      const { violations } = await new AxeBuilder({ page }).analyze();
      expect(violations.map((v) => `${v.id}: ${v.nodes[0].html}`)).toEqual([]);
      expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
    });
  }
}
