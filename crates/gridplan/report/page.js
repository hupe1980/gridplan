// The report: shows the stored outcome and, when an assumption changes, asks the module for a
// new one. `common.js` stands before it.
const SHOWN = 100;

let file, module, years, stored;
/** What is shown: a study, what each fix comes to, and for the street without and with each fix
 *  its findings. */
let view;
const chosen = { row: 0, year: 0, future: /** @type {number | null} */ (null) };

function remember(data) {
  file = data;
  years = file.outcome.study.years;
  stored = {
    study: file.outcome.study,
    cheapest: file.outcome.cheapest,
    laid: file.outcome.fixes.map(({ fix, left_out, work, price, missing }) =>
      ({ left_out, work, price, missing, cables: fix.second_cable === undefined ? [] : work.cable_to })),
    runs: [file.outcome, ...file.outcome.fixes].map(({ findings, verdict }) => ({ all: findings, findings, verdict, done: true })),
  };
  view = stored;
  const first = years.indexOf(file.outcome.verdict.first_break?.year);
  chosen.year = first < 0 ? years.length - 1 : first;
}

const fixes = () => view.study.fix ?? [];
const rowName = (row) => (row ? fixes()[row - 1].name : "Ohne Maßnahme");
/** What a fix builds and costs, or why it does nothing here; null until that is known. */
const laid = (row) => view.laid[row - 1];
/** The rows with futures of their own. */
const live = () => view.runs.map((_, row) => row).filter((row) => !row || !laid(row)?.left_out);
const finding = (row, year, future) => view.runs[row].findings[(future - 1) * years.length + year];
const drawn = (run) => run.findings.length / years.length;
const branchOf = (id) => branch(id, file.outcome.transformers.includes(id));

const brokenAt = (limit, element) => breakAt(limit, element, file.outcome.transformers.includes(element));

function when(at) {
  return at.season === "winter" ? `am kalten Tag ${at.day} um ${clock(at.minute)} Uhr` : `am Sommertag um ${clock(at.minute)} Uhr`;
}

// ---------------------------------------------------------------- the answer in words

const CLOSE = "Das ist knapp: Andere Ziehungen könnten es anders sehen.";

function answer() {
  const { verdict } = view.runs[0];
  const last = years[years.length - 1];
  const holds = verdict.until === null ? `Die Straße hält schon ${years[0]} nicht.`
    : verdict.until === last ? `Die Straße hält bis ${last}, ohne Maßnahme.`
    : `Die Straße hält bis ${verdict.until}.`;
  const sentences = [holds];
  if (verdict.until !== last && fixes().length) {
    const cheapest = fixes().findIndex((fix) => fix.name === view.cheapest) + 1;
    sentences.push(cheapest
      ? `Am günstigsten hält sie bis ${last} mit „${view.cheapest}“: ${euro(laid(cheapest).price.eur)}.`
      : `Keine Maßnahme mit bekannten Kosten hält sicher bis ${last}.`);
  }
  const because = [];
  const first = verdict.first_break;
  if (first) {
    const count = verdict.years.find((year) => year.year === first.year);
    because.push(`${first.year} reißt in ${count.broken} von ${number(count.futures)} Zukünften eine Grenze, zugelassen sind ${short(view.study.accept)}.`);
    const season = { winter: " an einem kalten Tag", summer: " an einem klaren Sommertag" }[first.season] ?? "";
    const time = first.minute === null ? "" : ` gegen ${clock(first.minute)} Uhr`;
    because.push(`Zuerst: ${brokenAt(first.limit, first.element)},${season}${time}.`.replace(",.", "."));
  }
  if (!verdict.settled) because.push(CLOSE);
  return [sentences.join(" "), because.join(" ")];
}

/** What was decided, held against the futures that are shown. */
function decision() {
  const { decision: made } = view.study;
  $("decided").hidden = !made;
  if (!made) return;
  const row = fixes().findIndex((fix) => fix.name === made.fix) + 1;
  const { until } = view.runs[row].verdict;
  const broken = view.runs[0].verdict.first_break?.year ?? null;
  const left = lacks({ left_out: laid(row).left_out, until, ends: until !== years[years.length - 1], late: broken !== null && broken < made.year ? broken : null,
    bridge: fixes().some((fix) => fix.name === made.fix && fix.limit_14a) });
  $("decided").replaceChildren(el("span", {}, el("b", {}, "Beschlossen: "), `„${made.fix}“, ab ${made.year} in Betrieb. ${[made.reason.replace(/[.\s]*$/, "."), ...left].join(" ")}`),
    el("small", {}, `${made.by}, ${month(made.date)}`));
}

function cost(row) {
  const { price, missing, work } = laid(row);
  if (price) return euro(price.eur);
  if (missing) return missing.de;
  return work.cable || work.transformer_kva !== null ? "keine Kosten genannt" : "baut nichts";
}

