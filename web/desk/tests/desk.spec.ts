import { type ChildProcess, execFileSync, spawn } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import AxeBuilder from "@axe-core/playwright";
import { test as base, expect, type Page } from "@playwright/test";
import { readAssumptions, writeDecision, writeRequest } from "../src/assumptions";

const program = (name: string) => new URL(`../../../target/release/${name}`, import.meta.url).pathname;

/** A folder with two short studies, the second with a name that tries to be markup. */
function folder() {
  const at = mkdtempSync(join(tmpdir(), "gridpland-"));
  execFileSync(program("gridplan"), ["demo", at]);
  const study = readFileSync(join(at, "study.toml"), "utf8").replace(/years = .*/, "years = [2026, 2045]");
  const [head, ...fixes] = study.split("[[fix]]");
  writeFileSync(join(at, "study.toml"), `${head}[[fix]]${fixes[2]}`);
  const trap = (head ?? "").replace(
    'name = "Musterstraße"',
    `name = "<img src=x onerror=document.title='broken'>"`,
  );
  writeFileSync(join(at, "trap.toml"), trap.replace("accept = 0.10", "accept = 0.5"));
  return at;
}

type Desk = { at: string; url: string };

/** Adds two connection requests to the first study: one fits, one does not. They take most of its calculation. */
function ask(desk: Desk) {
  const file = join(desk.at, "study.toml");
  const request = (name: string, kw: number) =>
    `\n[[request]]\nname = "${name}"\nnode = 124\nkw = ${kw}\nkind = "load"\nyear = 2026\n`;
  writeFileSync(file, readFileSync(file, "utf8") + request("Wallbox", 11) + request("Ladepark", 200));
}
const test = base.extend<{ desk: Desk }>({
  // biome-ignore lint/correctness/noEmptyPattern: Playwright asks for a pattern
  desk: async ({}, use) => {
    const at = folder();
    const service: ChildProcess = spawn(program("gridpland"), [at, "--listen", "127.0.0.1:0"]);
    const url = await new Promise<string>((done, fail) => {
      service.stdout?.on("data", (text) => {
        const found = /http:\S+/.exec(String(text));
        if (found) done(found[0]);
      });
      service.on("exit", () => fail(new Error("gridpland ended")));
    });
    await use({ at, url });
    service.kill();
    rmSync(at, { recursive: true, force: true });
  },
});

/** Opens the area once every street is answered; returns what the page complained about. */
async function answered(page: Page, desk: Desk) {
  const heard: string[] = [];
  page.on("pageerror", (error) => heard.push(error.message));
  page.on("console", (message) => heard.push(message.text()));
  page.on("request", (request) => {
    if (!request.url().startsWith(desk.url)) heard.push(request.url());
  });
  await page.goto(`${desk.url}/streets`);
  await expect(page.locator("#order tbody tr")).toHaveCount(2);
  await expect(page.locator(".note")).toHaveCount(0);
  return heard;
}

test("streets appear in their order, and a name is never markup", async ({ page, desk }) => {
  const heard = await answered(page, desk);
  await expect(page.locator(".bar [aria-current=page]")).toHaveText("Straßen 2");
  await page.getByRole("link", { name: "Überblick" }).click();
  await expect(page).toHaveURL(`${desk.url}/`);
  await expect(page.locator("h1")).toHaveText("2045 halten keine mehr von 2 Straßen.");
  await page.goBack();
  await expect(page.locator("#order")).toContainText("<img src=x onerror");
  expect(await page.locator("img").count()).toBe(0);
  expect(heard).toEqual([]);
});

test("a saved study is answered again, a wrong one is not saved @alone", async ({ page, desk }) => {
  await answered(page, desk);
  await page.locator("#order").getByRole("link", { name: "Musterstraße" }).click();
  await expect(page.locator("h1")).toContainText("Die Straße hält bis 2026.");
  await page.getByText("Studie als Text").click();
  const study = page.getByLabel("Studiendatei");
  const text = await study.inputValue();
  await study.fill(text.replace("accept = 0.10", "accept = 7"));
  await page.getByRole("button", { name: "Speichern und neu rechnen" }).click();
  await expect(page.getByRole("region", { name: "Welche Annahmen?" }).getByRole("alert")).toContainText(
    "accept: Gib den Anteil der Zukünfte",
  );
  expect(readFileSync(join(desk.at, "study.toml"), "utf8")).toBe(text);
  // The field the service names is marked.
  await expect(page.getByLabel("Zugelassener Anteil")).toHaveAttribute("aria-invalid", "true");

  // Heat pumps and cars stay at a tenth of the homes: nothing breaks.
  const empty = text.replace(/2045 = 0\.[89]0/g, "2045 = 0.10").replace(/2030 = 0\.3[05]/g, "2030 = 0.10");
  const began = Date.now();
  await study.fill(empty);
  await page.getByRole("button", { name: "Speichern und neu rechnen" }).click();
  await expect(page.locator("h1")).toHaveText("Die Straße hält bis 2045, ohne Maßnahme.");
  console.log(`answered again in ${((Date.now() - began) / 1000).toFixed(1)} s`);
  expect(Date.now() - began).toBeLessThan(10_000);
  expect(readFileSync(join(desk.at, "study.toml"), "utf8")).toBe(empty);
});

