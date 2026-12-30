import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { readFileSync } from "node:fs";
import { gunzipSync } from "node:zlib";

const at = (name) => new URL(`reports/${name}`, import.meta.url);
const outcome = JSON.parse(readFileSync(at("outcome.json"), "utf8"));
const answer = /^Die Straße hält bis 2030\. Am günstigsten .*78\.000\s€\.$/;

/** Opens a report and fails the test on any request, error or message. */
async function open(page, name) {
  const heard = [];
  page.on("request", (request) => { if (!/^(file|blob):/.test(request.url())) heard.push(request.url()); });
  page.on("pageerror", (error) => heard.push(error.message));
  page.on("console", (message) => heard.push(message.text()));
  await page.goto(at(name).href);
  await expect(page.locator("#compare button").first()).toBeVisible();
  return heard;
}

/** The counts as the page shows them, row by row. */
const counts = (page) => page.locator("#compare button b").allTextContents().then((all) => all.map(Number));
const expected = [outcome, ...outcome.fixes].flatMap((run) => run.verdict.years.map((year) => year.broken));

test("the stored answer stands at once, without a network", async ({ page }) => {
  const heard = await open(page, "study.html");
  await expect(page.locator("#answer")).toHaveText(answer);
  expect(await counts(page)).toEqual(expected);
  await expect(page.locator("#compare")).toContainText("Brücke: Die Ausbaupflicht bleibt");
  await expect(page.locator("#compare")).toContainText("baut nichts");
  await expect(page.locator("#rests")).toContainText("Kabel und Trafo: 78.000 € aus 320 m Kabel zu je 150 €, Trafo 400 kVA 30.000 €.");
  await expect(page.locator("#rests")).toContainText("Regelbarer Trafo: 37.500 € aus Trafo 400 kVA 30.000 €, Regelung 7.500 €.");
  const { futures, longest: [middle, most] } = outcome.lasting;
  await expect(page.locator("#lasting")).toContainText(`Am Stück reißt eine Grenze typisch ${middle} Minuten, höchstens ${most} Minuten: ${futures} gerissene Zukünfte`);
  await expect(page.locator("#lasting")).toContainText("Wochenprüfung der EN 50160");
  await expect(page.locator("#lasting")).toContainText(/Unter allen gerissenen Zukünften wären es \d+ bis \d+ %\./);
  await expect(page.locator("#shares")).toHaveText(/^Mit einem anderen zugelassenen Anteil hält sie bei 5 % bis \d{4}( \(knapp\))?, bei 20 % bis \d{4}( \(knapp\))?\.$/);
  await expect(page.locator("#rests")).toContainText("Vorlauf vor der Inbetriebnahme in Monaten: Kabel 18, Trafo 24.");
  await expect(page.locator("#rests")).toContainText("ein lineares Modell");
  await expect(page.locator("#decided")).toBeHidden();
  await expect(page.locator("#holds-grid")).toContainText("enthält das Netz");
  expect(await page.evaluate(() => performance.now())).toBeLessThan(3_000);
  expect(heard).toEqual([]);
});