// ---------------------------------------------------------------- the comparison

const STATE = { holds: "hält", breaks: "reißt", open: "knapp" };

function cell(row, y) {
  const run = view.runs[row];
  const count = run.verdict?.years[y];
  const empty = !count || !count.futures;
  const svg = el("svg", { viewBox: "0 0 160 41", "aria-hidden": "true" });
  for (let future = 1; !empty && future <= Math.min(SHOWN, drawn(run)); future += 1) {
    const [cx, cy] = [4 + ((future - 1) % 20) * 8, 4.5 + Math.floor((future - 1) / 20) * 8];
    const broken = finding(row, y, future).broken.length > 0;
    svg.append(el("circle", { cx, cy, r: broken ? 2.6 : 3.3, class: broken ? "bad" : "ok" }));
    if (future === chosen.future) svg.append(el("circle", { cx, cy, r: 5, class: "mark" }));
  }
  const pressed = row === chosen.row && y === chosen.year;
  const words = empty ? ["…"] : [el("b", {}, String(count.broken)), ` von ${number(count.futures)} `, el("i", {}, STATE[count.state])];
  const button = el("button", { type: "button", "data-row": row, "data-year": y, "aria-pressed": String(pressed), tabindex: pressed ? 0 : -1 },
    el("span", { class: "unseen" }, `${rowName(row)}, `), el("span", { class: "year" }, `${years[y]} `), svg, el("span", {}, ...words));
  return el("td", { role: "gridcell" }, button);
}

function compare() {
  const focused = $("compare").contains(document.activeElement);
  const head = el("tr", { role: "row" }, el("td", { role: "gridcell" }),
    ...years.map((year) => el("th", { role: "columnheader", scope: "col" }, String(year))),
    el("th", { role: "columnheader", scope: "col" }, "hält bis"));
  const rows = view.runs.map((run, row) => {
    const fix = row ? fixes()[row - 1] : null;
    const name = el("th", { role: "rowheader", scope: "row" }, rowName(row));
    const idle = fix && laid(row)?.left_out;
    if (fix) {
      if (!laid(row)) name.append(el("small", {}, "…"));
      else if (!idle) name.append(el("small", {}, measures(fix, laid(row).work)), el("small", {}, cost(row)));
      if (view.study.decision?.fix === fix.name) name.append(el("span", { class: "tag" }, `beschlossen, ab ${view.study.decision.year}`));
      if (fix.limit_14a) name.append(el("span", { class: "tag" }, "Brücke: Die Ausbaupflicht bleibt"));
      if (view.cheapest === fix.name) name.append(el("span", { class: "tag" }, `am günstigsten bis ${years[years.length - 1]}`));
    }
    if (idle) {
      return el("tr", { role: "row" }, name, el("td", { role: "gridcell", class: "idle", colspan: years.length + 1 }, el("b", {}, "Bewirkt hier nichts. "), idle.de));
    }
    const until = el("td", { role: "gridcell", class: "until" }, run.done ? String(run.verdict.until ?? `nicht bis ${years[0]}`) : "…");
    if (run.done && !run.verdict.settled) until.append(el("small", {}, " knapp"));
    return el("tr", { role: "row" }, name, ...years.map((_, y) => cell(row, y)), until);
  });
  $("compare").replaceChildren(el("thead", { role: "rowgroup" }, head), el("tbody", { role: "rowgroup" }, ...rows));
  $("compare").style.setProperty("--years", years.length);
  if (focused) $("compare").querySelector("[aria-pressed=true]")?.focus({ preventScroll: true });
}

// ---------------------------------------------------------------- why: every future against the limits

/** Round numbers between two values. */
function ticks(from, to) {
  const step = [0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1, 2, 5, 10, 20, 50, 100, 200, 500].find((s) => (to - from) / s <= 5) ?? 1000;
  const list = [];
  for (let n = Math.ceil(from / step - 1e-9); n * step <= to + 1e-9; n += 1) list.push(n * step || 0);
  return list;
}