test("a text somebody else overtook is kept and not saved", async ({ page, desk }) => {
  await answered(page, desk);
  await page.goto(`${desk.url}/street/study.toml`);
  await page.getByText("Studie als Text").click();
  const study = page.getByLabel("Studiendatei");
  const text = await study.inputValue();
  await study.fill(`${text}\n# mine`);
  writeFileSync(join(desk.at, "study.toml"), `${text}\n# theirs`);
  await page.waitForTimeout(6_000);
  await page.getByRole("button", { name: "Speichern und neu rechnen" }).click();
  await expect(page.getByRole("region", { name: "Welche Annahmen?" }).getByRole("alert")).toContainText(
    "Jemand hat die Studie inzwischen geändert",
  );
  expect(await study.inputValue()).toContain("# mine");
  await page.getByRole("button", { name: "Verwerfen" }).click();
  await expect(study).toHaveValue(/# theirs$/);
});

test("a year leads to its streets, to the next one and back", async ({ page, desk }) => {
  await answered(page, desk);
  await page.getByRole("link", { name: "Überblick" }).click();
  await page.getByRole("button", { name: /^2045/ }).click();
  await expect(page).toHaveURL(`${desk.url}/streets?year=2045`);
  await expect(page.locator("#order-title")).toHaveText("Alle Straßen · reißen zuerst 2045");
  await page.locator("#order tbody a").first().click();
  await expect(page.locator(".crumb")).toContainText("1 von 2");
  await page.getByRole("link", { name: "Danach" }).click();
  await expect(page.locator(".crumb")).toContainText("2 von 2");
  await expect(page.getByRole("link", { name: "Danach" })).toHaveCount(0);
  await page.getByRole("link", { name: "reißen zuerst 2045" }).click();
  await expect(page).toHaveURL(`${desk.url}/streets?year=2045`);
  await expect(page.locator("#order .left")).toContainText("zuletzt geöffnet");

  await page.getByRole("searchbox").fill("muster");
  await expect(page.locator("#order tbody tr")).toHaveCount(1);
  await page.getByRole("searchbox").fill("nowhere");
  await expect(page.locator("h1")).toHaveText("Keine Straße passt zu „nowhere“.");
  await expect(page.getByRole("searchbox")).toBeFocused();
});

test("a figure is changed in the form and nothing else in the file", async ({ page, desk }) => {
  const text = readFileSync(join(desk.at, "study.toml"), "utf8");
  await answered(page, desk);
  await page.goto(`${desk.url}/street/study.toml`);
  const save = page.getByRole("button", { name: "Speichern und neu rechnen" });
  await expect(save).toBeDisabled();
  await page.getByLabel("Zugelassener Anteil").fill("120");
  await expect(page.getByLabel("Zugelassener Anteil")).toHaveAttribute("aria-invalid", "true");
  await page.getByLabel("Zugelassener Anteil").fill("12.5");
  await expect(page.getByLabel("Zugelassener Anteil")).not.toHaveAttribute("aria-invalid");
  // A changed text asks before the page is left; left anyway, the file is as it was.
  let asked = false;
  page.once("dialog", async (dialog) => {
    asked = dialog.type() === "beforeunload";
    await dialog.accept();
  });
  await page.reload();
  expect(asked).toBe(true);
  await expect(save).toBeDisabled();
  await page.getByLabel("Zugelassener Anteil").fill("12.5");
  await page.getByLabel("E-Autos 2045").fill("40");
  await save.click();
  await expect(save).toBeDisabled();
  const lines = (study: string) => study.split("\n");
  const now = lines(readFileSync(join(desk.at, "study.toml"), "utf8"));
  const before = lines(text);
  expect(now.length).toBe(before.length);
  const changed = now.filter((line, index) => line !== before[index]);
  expect(changed).toHaveLength(2);
  expect(changed.join()).toContain("accept = 0.125");
  expect(changed.join()).toContain("2045 = 0.4");
});

test("a decision is written, shown everywhere, changed and taken back @alone", async ({ page, desk }) => {
  const file = join(desk.at, "study.toml");
  // Without connection requests, for which a decided fix counts, a decision calculates nothing.
  const text = readFileSync(file, "utf8");
  await answered(page, desk);
  await expect(page.getByRole("button", { name: "Noch zu entscheiden · 2" })).toBeVisible();
  await page.goto(`${desk.url}/street/study.toml`);
  await page.getByRole("button", { name: "Maßnahme beschließen" }).click();
  // Nothing is decided without a reason and a name.
  await page.getByRole("button", { name: "Beschluss festhalten" }).click();
  expect(readFileSync(file, "utf8")).toBe(text);
  await page.getByLabel("In Betrieb ab").fill("2044");
  await page.getByLabel("Warum diese?").fill('Der "Trafo"\nist <b>alt</b>.');
  await page.getByLabel("Wer hat entschieden?").fill("Netzplanung");
  const { violations } = await new AxeBuilder({ page }).analyze();
  expect(violations.map((v) => `${v.id}: ${v.nodes[0]?.html}`)).toEqual([]);
  const began = Date.now();
  await page.getByRole("button", { name: "Beschluss festhalten" }).click();
  await expect(page.locator(".decided")).toContainText(
    'ab 2044 in Betrieb, Beginn bis 01/2042. Der "Trafo" ist <b>alt</b>.',
  );
  expect(Date.now() - began).toBeLessThan(5_000);
  const now = readFileSync(file, "utf8");
  expect(now.startsWith(text.trimEnd())).toBe(true);
  expect(now).toContain('reason = "Der \\"Trafo\\" ist <b>alt</b>."');

  await page.getByRole("button", { name: "Ändern" }).click();
  await page.getByLabel("In Betrieb ab").fill("2046");
  await expect(page.locator(".decide")).toContainText(
    "Schon 2045 reißt eine Grenze, vor der Inbetriebnahme.",
  );
  await page.getByRole("button", { name: "Beschluss festhalten" }).click();
  await expect(page.locator(".decided")).toContainText("ab 2046 in Betrieb, Beginn bis 01/2044.");
  expect(readFileSync(file, "utf8")).toBe(now.replace("year = 2044", "year = 2046"));

  // The area knows it, and its period leads to it.
  await page.goto(desk.url);
  await expect(page.getByText("Als Nächstes zu entscheiden")).toBeVisible();
  await expect(page.locator("#build tbody th")).toHaveText(["bis 2026", "2027 bis 2045", "nach 2045"]);
  await page.getByRole("button", { name: "nach 2045", exact: true }).click();
  await expect(page).toHaveURL(`${desk.url}/streets?build=0`);
  await expect(page.locator("#order tbody tr")).toHaveCount(1);
  await expect(page.locator("#order")).toContainText("beschlossen, ab 2046");
  await page.getByRole("button", { name: "nach 2045: aufheben" }).click();
  await page.getByRole("button", { name: "Noch zu entscheiden · 1" }).click();
  await expect(page.locator("#order")).not.toContainText("beschlossen, ab");
  await page.getByRole("button", { name: "Beschlossen · 1" }).click();
  // The browser's way back undoes one choice after the other.
  await page.goBack();
  await expect(page).toHaveURL(/\?decided=false$/);
  await expect(page.locator("#order")).not.toContainText("beschlossen, ab");
  await page.goForward();
  await expect(page.locator("#order")).toContainText("beschlossen, ab 2046");
  await page.locator("#order tbody a").first().click();
  await page.getByRole("button", { name: "Zurücknehmen" }).click();
  await expect(page.getByRole("button", { name: "Maßnahme beschließen" })).toBeVisible();
  expect(readFileSync(file, "utf8").trimEnd()).toBe(text.trimEnd());
});

test("a decision that comes too late or ends too early is found", async ({ page, desk }) => {
  const file = join(desk.at, "study.toml");
  writeFileSync(
    file,
    `${readFileSync(file, "utf8")}\n[decision]\nfix = "Kabel und Trafo"\nyear = 2046\nreason = "Nötig"\nby = "Netzplanung"\ndate = "2026-12"\n`,
  );
  await answered(page, desk);
  await page.getByRole("button", { name: "Beschluss reicht nicht · 1" }).click();
  await expect(page).toHaveURL(/\?short=true$/);
  await expect(page.locator("#order tbody tr")).toHaveCount(1);
});

test("the year work has to begin and a missing figure lead to their streets", async ({ page, desk }) => {
  const heard = await answered(page, desk);
  await page.goto(desk.url);
  // In service from 2045, less the 24 months of the transformer.
  await expect(page.locator("#starts tbody tr")).toHaveText(["20431 Straße78.000\u00a0€"]);
  await page.locator("#starts").getByRole("button", { name: "2043" }).click();
  await expect(page).toHaveURL(`${desk.url}/streets?start=2043`);
  await expect(page.locator("#order tbody tr")).toHaveCount(1);
  await expect(page.locator("#order .fix")).toContainText("Beginn bis 01/2043");
  await page.getByRole("button", { name: "Beginn 2043: aufheben" }).click();
  await expect(page.locator("#order tbody tr")).toHaveCount(2);

  // The form says by when a chosen year of service would have to begin.
  await page.goto(`${desk.url}/street/study.toml`);
  await page.getByRole("button", { name: "Maßnahme beschließen" }).click();
  await page.getByLabel("In Betrieb ab").fill("2040");
  await expect(page.locator(".decide")).toContainText("Die Arbeit muss bis 01/2038 beginnen.");

  // Without the lead time of the cable the start of both is unknown, and the list says why.
  const file = join(desk.at, "study.toml");
  writeFileSync(file, readFileSync(file, "utf8").replace("cable = 18\n", ""));
  await page.goto(`${desk.url}/open`);
  await expect(page.locator("h1")).toHaveText("Alles gerechnet, 1 Angabe fehlt.");
  const row = page.locator("#missing tbody tr");
  await expect(row).toHaveText([/In lead_time fehlt cable, die Monate für ein Kabel.*1 Straße.*study\.toml/]);
  await row.getByRole("link", { name: "1 Straße" }).click();
  await expect(page).toHaveURL(`${desk.url}/streets?missing=lead_time.cable`);
  await expect(page.locator("#order tbody tr")).toHaveCount(1);
  await page.goto(`${desk.url}/streets?missing=${encodeURIComponent("<img src=x>")}`);
  await expect(page.locator("#order-title")).toHaveText("Alle Straßen · es fehlt <img src=x>");
  expect(await page.locator("img").count()).toBe(0);
  expect(heard).toEqual([]);
});

test("a street says how long a limit breaks, and what to do without its grid file", async ({
  page,
  desk,
}) => {
  await page.goto(`${desk.url}/street/study.toml`);
  await expect(page.getByText("Am Stück reißt eine Grenze typisch")).toBeVisible();
  writeFileSync(join(desk.at, "gone.toml"), 'name = "Weg"\ngrid = "gone.json"\nlike = "study.toml"\n');
  await page.goto(`${desk.url}/street/gone.toml`);
  await expect(page.getByText("Es liegt an der Netzdatei")).toBeVisible({ timeout: 30_000 });
});

test("open streets are worked through one after the other", async ({ page, desk }) => {
  const text = readFileSync(join(desk.at, "study.toml"), "utf8");
  for (const name of ["Nord 1", "Nord 2", "Nord 3"])
    writeFileSync(join(desk.at, `${name}.toml`), text.replace('name = "Musterstraße"', `name = "${name}"`));
  await page.goto(`${desk.url}/streets`);
  await expect(page.locator("#order tbody tr")).toHaveCount(5);
  await page.getByRole("searchbox").fill("nord");
  await expect(page.locator(".bar .find")).toContainText("3 von 5 Straßen");
  // The overview keeps the search, and a period leads back to its streets.
  await page.getByRole("link", { name: "Überblick" }).click();
  await page.getByRole("button", { name: "2027 bis 2045" }).click();
  await expect(page.locator("#order-title")).toBeInViewport();
  await page.getByRole("button", { name: "Noch zu entscheiden · 3" }).click();
  await expect(page).toHaveURL(`${desk.url}/streets?find=nord&decided=false&build=2045`);
  await page.locator("#order tbody a").first().click();
  await page.getByRole("button", { name: "Kabel und Trafo beschließen" }).click();
  await expect(page.getByLabel("Warum diese?")).toBeFocused();
  await page.getByLabel("Warum diese?").fill("Nötig");
  await page.getByLabel("Wer hat entschieden?").fill("Netzplanung");
  await page.getByRole("button", { name: "Beschluss festhalten" }).click();
  await expect(page.locator(".crumb")).toContainText("nicht mehr dabei, noch 2");
  await page.getByRole("link", { name: "Nächste Straße" }).click();
  await expect(page.locator(".crumb")).toContainText("Nord 2");
  await expect(page.locator(".crumb")).toContainText("1 von 2");
});

test("a building programme decides what was marked and names what it could not", async ({ page, desk }) => {
  const text = readFileSync(join(desk.at, "study.toml"), "utf8");
  for (const name of ["Nord 1", "Nord 2", "Nord 3"])
    writeFileSync(join(desk.at, `${name}.toml`), text.replace('name = "Musterstraße"', `name = "${name}"`));
  await page.goto(`${desk.url}/streets?find=nord`);
  await expect(page.locator("#order tbody tr")).toHaveCount(3);
  await page.getByLabel("Alle auf dieser Seite markieren").check();
  await page.getByLabel("Nord 3 markieren").uncheck();
  await expect(page.locator(".programme")).toContainText("2 Straßen markiert");
  // Somebody else is faster with one of them.
  const theirs =
    '\n[decision]\nfix = "Kabel und Trafo"\nyear = 2030\nreason = "Schneller"\nby = "B"\ndate = "2026-12"\n';
  await page.route("**/streets/Nord%202.toml", async (route) => {
    const response = await route.fetch();
    writeFileSync(
      join(desk.at, "Nord 2.toml"),
      text.replace('name = "Musterstraße"', 'name = "Nord 2"') + theirs,
    );
    await route.fulfill({ response });
  });
  await page.getByLabel("Warum?").fill("Bauprogramm 2040");
  await page.getByLabel("Wer?").fill("Netzplanung");
  await page.getByRole("button", { name: "Gemeinsam beschließen" }).click();
  await expect(
    page.locator("#order-title ~ * .note, section .note").filter({ hasText: "1 Straße beschlossen." }),
  ).toContainText("Nord 2: Jemand hat die Studie inzwischen geändert.");
  await expect(page.locator("#order-title")).toBeInViewport();
  const study = (name: string) => readFileSync(join(desk.at, `${name}.toml`), "utf8");
  expect(study("Nord 1")).toContain('reason = "Bauprogramm 2040"');
  expect(study("Nord 1")).toContain("year = 2045");
  expect(study("Nord 2")).toContain('reason = "Schneller"');
  expect(study("Nord 3")).not.toContain("\n[decision]");
});

test("a programme takes all pages of a selection and can be stopped", async ({ page, desk }) => {
  const text = readFileSync(join(desk.at, "study.toml"), "utf8");
  const names = ["Süd 1", "Süd 2", "Süd 3", "Süd 4"];
  for (const name of names)
    writeFileSync(join(desk.at, `${name}.toml`), text.replace('name = "Musterstraße"', `name = "${name}"`));
  // Pages of two streets, as if there were hundreds.
  await page.route(/\/api\/v1\/area\?(?!.*limit=)/, (route) =>
    route.continue({ url: `${route.request().url()}&limit=2` }),
  );
  await page.goto(`${desk.url}/streets?find=s%C3%BCd`);
  await expect(page.locator(".bar .find")).toContainText("4 von 6 Straßen");
  const form = page.locator(".programme");
  await page.getByLabel("Alle auf dieser Seite markieren").check();
  await expect(form).toContainText("2 Straßen markiert");
  await page.getByRole("button", { name: "Auch alle anderen Seiten markieren" }).click();
  await expect(form).toContainText("4 Straßen markiert, je die günstigste Maßnahme, zusammen 312.000 €.");
  await expect(page.getByRole("button", { name: "Auch alle anderen Seiten markieren" })).toHaveCount(0);
  // Another selection starts without marks.
  await page.getByRole("button", { name: "Noch zu entscheiden · 4" }).click();
  await expect(form).toHaveCount(0);
  await page.getByLabel("Alle auf dieser Seite markieren").check();
  await page.getByRole("button", { name: "Auch alle anderen Seiten markieren" }).click();
  await page.getByLabel("Süd 2 markieren").uncheck();
  await expect(form).toContainText("3 Straßen markiert");
  await page.getByLabel("Süd 2 markieren").check();

  // Stopped while the first one is saved.
  let go = () => {};
  const held = new Promise<void>((done) => {
    go = done;
  });
  await page.route("**/streets/S*.toml", async (route) => {
    await held;
    await route.continue();
  });
  await page.getByLabel("Warum?").fill("Bauprogramm Süd");
  await page.getByLabel("Wer?").fill("Netzplanung");
  await page.getByRole("button", { name: "Gemeinsam beschließen" }).click();
  await page.getByRole("button", { name: "Anhalten" }).click();
  go();
  const note = page.locator("section .note").filter({ hasText: "1 Straße beschlossen." });
  await expect(note).toContainText("Angehalten: 3 Straßen noch markiert.");
  // Somebody else decides one of those that are marked.
  const open = (name: string) =>
    !readFileSync(join(desk.at, `${name}.toml`), "utf8").includes("\n[decision]");
  const taken = names.filter(open)[1] ?? "";
  const file = join(desk.at, `${taken}.toml`);
  writeFileSync(
    file,
    `${readFileSync(file, "utf8")}\n[decision]\nfix = "Kabel und Trafo"\nyear = 2030\nreason = "Schneller"\nby = "B"\ndate = "2026-12"\n`,
  );
  await expect
    .poll(
      async () =>
        (await (await page.request.get(`${desk.url}/api/v1/streets/${taken}.toml`)).json()).plan?.decided,
    )
    .toBe(true);
  await page.getByRole("button", { name: "Gemeinsam beschließen" }).click();
  await expect(page.locator("section .note").filter({ hasText: "2 Straßen beschlossen." })).toContainText(
    `${taken}: Jemand hat inzwischen schon entschieden.`,
  );
  for (const name of names)
    expect(readFileSync(join(desk.at, `${name}.toml`), "utf8")).toContain(
      name === taken ? 'reason = "Schneller"' : 'reason = "Bauprogramm Süd"',
    );
  // What somebody else decided is not marked any more.
  await expect(form).toHaveCount(0);
});

test("a grid without a study gets one that follows a street", async ({ page, desk }) => {
  await answered(page, desk);
  writeFileSync(join(desk.at, "Neubau.json"), readFileSync(join(desk.at, "street.json")));
  // The bar counts what waits, and leads to it.
  await page.getByRole("link", { name: "Zu klären 1" }).click();
  await expect(page).toHaveURL(`${desk.url}/open`);
  await expect(page.getByRole("heading", { name: "1 Netz ohne Studie" })).toBeVisible();
  await page.getByLabel("Annahmen von").selectOption({ label: "Musterstraße" });
  await page.getByRole("button", { name: "Studie anlegen" }).click();
  await expect(page.getByRole("heading", { name: "Nichts zu klären." })).toBeVisible();
  await page.getByRole("link", { name: /^Straßen/ }).click();
  await expect(page.locator("#order")).toContainText("Neubau");
  expect(readFileSync(join(desk.at, "Neubau.toml"), "utf8")).toContain('like = "study.toml"');
});

test("the assumptions say what every answer rests on, and lead to where they are changed", async ({
  page,
  desk,
}) => {
  await answered(page, desk);
  await page.getByRole("link", { name: "Annahmen" }).click();
  await expect(page).toHaveURL(`${desk.url}/assumptions`);
  await expect(page.locator("h1")).toHaveText("1 Straße rechnet mit denselben Annahmen, 1 mit anderen.");
  await expect(page.locator(".assumed")).toContainText("Solaranlagen beziehen keine Blindleistung.");
  await expect(page.locator(".assumed")).toContainText("Spannung 90 % bis 110 % der Nennspannung");
  await expect(page.getByRole("region", { name: "Nicht mit denselben Annahmen" })).toContainText("trap");
  // Nobody follows: a change would reach one street only, and the page says so.
  await expect(page.getByRole("region", { name: "Jede Studie steht für sich" })).toBeVisible();
  writeFileSync(
    join(desk.at, "side.toml"),
    'name = "Seitenweg"\ngrid = "street.json"\nlike = "study.toml"\n',
  );
  await page.getByRole("region", { name: "Studien, denen andere folgen" }).getByRole("link").first().click();
  await expect(page.locator(".crumb")).toBeVisible();
});

test("a street that follows another says so", async ({ page, desk }) => {
  writeFileSync(
    join(desk.at, "side.toml"),
    'name = "Seitenweg"\ngrid = "street.json"\nlike = "study.toml"\n',
  );
  await page.goto(`${desk.url}/street/side.toml`);
  await expect(page.getByText("Was hier nicht eigens steht, kommt aus")).toBeVisible();
  // The fixes follow too, and one can be decided here.
  await expect(page.locator("#fixes")).toContainText("zweites Kabel bis Knoten 116, 320 m");
  await page.getByRole("button", { name: "Kabel und Trafo beschließen" }).click();
  await page.getByLabel("Warum diese?").fill("Nötig");
  await page.getByLabel("Wer hat entschieden?").fill("Netzplanung");
  await page.getByRole("button", { name: "Beschluss festhalten" }).click();
  await expect(page.locator(".decided")).toContainText("„Kabel und Trafo“");
  await page.getByRole("link", { name: "study.toml" }).click();
  await expect(page.getByText("1 Straße folgt diesen Annahmen")).toBeVisible();
});

test("the report calculates and cannot call the service", async ({ page, desk }) => {
  await answered(page, desk);
  await page.goto(`${desk.url}/api/v1/streets/study.toml/report`);
  await expect(page.locator("#answer")).toContainText("Die Straße hält bis 2026.");
  await page.locator("#share-car").evaluate((input: HTMLInputElement) => {
    input.value = "20";
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
  await expect(page.locator("#was")).toHaveText("Rechnet neu …");
  await expect(page.locator("#top")).toHaveAttribute("aria-busy", "false");
  await expect(page.locator("#answer")).toHaveText(/^Die Straße hält /);
  const called = await page.evaluate(() =>
    fetch("/api/v1/area").then(
      () => "answered",
      () => "refused",
    ),
  );
  expect(called).toBe("refused");
});

for (const [colorScheme, contrast] of [
  ["light", "no-preference"],
  ["dark", "no-preference"],
  ["light", "more"],
  ["dark", "more"],
] as const)
  test(`no accessibility violation, ${colorScheme}, contrast ${contrast}`, async ({ page, desk }) => {
    await page.emulateMedia({ colorScheme, contrast });
    const text = readFileSync(join(desk.at, "study.toml"), "utf8");
    writeFileSync(join(desk.at, "nord.toml"), text.replace('name = "Musterstraße"', 'name = "Nord"'));
    writeFileSync(join(desk.at, "Neubau.json"), readFileSync(join(desk.at, "street.json")));
    ask(desk);
    await page.goto(`${desk.url}/streets`);
    await expect(page.locator("#order tbody tr")).toHaveCount(3);
    for (const path of ["/", "/streets", "/open", "/assumptions", "/street/study.toml"])
      for (const width of [360, 1280]) {
        await page.setViewportSize({ width, height: 900 });
        await page.goto(desk.url + path);
        // With everything open that a click opens.
        if (path === "/") {
          await expect(page.locator("#build")).toBeVisible();
        } else if (path === "/assumptions") {
          await expect(page.locator(".assumed")).toBeVisible();
        } else if (path === "/open") {
          await expect(page.locator("#grids-title")).toBeVisible();
        } else if (path === "/streets") {
          await expect(page.locator("#order")).toBeVisible();
          await page.getByLabel("Nord markieren").check();
          await expect(page.locator(".programme")).toBeVisible();
        } else {
          await expect(page.locator("#fixes")).toBeVisible();
          await expect(page.locator("#requests li")).toHaveCount(2);
          await page.getByRole("button", { name: "Maßnahme beschließen" }).click();
          await expect(page.getByLabel("Warum diese?")).toBeVisible();
        }
        const { violations } = await new AxeBuilder({ page }).analyze();
        expect(violations.map((v) => `${v.id}: ${v.nodes[0]?.html}`)).toEqual([]);
        expect(
          await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
        ).toBeLessThanOrEqual(0);
      }
  });

test("a street answers its connection requests", async ({ page, desk }) => {
  ask(desk);
  await answered(page, desk);
  await page.goto(`${desk.url}/street/study.toml`);
  const offers = page.locator("#requests li");
  await expect(offers).toHaveCount(2);
  await expect(offers.nth(0)).toContainText("Sie passt.");
  await expect(offers.nth(1)).toContainText(/Sie passt nicht; höchstens [\d,]+ kW passen\./);
  await expect(offers.nth(1)).toContainText("flexibler Netzanschluss");

  // Asked here, answered here, and taken back without a trace in the file.
  const file = join(desk.at, "study.toml");
  const text = readFileSync(file, "utf8");
  await page.getByRole("button", { name: "Anfrage prüfen" }).click();
  await expect(page.getByLabel("Wie heißt die Anfrage?")).toBeFocused();
  await page.getByLabel("Wie heißt die Anfrage?").fill('Haus "12"');
  await page.getByLabel("Knoten im Netz").fill("999");
  const { violations } = await new AxeBuilder({ page }).analyze();
  expect(violations.map((v) => `${v.id}: ${v.nodes[0]?.html}`)).toEqual([]);
  await page.getByRole("button", { name: "Rechnen", exact: true }).click();
  await expect(page.locator("#requests").getByRole("alert")).toContainText("Nichts wurde gespeichert.");
  expect(readFileSync(file, "utf8")).toBe(text);
  await page.getByLabel("Knoten im Netz").fill("124");
  await page.getByRole("button", { name: "Rechnen", exact: true }).click();
  await expect(offers).toHaveCount(3, { timeout: 20_000 });
  await expect(offers.nth(2)).toContainText(
    /Haus "12": Wie viel Last an Knoten 124.*Bis zu [\d,]+ kW passen/,
  );
  await page.getByRole("button", { name: 'Anfrage Haus "12" entfernen' }).click();
  await expect(offers).toHaveCount(2, { timeout: 20_000 });
  expect(readFileSync(file, "utf8").trimEnd()).toBe(text.trimEnd());
});

test("what was typed outlives a file that is gone for a moment", async ({ page, desk }) => {
  const file = join(desk.at, "study.toml");
  await answered(page, desk);
  await page.goto(`${desk.url}/street/study.toml`);
  await page.getByText("Studie als Text").click();
  const study = page.getByLabel("Studiendatei");
  const text = await study.inputValue();
  await study.fill(`${text}\n# mine`);
  rmSync(file);
  await expect(page.locator(".note").first()).toContainText("Diese Straße gibt es hier nicht.", {
    timeout: 15_000,
  });
  writeFileSync(file, text);
  await expect(page.locator(".note").filter({ hasText: "gibt es hier nicht" })).toHaveCount(0, {
    timeout: 15_000,
  });
  await expect(study).toHaveValue(/# mine$/);
});

test("a page of the list that went away leads to the last one", async ({ page, desk }) => {
  await answered(page, desk);
  await page.goto(`${desk.url}/streets?from=100`);
  await expect(page.locator("#order tbody tr")).toHaveCount(2);
  await expect(page).toHaveURL(`${desk.url}/streets`);
});

test("a study's text is changed where it stands, and a decision nobody has seen is left alone", () => {
  const study = 'accept = 0.1\r\n\r\n[decision]\r\nfix = "A"\r\nyear = 2030\r\n\r\n# below\r\n';
  const next = { fix: "B", year: 2031, reason: "r", by: "b", date: "2026-12" };
  expect(writeDecision(study, false, next)).toBeUndefined();
  const changed = writeDecision(study, true, next) ?? "";
  expect(changed).toContain('[decision]\r\nfix = "B"\r\nyear = 2031\r\n');
  expect(changed.replaceAll("\r\n", "")).not.toMatch(/[\r\n]/);
  expect(writeDecision(study, true)).toBe("accept = 0.1\r\n\r\n# below\r\n");
  expect(readAssumptions(study.replace("0.1", "1e-1"))).toBeUndefined();
  const asked =
    writeRequest("grid = 1\n", "X", { name: "X", node: 1, kw: 7.5, kind: "load", year: 2030 }) ?? "";
  expect(asked).toContain("kw = 7.5\n");
  expect(writeRequest(asked, "X")?.trimEnd()).toBe("grid = 1");
  expect(writeRequest(asked, "Y")).toBeUndefined();
});

test("what is not there says so, and a study put in later appears", async ({ page, desk }) => {
  await page.goto(`${desk.url}/somewhere`);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Diese Seite gibt es nicht.");
  await page.goto(`${desk.url}/street/later.toml`);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Diese Straße gibt es hier nicht.");
  await expect(page.getByText("Keine Studie im Ordner hat diesen Namen.")).toBeVisible();
  writeFileSync(join(desk.at, "later.toml"), 'name = "Später"\ngrid = "street.json"\nlike = "study.toml"\n');
  await expect(page.getByRole("heading", { level: 1 })).toContainText("Die Straße hält", { timeout: 30_000 });
});

test("the gallery shows every part in every state, without a violation, and asks the service nothing", async ({
  page,
  desk,
}) => {
  const asked: string[] = [];
  page.on("request", (request) => {
    if (request.url().includes("/api/")) asked.push(request.url());
  });
  for (const theme of ["light", "dark"] as const)
    for (const contrast of ["no-preference", "more"] as const)
      for (const width of [360, 1280]) {
        await page.emulateMedia({ contrast });
        await page.setViewportSize({ width, height: 900 });
        await page.goto(`${desk.url}/?gallery&theme=${theme}`);
        await expect(page.locator("html")).toHaveAttribute("data-theme", theme);
        await expect(page.getByRole("heading", { name: "Galerie des Desks" })).toBeVisible();
        // The skeleton shows after its pause.
        await expect(page.locator(".animate-later").first()).toHaveCSS("opacity", "1");
        const { violations } = await new AxeBuilder({ page }).analyze();
        expect(violations.map((v) => `${theme} ${contrast} ${width}: ${v.id}: ${v.nodes[0]?.html}`)).toEqual(
          [],
        );
        expect(
          await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
        ).toBeLessThanOrEqual(0);
      }
  // A theme chosen is part of the address.
  await page.getByLabel("Hell").check();
  await expect(page).toHaveURL(/\?gallery&theme=light$/);
  // What is sent from the gallery stays in the browser.
  await page.getByLabel("Warum diese?").fill("Galerie");
  await page.getByLabel("Wer hat entschieden?").fill("Netzplanung");
  await page.getByRole("button", { name: "Beschluss festhalten" }).click();
  await expect(page.getByRole("alert").filter({ hasText: "Nichts wurde gespeichert" })).toBeVisible();
  expect(asked).toEqual([]);
});