test("a changed assumption is calculated here, and the same study gives the same counts", async ({ page }) => {
  const heard = await open(page, "study.html");
  const share = (value) => page.locator("#share-car").evaluate((input, to) => {
    input.value = to;
    input.dispatchEvent(new Event("input", { bubbles: true }));
  }, value);
  const began = Date.now();
  await share("22");
  // The old answer stays in place, dimmed and marked busy, while the new one is drawn.
  await expect(page.locator("#top")).toHaveAttribute("aria-busy", "true");
  await expect(page.locator("#was")).toHaveText("Rechnet neu …");
  await expect(page.locator("#top")).toHaveAttribute("aria-busy", "false");
  await expect(page.locator("#answer")).toHaveText(/^Die Straße hält bis /);
  // What the file says about other shares is not true of another study.
  await expect(page.locator("#shares")).toBeEmpty();
  // Beside it, the count against the file's.
  await expect(page.locator("#was")).toHaveText(/^2035 reißen \d+ % der Zukünfte statt \d+ %\.$/);
  console.log(`recalculated in ${((Date.now() - began) / 1000).toFixed(1)} s`);
  await expect(page.locator("#changes")).toContainText("E-Autos 2045 22 % statt 90 %");
  await expect(page.locator("#toml")).toContainText("[growth.car]\nshare = { 2026 = 0.1");
  // How long is asked once the street's verdict stands, for the changed study.
  await expect.poll(() => page.evaluate(() => view.lasting?.futures ?? 0), { timeout: 60_000 }).toBeGreaterThan(0);
  await expect(page.locator("#lasting")).toContainText("Wochenprüfung der EN 50160");
  // Fewer cars, so the last year breaks less often.
  const [now, before] = await page.evaluate(() => [view, stored].map(({ runs }) => runs[0].verdict.years[4]));
  expect(now.broken / now.futures).toBeLessThan(0.95 * (before.broken / before.futures));

  await page.locator("#reset").click();
  await expect(page.locator("#answer")).toHaveText(answer);
  await expect(page.locator("#changed")).toBeHidden();
  expect(await counts(page)).toEqual(expected);
  expect(heard).toEqual([]);

  // Forget what is stored, so that the page has to draw the file's own study again.
  await page.evaluate(() => {
    const study = structuredClone(stored.study);
    stored = { ...stored, study: { ...study, grid: "other" } };
    view = { ...view, study: { ...study, seed: 99 } };
    return void calculate(study);
  });
  await expect(page.locator("#top")).toHaveAttribute("aria-busy", "false");
  await expect(page.locator("#answer")).toHaveText(answer);
  expect(await counts(page)).toEqual(expected);
});