/** One dot per future over the value it reaches, stacked where several meet. */
function dots(box, title, sub, key, limit, worse) {
  const run = view.runs[chosen.row];
  const card = el("div", { class: "plot" }, el("h3", {}, title), el("p", {}, sub));
  box.append(card);
  const futures = [];
  for (let future = 1; future <= Math.min(SHOWN, drawn(run)); future += 1) {
    const reading = finding(chosen.row, chosen.year, future)[key];
    if (reading) futures.push({ future, ...reading });
  }
  if (!futures.length) return card.append(el("p", {}, "Noch kein Wert."));
  const width = Math.max(240, card.clientWidth - 34);
  const [height, pad, size] = [150, 14, 7.4];
  const values = [...futures.map((f) => f.value), limit];
  const margin = Math.max(0.01, (Math.max(...values) - Math.min(...values)) * 0.06);
  const [from, to] = [Math.min(...values) - margin, Math.max(...values) + margin];
  const x = (value) => pad + ((value - from) / (to - from)) * (width - 2 * pad);
  const stacks = new Map();
  for (const f of futures) {
    // A future beyond the limit never shares a stack with one within it.
    const beyond = worse(f.value);
    const column = Math.floor((x(f.value) - x(limit)) / size);
    if (!stacks.has(column)) stacks.set(column, []);
    stacks.get(column).push({ ...f, beyond });
  }
  const highest = Math.max(...[...stacks.values()].map((s) => s.length));
  const rise = Math.min(size, (height - 12) / highest);
  const svg = el("svg", { width, height: height + 24, role: "img", "aria-label": `${title}: ${futures.filter((f) => worse(f.value)).length} von ${futures.length} gezeigten Zukünften jenseits der Grenze von ${percent(limit)}` });
  for (const at of ticks(from, to)) {
    svg.append(el("line", { class: "axis", x1: x(at), x2: x(at), y1: height, y2: height + 4 }));
    if (Math.abs(x(at) - x(limit)) > 30) svg.append(el("text", { x: x(at), y: height + 18, "text-anchor": "middle" }, percent(at)));
  }
  svg.append(el("line", { class: "axis", x1: 0, x2: width, y1: height, y2: height }),
    el("line", { class: "limit", x1: x(limit), x2: x(limit), y1: 0, y2: height + 4 }),
    el("text", { class: "strong", x: x(limit), y: height + 18, "text-anchor": "middle" }, percent(limit)));
  for (const [column, stack] of stacks) {
    stack.sort((a, b) => a.future - b.future).forEach((f, level) => {
      const [cx, cy] = [x(limit) + (column + 0.5) * size, height - 4.5 - level * rise];
      const r = Math.min(3.3, Math.max(1.6, rise / 2 - 0.2));
      const tip = `Zukunft ${f.future}: ${percent(f.value, 1)}\n${key === "loading" ? branchOf(f.element) : `Knoten ${f.element}`}, ${when(f.at)}`;
      svg.append(el("circle", { cx, cy, r: f.beyond ? r - 0.5 : r, class: `dot ${f.beyond ? "bad" : "ok"}`, "data-future": f.future, "data-tip": tip }));
      if (f.future === chosen.future) svg.append(el("circle", { cx, cy, r: r + 2, class: "mark" }));
    });
  }
  card.append(svg);
}

function why() {
  const run = view.runs[chosen.row];
  const count = run.verdict?.years[chosen.year];
  $("why-title").textContent = `Warum? ${rowName(chosen.row)}, ${years[chosen.year]}`;
  $("plots").replaceChildren();
  if (!count?.futures) return void ($("why").textContent = "Wird gerechnet …");
  const [low, high] = count.range;
  let text = `In ${count.broken} von ${count.futures} Zukünften reißt eine Grenze. Dazu passt ein wahrer Anteil von ${percent(low)} bis ${percent(high)}; zugelassen sind ${short(view.study.accept)}.`;
  const lost = run.findings.filter((f) => f.year === years[chosen.year] && f.broken.includes("no_solution")).length;
  if (lost) text += ` In ${lost} davon kann das Netz die Last gar nicht tragen; sie haben nicht immer einen Wert.`;
  $("why").textContent = text;
  const { min, max } = view.study.voltage;
  const each = "Jeder Punkt ist der schlimmste Moment einer Zukunft.";
  dots($("plots"), "Tiefste Spannung", `Anteil der Nennspannung. ${each}`, "lowest", min, (v) => v < min - 1e-9);
  dots($("plots"), "Höchste Auslastung", `Anteil der Bemessung, Trafo oder Kabel. ${each}`, "loading", 1, (v) => v > 1 + 1e-9);
  dots($("plots"), "Höchste Spannung", `Anteil der Nennspannung. ${each}`, "highest", max, (v) => v > max + 1e-9);
}

// ---------------------------------------------------------------- one future

const READING = { low_voltage: "lowest", high_voltage: "highest", overload: "loading" };

