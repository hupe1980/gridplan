// The pictures of README and site, made from the demonstration and the invented area:
// node shots.mjs <site folder> <gridpland>. Run it through `just shots`.
import { chromium } from "@playwright/test";
import { spawn } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const [site, gridpland] = process.argv.slice(2);
const report = (name) => new URL(`reports/${name}`, import.meta.url);
const outcome = JSON.parse(readFileSync(report("outcome.json"), "utf8"));
mkdirSync(`${site}/static/shots`, { recursive: true });

// The first picture of the landing page: a hundred futures of the demonstration in every year.
const { years } = outcome.verdict;
const cards = years.map(({ year, broken, futures }, index) => {
  // Neighbours of one kind in a row are one segment; the stylesheet dashes it into dots 8 apart. A
  // segment ends a unit after its last dot, which a browser would leave out at the very end.
  const dots = { ok: "", bad: "" };
  const failed = (future) => outcome.findings[future * years.length + index].broken.length > 0;
  for (let future = 0; future < 100; ) {
    const kind = failed(future);
    let end = future + 1;
    while (end % 10 !== 0 && failed(end) === kind) end += 1;
    dots[kind ? "bad" : "ok"] += `M${4 + (future % 10) * 8} ${4 + Math.floor(future / 10) * 8}h${(end - future - 1) * 8 + 1}`;
    future = end;
  }
  const bad = dots.bad && `<path class="bad" d="${dots.bad}"/><path class="hole" d="${dots.bad}"/>`;
  return `<li><b>${year}</b><svg viewBox="0 0 80 80" aria-hidden="true">${dots.ok && `<path class="ok" d="${dots.ok}"/>`}${bad}</svg><span>${Math.round((broken / futures) * 100)} % {{ trans(key="break", lang=lang) }}</span></li>`;
});
// The words come from the site's translations, so the partial serves English and German.
const caption = '{{ trans(key="dots", lang=lang) }}';
writeFileSync(`${site}/templates/partials/dots.html`, `<figure class="dots"><ol>${cards.join("\n")}</ol><figcaption>${caption}</figcaption></figure>\n`);

const browser = await chromium.launch({ channel: "chrome" });

/** Writes a picture as WebP; the browser converts, so nothing else has to be installed. */
async function save(page, name, options = {}) {
  const png = (await page.screenshot(options)).toString("base64");
  const blank = await browser.newPage();
  const webp = await blank.evaluate(async (data) => {
    const picture = new Image();
    picture.src = `data:image/png;base64,${data}`;
    await picture.decode();
    const canvas = document.createElement("canvas");
    [canvas.width, canvas.height] = [picture.width, picture.height];
    canvas.getContext("2d").drawImage(picture, 0, 0);
    return canvas.toDataURL("image/webp", 0.86).split(",")[1];
  }, png);
  await blank.close();
  writeFileSync(`${site}/static/shots/${name}.webp`, Buffer.from(webp, "base64"));
}

// The service over a copy of the area, for its desk.
const folder = join(mkdtempSync(join(tmpdir(), "shots-")), "Musterstadt");
cpSync(report("Musterstadt"), folder, { recursive: true, filter: (name) => !/\.(html|csv)$/.test(name) });
const service = spawn(gridpland, [folder, "--listen", "127.0.0.1:0"]);
const desk = await new Promise((done) => service.stdout.on("data", (text) => done(/http:\S+/.exec(String(text))[0])));

for (const colorScheme of ["light", "dark"]) {
  const context = await browser.newContext({ viewport: { width: 1200, height: 860 }, deviceScaleFactor: 2, colorScheme, locale: "de-DE", reducedMotion: "reduce" });
  const page = await context.newPage();
  /** The part of the page from one element to another, with some air. */
  const part = async (from, to) => {
    const [a, b] = [await page.locator(from).boundingBox(), await page.locator(to).boundingBox()];
    return { x: 0, y: a.y - 20, width: 1200, height: b.y + b.height - a.y + 40 };
  };
  await page.goto(report("study.html").href);
  await page.locator("#compare button").first().waitFor();
  await save(page, `report-${colorScheme}`);
  await save(page, `compare-${colorScheme}`, { fullPage: true, clip: await part("#compare-title", "#compare") });
  await save(page, `why-${colorScheme}`, { fullPage: true, clip: await part("#why-title", "#plots") });
  await page.locator("#worst").click();
  await page.locator("#street-plot svg").waitFor();
  await page.mouse.move(0, 0);
  await page.evaluate(() => { document.activeElement.blur(); scrollTo(0, 0); });
  await save(page, `future-${colorScheme}`, { fullPage: true, clip: await part("#future-title", "#street") });
  await page.goto(report("Musterstadt/area.html").href);
  await page.locator("#order a").first().waitFor();
  await save(page, `area-${colorScheme}`);
  await page.setViewportSize({ width: 1440, height: 900 });
  // Every street answered, then the overview with a year chosen.
  await page.goto(new URL("streets", desk).href);
  await page.waitForFunction(() => !document.querySelector(".note") && document.querySelectorAll("#order tbody tr").length === 12, null, { timeout: 180_000 });
  await page.getByRole("link", { name: "Überblick" }).click();
  await page.locator(".when button:enabled").nth(1).waitFor();
  await page.mouse.move(0, 0);
  await save(page, `desk-${colorScheme}`);
  // The streets of the second year that has any, and the first of them.
  await page.locator(".when button:enabled").nth(1).click();
  await page.waitForFunction(() => location.pathname === "/streets" && document.querySelectorAll("#order tbody tr").length < 12);
  await page.locator("#order tbody a").first().click();
  await page.locator(".figures").waitFor();
  await page.mouse.move(0, 0);
  await save(page, `street-${colorScheme}`, { fullPage: true });
  await context.close();
}
service.kill();
rmSync(folder, { recursive: true, force: true });

// What a link to the site looks like in a message.
const page = await browser.newPage({ viewport: { width: 1200, height: 630 }, colorScheme: "light" });
await page.setContent(`<style>${readFileSync(`${site}/static/style.css`, "utf8")}
  body { padding: 56px 64px; height: 630px } h1 { font-size: 68px; margin: 0 0 12px; max-width: none } p { font-size: 27px; margin: 0; color: var(--dim) } .dots { margin-top: 44px } .dots figcaption { display: none } .dots b { font-size: 24px } .dots span { font-size: 20px }
</style><h1>Until when does this street hold?</h1><p>gridplan · open-source planning for low-voltage grids</p><figure class="dots"><ol>${cards.join("").replaceAll('{{ trans(key="break", lang=lang) }}', "break")}</ol></figure>`);
await page.screenshot({ path: `${site}/static/og.png` });
await browser.close();