test("a cap on new solar systems can be asked, and the lines to paste say so", async ({ page }) => {
  await open(page, "study.html");
  await page.locator("#feed").evaluate((input) => {
    input.value = "50";
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
  await expect(page.locator("#changes")).toContainText("neue Solaranlagen speisen höchstens 50 % ein statt alles");
  await expect(page.locator("#top")).toHaveAttribute("aria-busy", "false", { timeout: 90_000 });
  await expect(page.locator("#toml")).toContainText('[feed_in]\nsolar = 0.5\nsource = ""\ndate = ""');
  expect(await page.evaluate(() => view.study.feed_in.source)).toBe("Was wäre, wenn im Bericht");
});

test("the reactive power of new solar systems can be asked, and the lines to paste say so", async ({ page }) => {
  await open(page, "study.html");
  await page.locator("#cos").evaluate((input) => {
    input.value = "90";
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
  await expect(page.locator("#changes")).toContainText("neue Solaranlagen bei Nennleistung mit cos φ 0,90 statt 1");
  await expect(page.locator("#top")).toHaveAttribute("aria-busy", "false", { timeout: 90_000 });
  await expect(page.locator("#toml")).toContainText('[reactive]\ncurve = "q_u"\nsolar = 0.9\nsource = ""\ndate = ""');
  expect(await page.evaluate(() => view.study.reactive.source)).toBe("Was wäre, wenn im Bericht");
  // The factory setting of VDE-AR-N 4105:2026 unless another is chosen.
  await page.getByLabel("Blindleistung neuer PV nach").selectOption("cos_phi_p");
  await expect(page.locator("#top")).toHaveAttribute("aria-busy", "false", { timeout: 90_000 });
  await expect(page.locator("#toml")).toContainText('[reactive]\ncurve = "cos_phi_p"\nsolar = 0.9');
});

test("the sections are one click away, and stay in reach while reading", async ({ page }) => {
  await open(page, "study.html");
  const toc = page.getByRole("navigation", { name: "Abschnitte" });
  await toc.getByRole("link", { name: "Grundlagen" }).click();
  await expect(page.locator("#rests-title")).toBeInViewport();
  await expect(toc).toBeInViewport();
  await toc.getByRole("link", { name: "Antwort" }).click();
  await expect(page.locator("#answer")).toBeInViewport();
});

test("only the accepted share changes: the drawn futures are kept", async ({ page }) => {
  await open(page, "study.html");
  await page.locator("#accept").fill("40");
  await expect(page.locator("#answer")).toHaveText(/^Die Straße hält bis 2035/);
  await expect(page.locator("#changes")).toContainText("40 % statt 10 %");
});

test("answers that rest on different numbers of futures are compared by their share", async ({ page }) => {
  await open(page, "study.html");
  await page.getByLabel("Zukünfte, die reißen dürfen").fill("20");
  await expect(page.locator("#status")).toHaveText("", { timeout: 60_000 });
  // The counts stay what they were, of fewer futures: 151 of 500 and 32 of 100 are no change of 119.
  const [was, now] = ((await page.locator("#was").textContent()) ?? "").match(/\d+ %/g)?.map(Number.parseFloat) ?? [0, 0];
  expect(Math.abs((was ?? 0) - (now ?? 0))).toBeLessThan(8);
});

test("connection requests are answered in words, with the fix that makes them fit", async ({ page }) => {
  await open(page, "asked.html");
  const offers = page.locator("#offers li");
  await expect(offers).toHaveCount(2);
  await expect(offers.nth(0)).toContainText(/Ladepunkt: 40,0 kW Last an Knoten 124 ab 2035.*Sie passt nicht/);
  await expect(offers.nth(0)).toContainText("mit „Kabel und Trafo“");
  await expect(offers.nth(1)).toContainText(/Reserve: wie viel Last an Knoten 124 ab 2026.*Bis zu [\d,]+ kW passen/);
  await expect(page.locator("#rests")).toContainText("Spitzenkappung: Jede Solaranlage zählt mit höchstens 70 % ihrer Modulleistung.");
  await expect(page.locator("#compare")).toContainText(/\d+ Hausanschlüsse? auf andere Phasen gedreht/);
});

test("the worst future is one of those the answer speaks of", async ({ page }) => {
  // This street breaks by overload first, and by voltage in some of the same futures.
  await open(page, "Musterstadt/Hauptstraße.html");
  await expect(page.locator("#because")).toContainText("Zuerst: Überlast");
  await page.locator("#worst").click();
  await expect(page.locator("#story")).toContainText(/Das hält nicht:.*Überlast/);
});

test("the peaks behind an answer can be checked", async ({ page }) => {
  await open(page, "study.html");
  const row = page.locator("#peaks tbody tr", { hasText: "2045" });
  await expect(row).toContainText(/\d+: \d+ kW, g = 0,\d+/);
  const peak = (group) => outcome.peaks.find((one) => one.year === 2045 && one.group === group);
  expect(peak("all").kw).toBeLessThanOrEqual(peak("household").kw + peak("heat_pump").kw + peak("car").kw);
});

test("a future keeps its number in every cell and shows the street", async ({ page }) => {
  await open(page, "study.html");
  await page.locator("#worst").click();
  await expect(page.locator("#story")).toContainText("Das hält nicht: zu niedrige Spannung.");
  expect(await page.locator("#compare circle.mark").count()).toBe(expected.length);
  await expect(page.locator("#street-plot polyline")).toHaveCount(3);
  await expect(page.locator("#street-plot circle.mark")).toHaveCount(1);
  await expect(page.locator("#street-plot text", { hasText: /^Knoten \d+$/ })).toHaveCount(1);
  const number = Number(await page.locator("#future").inputValue());
  const finding = outcome.findings.find((f) => f.future === number && f.year === 2035);
  await expect(page.locator("#story")).toContainText(`${finding.heat_pumps} Wärmepumpen, ${finding.cars} E-Autos`);
  await expect(page.locator("#story")).toContainText("Jeder Zehn-Minuten-Schritt durchgerechnet: zu niedrige Spannung");
  await expect(page.locator("#story")).toContainText("Wochenprüfung der EN 50160");
  // A number outside the shown futures says so.
  await page.locator("#future").fill("400");
  await expect(page.locator("#future")).toHaveAttribute("aria-invalid", "true");
  await expect(page.locator("#story")).toContainText("Gezeigt sind die Zukünfte 1 bis 100");
  await page.locator("#future").fill(String(number));
  await expect(page.locator("#future")).toHaveAttribute("aria-invalid", "false");
  // Opened on its own, a report has no way back to an area.
  await expect(page.locator("#back")).toBeHidden();
  // A click between dots chooses the year and keeps the future.
  const other = page.locator("#compare button[data-row='0'][data-year='0'] svg");
  const box = await other.boundingBox();
  await other.click({ position: { x: (8 / 160) * box.width, y: (8.5 / 41) * box.height } });
  await expect(page.locator("#compare button[data-row='0'][data-year='0']")).toHaveAttribute("aria-pressed", "true");
  expect(Number(await page.locator("#future").inputValue())).toBe(number);
});

test("the comparison works by keyboard", async ({ page }) => {
  await open(page, "study.html");
  await page.locator("#compare [aria-pressed=true]").focus();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("End");
  await expect(page.locator("#compare :focus")).toHaveAccessibleName(/^Zweites Kabel, 2045 .*reißt$/);
  await expect(page.locator("#why-title")).toHaveText("Warum? Zweites Kabel, 2045");
  await expect(page.locator("#compare button[tabindex='0']")).toHaveCount(1);
});

test("a fix that does nothing here says why, and a rule is laid anew", async ({ page }) => {
  await open(page, "idle.html");
  const rows = page.locator("#compare tbody tr");
  await expect(rows.nth(1)).toContainText("Bewirkt hier nichts. Die Preisliste nennt keine 2 Größen über den heutigen 250 kVA.");
  await expect(rows.nth(1).locator("button")).toHaveCount(0);
  await expect(page.locator("#decided")).toContainText("Sie bewirkt hier nichts. Die Preisliste");
  await expect(rows.nth(2)).toContainText("zweites Kabel bis Knoten 116, 320 m");
  await page.locator("#compare [aria-pressed=true]").focus();
  await page.keyboard.press("ArrowDown");
  await expect(page.locator("#compare :focus")).toHaveAccessibleName(/^Zweites Kabel, /);
  // With as few devices as today no feeder needs a cable.
  for (const key of ["heat_pump", "car", "solar"]) await page.locator(`#share-${key}`).fill("12");
  await expect(page.locator("#answer")).toHaveText("Die Straße hält bis 2035, ohne Maßnahme.");
  await expect(rows.nth(2)).toContainText("Bewirkt hier nichts. In keinem Abgang reißt oft genug eine Grenze");
  await expect(page.locator("#compare button[tabindex='0']")).toHaveAccessibleName(/^Ohne Maßnahme, /);
  await page.locator("#reset").click();
  await expect(rows.nth(2)).toContainText("zweites Kabel bis Knoten 116, 320 m");
});

test("names are text, and no script runs but the page's own", async ({ page }) => {
  const heard = await open(page, "trap.html");
  await expect(page.locator("img")).toHaveCount(0);
  expect(await page.title()).toContain("<img src=x");
  await expect(page.locator("#compare")).toContainText("</script><img src=x onerror=");
  await expect(page.locator("#rests")).toContainText("Vieradrig, TN-C-S");
  await expect(page.locator("#rests")).toContainText("über 10 Ω geerdet");
  await expect(page.locator("#rests")).toContainText("am Trafo fest; Erde von 100 Ω·m.");
  await page.locator("#worst").click();
  await expect(page.locator("#story")).toContainText("Der Neutralleiter steigt gegen Erde auf höchstens");
  expect(heard).toEqual([]);
  // Even a script that got in would be refused.
  await page.evaluate(() => {
    const script = document.createElement("script");
    script.textContent = "document.title = 'broken'";
    document.body.append(script);
  });
  expect(await page.title()).not.toBe("broken");
});

test("the page can open no connection", async ({ page, context }) => {
  await context.setOffline(false);
  await open(page, "study.html");
  const refused = await page.evaluate(() => fetch("https://example.org/").then(() => "open", (error) => error.name));
  expect(refused).toBe("TypeError");
  const policy = await page.evaluate(() => new Promise((done) => {
    document.addEventListener("securitypolicyviolation", (event) => done(event.effectiveDirective));
    fetch("https://example.org/").catch(() => {});
  }));
  expect(policy).toBe("connect-src");
});

test("a report of the result only holds no grid and says so", async ({ page }) => {
  const held = (name, id) => {
    const html = readFileSync(at(name), "utf8");
    const packed = html.match(new RegExp(`id="${id}">([^<]*)<`))[1];
    return packed && gunzipSync(Buffer.from(packed, "base64")).toString();
  };
  expect(JSON.parse(held("study.html", "data")).grid).toContain('"lines"');
  expect(JSON.parse(held("result.html", "data")).grid).toBeNull();
  expect(held("result.html", "data")).not.toContain("r1_ohm");
  expect(held("result.html", "module")).toBe("");
  await open(page, "result.html");
  await expect(page.locator("#answer")).toHaveText(answer);
  await expect(page.locator("#holds-grid")).toContainText("nicht das Netz");
  await expect(page.locator("#ask input")).toHaveCount(0);
  await expect(page.locator("#ask")).toContainText("ohne das Netz geschrieben");
});

for (const colorScheme of ["light", "dark"]) {
  for (const width of [360, 1280]) {
    test(`accessible in ${colorScheme} at ${width} px`, async ({ page }) => {
      await page.emulateMedia({ colorScheme });
      await page.setViewportSize({ width, height: 900 });
      await open(page, "study.html");
      await page.locator("#worst").click();
      await expect(page.locator("#street")).toBeVisible();
      await page.locator("#numbers summary").click();
      const { violations } = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa", "best-practice"]).analyze();
      expect(violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(", ")}`)).toEqual([]);
      const over = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
      expect(over, "the page scrolls sideways").toBeLessThanOrEqual(0);
    });
  }
}

test("on paper there are no controls, and the numbers are open", async ({ page }) => {
  await open(page, "study.html");
  await page.emulateMedia({ media: "print" });
  await page.evaluate(() => dispatchEvent(new Event("beforeprint")));
  await expect(page.locator("#ask")).toBeHidden();
  await expect(page.locator("#all-numbers table")).toBeVisible();
});

test("one year of an exported grid holds, and what was odd, filled in or there already is named", async ({ page }) => {
  const heard = await open(page, "small.html");
  await expect(page.locator("#answer")).toHaveText("Die Straße hält bis 2026, ohne Maßnahme.");
  await expect(page.locator("#compare button")).toHaveCount(1);
  await expect(page.locator("#rests")).toContainText("Ein Trafo hat eine relative Kurzschlussspannung unter 3 % oder über 8 %");
  for (const said of ["50 Kabel ohne Nullimpedanz", "Kabelregister", "Heute schon da: 1 Solaranlage.", "Heute schon da: 1 Wärmepumpe.", "IEC 60909-2"])
    await expect(page.locator("#rests")).toContainText(said);
  await page.locator("#share-car").fill("100");
  await expect(page.locator("#changes")).toContainText("100 % statt 90 %");
  await expect(page.locator("#answer")).toHaveText(/^Die Straße hält/);
  expect(heard).toEqual([]);
});

for (const width of [360, 1280]) {
  test(`twelve years and eight fixes fit at ${width} px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 900 });
    const heard = await open(page, "large.html");
    await expect(page.locator("#compare button")).toHaveCount(12 * 9);
    // A decision says what it does not achieve.
    await expect(page.locator("#decided")).toContainText("Beschlossen: „Regelbarer Trafo“, ab 2034 in Betrieb, Beginn bis 01/2032. Der Trafo wird ohnehin erneuert. Damit hält die Straße nur bis ");
    await expect(page.locator("#decided")).toContainText("vor der Inbetriebnahme.Netzplanung, 12/2026");
    await expect(page.locator("#compare .tag", { hasText: "beschlossen, ab 2034" })).toHaveCount(1);
    const over = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
    expect(over).toBeLessThanOrEqual(0);
    // The year it holds is in sight without scrolling sideways.
    await page.locator("#compare td.until").first().scrollIntoViewIfNeeded();
    expect(await page.locator(".frame").first().evaluate((frame) => frame.scrollLeft)).toBe(0);
    expect(heard).toEqual([]);
  });
}