function story() {
  if (document.activeElement !== $("future")) $("future").value = chosen.future ?? "";
  const run = view.runs[chosen.row];
  const f = chosen.future && chosen.future <= drawn(run) ? finding(chosen.row, chosen.year, chosen.future) : null;
  $("future-title").textContent = chosen.future ? `Zukunft ${chosen.future}` : "Eine Zukunft öffnen";
  $("street").hidden = true;
  if (!chosen.future) return;
  if (!f) return void ($("story").textContent = "Wird gerechnet …");
  const parts = [`${years[chosen.year]}, ${chosen.row ? `mit „${rowName(chosen.row)}“` : "ohne Maßnahme"}: ${some(f.heat_pumps, "Wärmepumpe", "Wärmepumpen")}, ${some(f.cars, "E-Auto", "E-Autos")} und ${some(f.solar, "Solaranlage", "Solaranlagen")} in ${file.outcome.homes} Haushalten.`];
  if (f.lowest) parts.push(`Tiefste Spannung ${percent(f.lowest.value, 1)} an Knoten ${f.lowest.element}, ${when(f.lowest.at)}.`);
  if (f.loading) parts.push(`Höchste Auslastung ${percent(f.loading.value)}, ${branchOf(f.loading.element)}, ${when(f.loading.at)}.`);
  if (f.broken.includes("high_voltage")) parts.push(`Höchste Spannung ${percent(f.highest.value, 1)} an Knoten ${f.highest.element}, ${when(f.highest.at)}.`);
  parts.push(f.broken.length ? `Das hält nicht: ${f.broken.map((limit) => LIMITS[limit]).join(", ")}.` : "Das hält.");
  $("story").textContent = parts.join(" ");
  const worst = f.broken.map((limit) => READING[limit]).find(Boolean) ?? "lowest";
  if (module && f[worst]) street(f, worst);
}

let streetAsked = 0;
async function street(f, worst) {
  const ask = ++streetAsked;
  const fix = chosen.row ? chosen.row - 1 : null;
  const cables = chosen.row ? laid(chosen.row).cables : [];
  const profile = await request({ profile: { study: view.study, fix, cables, finding: f, at: f[worst].at } }, true).catch(() => null);
  if (ask !== streetAsked || !profile) return;
  drawStreet(profile, f, worst);
}

/** The voltage over the way from the substation, the way to the worst place strong. */
function drawStreet({ nodes, metres, lines }, f, worst) {
  const at = f[worst];
  const { min, max } = view.study.voltage;
  $("street-title").replaceChildren(`Spannung entlang der Straße, ${when(at.at)}`,
    el("small", {}, `Waagrecht: der Weg vom Trafo${metres ? "" : ", gemessen am Widerstand des Kabels (das Netz nennt nicht alle Längen)"}. Dünn: die übrigen Stränge.`));
  $("street").hidden = false;
  const box = $("street-plot");
  const width = Math.max(280, box.clientWidth);
  const [height, left, right] = [260, 46, 34];
  const of = new Map(nodes.map((node) => [node.node, node]));
  const all = nodes.flatMap((node) => node.voltage).filter((v) => v !== null);
  const limits = [min, max].filter((limit) => Math.min(...all) < limit + 0.04 && Math.max(...all) > limit - 0.04);
  const [low, high] = [Math.min(...all, ...limits) - 0.005, Math.max(...all, ...limits, 1) + 0.005];
  const far = Math.max(...nodes.map((node) => node.distance)) || 1;
  const x = (way) => left + (way / far) * (width - left - right);
  const y = (value) => 10 + ((high - value) / (high - low)) * (height - 40);
  const svg = el("svg", { width, height, role: "img", "aria-label": `Spannung der drei Phasen über dem Weg vom Trafo; tiefster Wert ${percent(Math.min(...all), 1)}, höchster ${percent(Math.max(...all), 1)}` });
  for (const value of ticks(low, high)) {
    svg.append(el("line", { class: "axis", x1: left, x2: width - right, y1: y(value), y2: y(value) }));
    if (!limits.some((limit) => Math.abs(y(limit) - y(value)) < 14)) svg.append(el("text", { x: left - 8, y: y(value) + 4, "text-anchor": "end" }, percent(value)));
  }
  const unit = metres ? 1 : 1000;
  for (const value of ticks(0, far * unit)) svg.append(el("text", { x: x(value / unit), y: height - 4, "text-anchor": "middle" }, `${number(value)} ${metres ? "m" : "mΩ"}`));
  for (const limit of limits) {
    svg.append(el("line", { class: "limit", x1: left, x2: width - right, y1: y(limit), y2: y(limit) }),
      el("text", { class: "strong", x: left - 8, y: y(limit) + 4, "text-anchor": "end" }, percent(limit)));
  }
  for (const [from, to] of lines) {
    const [a, b] = [of.get(from), of.get(to)];
    if (!a || !b) continue;
    for (let phase = 0; phase < 3; phase += 1) {
      if (a.voltage[phase] !== null && b.voltage[phase] !== null) svg.append(el("line", { class: "faint", x1: x(a.distance), x2: x(b.distance), y1: y(a.voltage[phase]), y2: y(b.voltage[phase]) }));
    }
  }
  // An overloaded branch has no node of its own: the lowest voltage marks the way then.
  const way = [];
  for (let node = of.get(worst === "loading" ? f.lowest.element : at.element); node; node = of.get(node.before)) way.push(node);
  const end = way[0];
  const labels = [0, 1, 2].filter((phase) => end.voltage[phase] !== null).map((phase) => ({ phase, y: y(end.voltage[phase]) })).sort((a, b) => a.y - b.y);
  labels.forEach((label, i) => { if (i) label.y = Math.max(label.y, labels[i - 1].y + 13); });
  for (const { phase, y: labelY } of labels) {
    const points = way.filter((node) => node.voltage[phase] !== null).map((node) => `${x(node.distance).toFixed(1)},${y(node.voltage[phase]).toFixed(1)}`);
    const beyond = end.voltage[phase] < min || end.voltage[phase] > max;
    svg.append(el("polyline", { class: `way${beyond ? " low" : ""}`, points: points.join(" "), "stroke-dasharray": ["none", "7 4", "2 3"][phase] }),
      el("text", { class: "strong", x: x(end.distance) + 6, y: labelY + 4 }, `L${phase + 1}`));
  }
  for (const node of nodes) {
    const tip = [`Knoten ${node.node}`, ...node.voltage.map((v, i) => (v === null ? null : `L${i + 1} ${percent(v, 1)}`)).filter(Boolean)].join("\n");
    const values = node.voltage.filter((v) => v !== null);
    svg.append(el("circle", { class: "hit", cx: x(node.distance), cy: y(Math.min(...values)), r: 9, "data-tip": tip }));
  }
  box.replaceChildren(svg);
}

