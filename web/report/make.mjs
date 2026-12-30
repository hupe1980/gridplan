// Writes the reports the tests open: the demonstration, one without the grid, a four-wire one whose
// every name tries to be markup, the smallest and the largest study. Usage: node make.mjs <gridplan>
// They take the place of the old ones at the end, so a run beside this one never misses a file.
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";

const ready = new URL("reports", import.meta.url).pathname;
const folder = `${ready}.${process.pid}/`;
process.on("exit", () => rmSync(folder, { recursive: true, force: true }));
const gridplan = (...args) => execFileSync(process.argv[2], args, { cwd: folder, encoding: "utf8", maxBuffer: 1 << 30 });
mkdirSync(folder);
gridplan("demo", ".");
writeFileSync(`${folder}outcome.json`, gridplan("run", "study.toml", "--json"));
gridplan("report", "study.toml", "result.html", "--result-only");

const trap = "</script><img src=x onerror=document.title='broken'>{{data}}";
const study = readFileSync(`${folder}study.toml`, "utf8")
  .replace('name = "Musterstraße"', `name = "${trap}"`)
  .replace('name = "Kabel und Trafo"', `name = "${trap}"`)
  .replaceAll("erfunden, nur zur Vorführung", trap)
  .replace(/years = .*/, "years = [2026, 2045]")
  // Four-wire, so that its sources are names too.
  .replace("[homes]", `[cable]\nneutral = 1.0\nsource = "${trap}"\ndate = "2026-12"\n\n[earthing]\ncustomer_ohm = 10\nsource = "${trap}"\ndate = "2026-12"\n\n[homes]`);
writeFileSync(`${folder}trap.toml`, study);
gridplan("report", "trap.toml");

// One year, nothing to fix, as exported from another program: a transformer with an odd
// short-circuit voltage, cables without length and zero-sequence impedance, a solar system, a known heat pump.
const whole = readFileSync(`${folder}study.toml`, "utf8");
const grid = readFileSync(`${folder}street.json`, "utf8");
const odd = JSON.parse(grid);
odd.transformers[0].uk = 0.1;
for (const { sequence } of odd.lines) delete sequence.r0_ohm, delete sequence.x0_ohm;
for (const line of odd.lines) delete line.length_m;
odd.generators = [{ id: 9001, node: 110, p_w: 8000 }];
writeFileSync(`${folder}odd.json`, JSON.stringify(odd));
writeFileSync(`${folder}small.toml`, whole.split("[[fix]]")[0].replace("street.json", "odd.json").replace(/years = .*/, "years = [2026]")
  .replace("[homes]", '[cable]\nneutral = 1.0\nsource = "Kabelregister"\ndate = "2026-11"\n\n[homes]\nknown.heat_pump = [2101]'));
gridplan("report", "small.toml");

const decision = (fix, year, reason) => `\n[decision]\nfix = "${fix}"\nyear = ${year}\nreason = "${reason}"\nby = "Netzplanung"\ndate = "2026-12"\n`;

// Twelve years, eight fixes and a decision.
const fixes = [118, 119, 120, 121].map((node) => `[[fix]]\nname = "Zweites Kabel bis Haus ${node - 100}"\nsecond_cable_to = ${node}\n`);
const years = Array.from({ length: 12 }, (_, i) => 2026 + i);
writeFileSync(`${folder}large.toml`, `${whole.replace(/years = .*/, `years = [${years}]`)}\n${fixes.join("\n")}${decision("Regelbarer Trafo", 2034, "Der Trafo wird ohnehin erneuert")}`);
gridplan("report", "large.toml");

// Two years, a fix that does nothing here and was decided all the same, and one by a rule.
const idle = decision("Trafo zwei Größen", 2030, "Aus Versehen");
writeFileSync(`${folder}idle.toml`, `${whole.split("[[fix]]")[0].replace(/years = .*/, "years = [2026, 2035]")}[[fix]]\nname = "Trafo zwei Größen"\ntransformer_steps = 2\n\n[[fix]]\nname = "Zweites Kabel"\nsecond_cable = 0.65\n${idle}`);
gridplan("report", "idle.toml");

// Phases turned once in the first year that breaks, peak shaving, and two connection requests.
const asked = (name, kw, year) => `\n[[request]]\nname = "${name}"\nnode = 124\n${kw}kind = "load"\nyear = ${year}\n`;
writeFileSync(`${folder}asked.toml`, `${whole.split("[[fix]]")[0].replace(/years = .*/, "years = [2026, 2035]")}[peak_shaving]\nsolar = 0.7\nsource = "VDE FNN"\ndate = "2017-02"\n
[[fix]]\nname = "Phasen tauschen"\nbalance_phases = true\n\n[[fix]]\nname = "Kabel und Trafo"\nsecond_cable = 0.65\ntransformer_steps = 1\n${asked("Ladepunkt", "kw = 40\n", 2035)}${asked("Reserve", "", 2026)}`);
writeFileSync(`${folder}asked.json`, gridplan("run", "asked.toml", "--json"));
gridplan("report", "asked.toml");

// An area: the demonstration in shorter and longer, smaller and larger, one refused, one
// whose names try to be markup or a formula.
const area = `${folder}Musterstadt/`;
mkdirSync(area);
const streets = { Ahornweg: [0.45, 1.5, 1.5], Birkenallee: [1.35, 1], Dorfstraße: [1.7, 0.63], Eichenhain: [0.6, 1.5, 1.5], Fliederweg: [0.55, 1.5], Gartenstraße: [1, 1], Hauptstraße: [0.7, 0.63], Kirchweg: [1.15, 1], Lindenplatz: [0.5, 0.63], Mühlgasse: [0.9, 1], Schulstraße: [0.75, 1], Wiesengrund: [1.5, 1] };
// One comes too late, one is a bridge, and of one nobody knows how long the cable gets.
const decided = {
  Dorfstraße: decision("Kabel und Trafo", 2028, "Die Straße wird 2028 ohnehin aufgegraben"),
  Birkenallee: decision("Steuerung nach § 14a", 2027, "Überbrückt, bis die Tiefbaufirma frei ist"),
  Kirchweg: decision("Zweites Kabel", 2029, "Der Trafo ist erst fünf Jahre alt"),
};
for (const [name, [length, size, section = 1]] of Object.entries(streets)) {
  const street = JSON.parse(grid);
  for (const { sequence } of street.lines) for (const key of Object.keys(sequence)) sequence[key] *= length;
  for (const line of street.lines) line.i_rated_a *= section, line.length_m *= length;
  street.transformers[0].sn_va *= size;
  if (name === "Kirchweg") for (const line of street.lines) delete line.length_m;
  writeFileSync(`${area}${name}.json`, JSON.stringify(street));
  writeFileSync(`${area}${name}.toml`, whole.replace('name = "Musterstraße"', `name = "${name}"`).replace("street.json", `${name}.json`) + (decided[name] ?? ""));
}
writeFileSync(`${area}Zechenweg.toml`, whole.replace("street.json", "Zechenweg.json"));
gridplan("area", "Musterstadt", "--reports");

const traps = `${folder}traps/`;
mkdirSync(traps);
writeFileSync(`${traps}street.json`, grid);
writeFileSync(`${traps}javascript:alert(1)#.toml`, study.replace(/years = .*/, "years = [2045]").replace(trap, "=1<img src=x onerror=document.title='x'>"));
gridplan("area", "traps", "--reports");

rmSync(ready, { recursive: true, force: true });
renameSync(folder, ready);