// ---------------------------------------------------------------- calculating in this page

const pool = { workers: /** @type {any[]} */ ([]), queue: /** @type {any[]} */ ([]), looks: /** @type {Promise<number[]> | null} */ (null) };

function start() {
  if (pool.looks) return pool.looks;
  const url = URL.createObjectURL(new Blob([$("worker").textContent], { type: "text/javascript" }));
  const first = { open: { grid: file.grid, study: file.outcome.study } };
  const count = Math.max(1, Math.min(16, (navigator.hardwareConcurrency || 2) - 1));
  const opened = Array.from({ length: count }, () => {
    const worker = { thread: new Worker(url), job: /** @type {any} */ (null) };
    pool.workers.push(worker);
    worker.thread.onmessage = ({ data }) => {
      const { job } = worker;
      worker.job = null;
      if (data.problems) job.fail(new Error(data.problems.map((p) => `${p.place.de}: ${p.message.de}`).join("\n")));
      else job.done(data.ok);
      next();
    };
    worker.thread.onerror = (event) => { worker.job?.fail(new Error(event.message || "Der Rechenkern startet nicht.")); };
    return new Promise((done, fail) => {
      worker.job = { done, fail };
      worker.thread.postMessage({ bytes: module, request: first });
    });
  });
  pool.looks = Promise.all(opened).then(([looks]) => looks);
  return pool.looks;
}

function next() {
  for (const worker of pool.workers) {
    if (worker.job || !pool.queue.length) continue;
    worker.job = pool.queue.shift();
    worker.thread.postMessage({ request: worker.job.request });
  }
}

/** Asks the module; `first` goes before everything that waits. */
async function request(what, first = false) {
  await start();
  return new Promise((done, fail) => {
    const job = { request: what, done, fail };
    if (first) pool.queue.unshift(job);
    else pool.queue.push(job);
    next();
  });
}

/** Draws futures for one row until its verdict is settled, as the program does. */
async function settle(now, row, looks) {
  const run = now.runs[row];
  const fix = row ? row - 1 : null;
  const cables = row ? now.laid[fix].cables : [];
  for (const look of looks) {
    const have = run.all.length / years.length;
    const parts = [];
    for (let from = have + 1; from <= look; from += 10) {
      parts.push(request({ futures: { study: now.study, fix, cables, from, to: Math.min(look, from + 9) } }));
    }
    const found = (await Promise.all(parts)).flat();
    if (now !== view) return;
    run.all = run.all.concat(found);
    run.findings = run.all.slice(0, look * years.length);
    const verdict = await request({ verdict: { study: now.study, findings: run.findings } }, true);
    if (now !== view) return;
    run.verdict = verdict;
    run.done = verdict.settled || look === looks[looks.length - 1];
    soon();
    if (run.done) return;
  }
}

/** Finds out what a fix comes to in the changed study, then judges it. One that does nothing here
 *  needs no futures. `before` is what it came to last, if its futures can be kept. */
async function lay(now, index, looks, before) {
  const laid = await request({ lay: { study: now.study, fix: index } }, true);
  if (now !== view) return;
  now.laid[index] = laid;
  const run = now.runs[index + 1];
  if (laid.left_out) Object.assign(run, { all: [], done: true });
  else if (before && JSON.stringify(before.cables) !== JSON.stringify(laid.cables)) run.all = [];
  if (!live().includes(chosen.row)) chosen.row = 0;
  soon();
  if (!laid.left_out) await settle(now, index + 1, looks);
}

/** Answers a changed study. A cell without a result is empty; an old one is never shown. */
async function calculate(study) {
  pool.queue.length = 0;
  if (JSON.stringify(study) === JSON.stringify(stored.study)) {
    view = stored;
    return draw();
  }
  const same = JSON.stringify([study.growth, study.seed]) === JSON.stringify([view.study.growth, view.study.seed]);
  const before = view;
  const runs = before.runs.map(({ all }) => ({ all: same ? all : [], findings: [], verdict: null, done: false }));
  const now = { study, runs, laid: before.laid.map(() => null), cheapest: null };
  view = now;
  draw();
  try {
    const looks = await start();
    await Promise.all([settle(now, 0, looks), ...before.laid.map((laid, index) => lay(now, index, looks, laid))]);
    if (now !== view) return;
    now.laid.forEach((laid, index) => { if (laid.left_out) runs[index + 1].verdict = runs[0].verdict; });
    const [without, ...others] = runs.map((run) => run.verdict);
    now.cheapest = await request({ cheapest: { study, without, fixes: others.map((verdict, index) => [verdict, now.laid[index].price?.eur ?? null]) } });
    if (now === view) draw();
  } catch (error) {
    if (now === view) $("status").textContent = `Das ließ sich nicht rechnen: ${error instanceof Error ? error.message : error}`;
  }
}

// ---------------------------------------------------------------- what can be changed

const asked = { accept: 0, seed: 0, shares: /** @type {Record<string, number>} */ ({}) };
let waiting = 0;

/** A growth that ends at another share: its start stays, the rise is stretched or shortened. */
function stretched(growth, share) {
  const all = points(growth);
  const [first, last] = [all[0][1], all[all.length - 1][1]];
  if (share === last) return growth;
  const to = Number(all[all.length - 1][0]);
  const rise = last - first;
  const moved = rise > 0 ? all.map(([year, at]) => [year, first + ((at - first) * (share - first)) / rise])
    : [[all[0][0], first], [String(all.length > 1 ? to : Math.max(to + 1, years[years.length - 1])), share]];
  return { ...growth, share: Object.fromEntries(moved.map(([year, at]) => [year, Math.round(Number(at) * 1e4) / 1e4])) };
}

function wanted() {
  const growth = Object.fromEntries(DEVICES.map(([key]) => [key, stretched(stored.study.growth[key], asked.shares[key])]));
  return { ...stored.study, accept: asked.accept, seed: asked.seed, growth };
}

function ask() {
  clearTimeout(waiting);
  waiting = setTimeout(() => calculate(wanted()), 200);
}

function slider(id, name, [min, max, step], value, say, set) {
  const output = el("output", { for: id }, say(value));
  const input = el("input", { id, type: "range", min, max, step });
  input.value = String(value * 100);
  input.setAttribute("aria-valuetext", say(value));
  input.addEventListener("input", () => {
    const now = Number(input.value) / 100;
    // The stated share need not lie on a step of the slider.
    set(Math.abs(now - value) < step / 200 ? value : now);
    output.textContent = say(now);
    input.setAttribute("aria-valuetext", say(now));
    ask();
  });
  return el("div", {}, el("label", { for: id }, name, output), input);
}

function controls() {
  const { study } = stored;
  Object.assign(asked, { accept: study.accept, seed: study.seed });
  const list = DEVICES.map(([key, name]) => {
    const all = points(study.growth[key]);
    const [year, share] = all[all.length - 1];
    asked.shares[key] = share;
    return slider(`share-${key}`, `${name} ${year}`, [Math.ceil(all[0][1] * 100), 100, 1], share, percent, (v) => { asked.shares[key] = v; });
  });
  list.push(slider("accept", "Zukünfte, die reißen dürfen", [1, 50, 1], study.accept, short, (v) => { asked.accept = v; }));
  const dice = el("button", { type: "button", id: "dice" }, "Andere Zukünfte ziehen");
  dice.addEventListener("click", () => { asked.seed += 1; ask(); });
  $("controls").replaceChildren(...list, el("div", {}, dice));
}

function changes() {
  const now = view.study;
  const list = [];
  for (const [key, name] of DEVICES) {
    const [before, after] = [stored.study, now].map((study) => points(study.growth[key]).pop());
    if (JSON.stringify(stored.study.growth[key]) !== JSON.stringify(now.growth[key])) list.push(`${name} ${after[0]} ${percent(after[1])} statt ${percent(before[1])}`);
  }
  if (now.accept !== stored.study.accept) list.push(`Risiko ${short(now.accept)} statt ${short(stored.study.accept)}`);
  if (now.seed !== stored.study.seed) list.push(`andere Ziehungen (Startwert ${now.seed})`);
  $("changed").hidden = $("file-lines").hidden = !list.length;
  $("changes").textContent = `${list.join(", ")}. So steht es nicht in der Datei.`;
  const lines = [`accept = ${now.accept}`, `seed = ${now.seed}`];
  for (const [key] of DEVICES) lines.push("", `[growth.${key}]`, `share = { ${points(now.growth[key]).map(([year, share]) => `${year} = ${Number.isInteger(share) ? share.toFixed(1) : share}`).join(", ")} }`);
  $("toml").textContent = lines.join("\n");
}

// ---------------------------------------------------------------- what this rests on

function rests() {
  const { study, hints, assumptions, not_judged: unrated, versions, filled, roofs } = file.outcome;
  const known = study.homes.known;
  const there = [
    [known.heat_pump.length, "Wärmepumpe", "Wärmepumpen", "Studie"],
    [known.car.length, "E-Auto", "E-Autos", "Studie"],
    [known.solar.length, "Solaranlage", "Solaranlagen", "Studie"],
    [roofs, "Solaranlage", "Solaranlagen", "Netzdatei"],
  ].filter(([count]) => count > 0).map(([count, one, many, from]) => [`Heute schon da: ${some(Number(count), String(one), String(many))}.`, `aus der ${from}`]);
  const neutral = study.cable && filled.length ? [[`${filled.length} Kabel ohne Nullimpedanz in der Netzdatei: Der Neutralleiter hat das ${number(study.cable.neutral, 2)}-fache des Außenleiterquerschnitts.`, `${study.cable.source}, Stand ${month(study.cable.date)}`]] : [];
  const costs = file.outcome.fixes.filter(({ price }) => price).map(({ fix, work, price }) => {
    const [from, rates] = [price.own ? fix.cost : study.prices, study.prices];
    const sums = price.own ? [] : [
      price.cable_eur !== null && `${number(work.cable_m)} m Kabel zu je ${euro(rates.cable_m)}`,
      price.transformer_eur !== null && `Trafo ${number(work.transformer_kva)} kVA ${euro(price.transformer_eur - (work.regulated ? rates.regulated : 0))}`,
      work.regulated && `Regelung ${euro(rates.regulated)}`,
    ].filter(Boolean);
    return [`${fix.name}: ${euro(price.eur)}${sums.length ? ` aus ${sums.join(", ")}` : ""}.`, `${from.source}, Stand ${month(from.date)}`];
  });
  const parts = [el("h3", {}, "Aus der Studie"), list([...there, ...growthOf(study), ...neutral, ...costs,
    limitsOf(study)]),
    el("h3", {}, "Aus dem Rechenmodell"), list(assumptions.map(({ text, source }) => [text.de, source.de])),
    el("h3", {}, "Gerechnet"),
    el("p", {}, `Jedes Urteil kommt aus vollen dreiphasigen Lastflüssen der Momente, die das Netz am stärksten belasten. Gezogen wird, bis das Urteil feststeht, höchstens 1.000 Zukünfte; „knapp“ heißt, dass es dann noch offen ist. Startwert ${study.seed}, gridplan ${versions.gridplan}, gridflow ${versions.gridflow}. Dieselbe Studie gibt überall dieselben Zahlen.`)];
  if (unrated.length) parts.push(el("p", {}, `Nicht beurteilt, weil das Netz keine Bemessung nennt: Kabel ${unrated.slice(0, 10).join(", ")}${unrated.length > 10 ? ` und ${unrated.length - 10} weitere` : ""}.`));
  if (hints.length) parts.unshift(el("h3", {}, "Auffällig im Netz"), el("p", {}, "Das kann stimmen. Sieh nach, bevor du dich auf die Antwort verlässt."), list(hints.map(({ text, elements }) => [text.de, elements.length ? `Nummern: ${elements.slice(0, 10).join(", ")}${elements.length > 10 ? ` und ${elements.length - 10} weitere` : ""}` : ""])));
  $("rests").replaceChildren(...parts);
}

function numbers() {
  const head = ["", "Jahr", "Grenze reißt", "von", "passender Anteil (95 %)", "Urteil"];
  const rows = live().flatMap((row) => (view.runs[row].verdict?.years ?? []).map((year) => el("tr", {},
    el("th", { scope: "row" }, rowName(row)),
    ...[year.year, year.broken, year.futures, `${percent(year.range[0])} bis ${percent(year.range[1])}`, STATE[year.state]].map((text) => el("td", {}, String(text))))));
  $("all-numbers").replaceChildren(el("table", {}, el("thead", {}, el("tr", {}, ...head.map((text) => (text ? el("th", { scope: "col" }, text) : el("td"))))), el("tbody", {}, ...rows)));
}

// ---------------------------------------------------------------- drawing and choosing

let frame = 0;
const soon = () => { if (!frame) frame = requestAnimationFrame(draw); };

function draw() {
  cancelAnimationFrame(frame);
  frame = 0;
  const busy = view.runs.filter((run) => !run.done).length;
  const [title, because] = busy ? ["Wird neu gerechnet …", ""] : answer();
  if ($("answer").textContent !== title) $("answer").textContent = title;
  $("because").textContent = because;
  if (busy) $("decided").hidden = true;
  else decision();
  $("status").textContent = busy ? `Rechnet in diesem Browser: ${view.runs.length - busy} von ${view.runs.length} Zeilen stehen.` : "";
  compare();
  why();
  story();
  changes();
  numbers();
}

function choose(change, focus = false) {
  Object.assign(chosen, change);
  draw();
  if (focus) $("compare").querySelector("[aria-pressed=true]")?.focus();
}

function listen() {
  document.addEventListener("click", (event) => {
    const target = /** @type {Element} */ (event.target);
    const button = /** @type {any} */ (target.closest("#compare button"));
    if (button) {
      const change = { row: Number(button.dataset.row), year: Number(button.dataset.year) };
      const svg = button.querySelector("svg").getBoundingClientRect();
      const [column, line] = [Math.floor(((event.clientX - svg.left) / svg.width) * 20), Math.floor(((event.clientY - svg.top) / svg.height) * 5)];
      // Only a pointer on a dot names a future; the keyboard has the field below.
      const onDot = event.detail > 0 && column >= 0 && column < 20 && line >= 0 && line < 5;
      return choose(onDot ? { ...change, future: line * 20 + column + 1 } : change, true);
    }
    const dot = /** @type {any} */ (target.closest("[data-future]"));
    if (dot) choose({ future: Number(dot.dataset.future) });
  });
  $("compare").addEventListener("keydown", (event) => {
    const step = { ArrowLeft: [0, -1], ArrowRight: [0, 1], ArrowUp: [-1, 0], ArrowDown: [1, 0], Home: [0, -99], End: [0, 99] }[event.key];
    if (!step) return;
    event.preventDefault();
    const within = (value, count) => Math.max(0, Math.min(count - 1, value));
    const rows = live();
    choose({ row: rows[within(rows.indexOf(chosen.row) + step[0], rows.length)], year: within(chosen.year + step[1], years.length) }, true);
  });
  $("future").addEventListener("input", () => {
    const future = Math.round(Number($("future").value));
    choose({ future: future >= 1 && future <= SHOWN ? future : null });
  });
  $("worst").addEventListener("click", () => {
    const run = view.runs[chosen.row];
    const { min } = view.study.voltage;
    // How far a future is beyond, or how near to, the limits.
    const strain = (f) => (f.lowest ? Math.max((1 - f.lowest.value) / (1 - min), f.loading?.value ?? 0, (f.highest.value - 1) / (view.study.voltage.max - 1)) : Infinity);
    const shown = run.findings.slice(0, SHOWN * years.length).filter((f) => f.year === years[chosen.year]);
    if (shown.length) choose({ future: shown.reduce((a, b) => (strain(b) > strain(a) ? b : a)).future });
  });
  $("reset").addEventListener("click", () => {
    clearTimeout(waiting);
    controls();
    calculate(stored.study);
    $("answer").focus();
  });
  document.addEventListener("pointermove", (event) => {
    const tip = /** @type {any} */ (event.target)?.dataset?.tip;
    $("tip").hidden = !tip;
    if (!tip) return;
    $("tip").textContent = tip;
    $("tip").style.left = `${Math.min(event.clientX + 14, innerWidth - $("tip").offsetWidth - 8)}px`;
    $("tip").style.top = `${Math.max(8, event.clientY - $("tip").offsetHeight - 10)}px`;
  });
  let width = innerWidth;
  addEventListener("resize", () => { if (innerWidth !== width) { width = innerWidth; soon(); } });
  addEventListener("beforeprint", () => { $("numbers").open = true; });
}

async function main() {
  const data = await unpack("data");
  remember(JSON.parse(new TextDecoder().decode(/** @type {Uint8Array} */ (data))));
  const { study, homes } = file.outcome;
  const name = study.name || study.grid;
  document.title = `${name} · gridplan`;
  $("name").textContent = name;
  $("size").textContent = `· ${homes} ${homes === 1 ? "Haushalt" : "Haushalte"}`;
  $("holds-grid").textContent = file.grid ? "Diese Datei enthält das Netz. Gib sie nur weiter, wo das in Ordnung ist." : "Diese Datei enthält nur das Ergebnis, nicht das Netz.";
  if (file.grid && typeof WebAssembly === "object" && typeof Worker === "function") module = await unpack("module");
  if (module) controls();
  else {
    $("ask-title").textContent = "Nur das Ergebnis";
    $("ask-note").textContent = file.grid ? "Dieser Browser kann hier nicht rechnen. Das gespeicherte Ergebnis gilt trotzdem."
      : "Dieser Bericht wurde ohne das Netz geschrieben und kann deshalb nicht neu rechnen.";
  }
  rests();
  listen();
  draw();
}

main().catch((error) => {
  $("answer").textContent = "Der Bericht lässt sich nicht öffnen.";
  $("because").textContent = `Dieser Browser ist zu alt oder die Datei beschädigt (${error instanceof Error ? error.message : error}).`;
});
