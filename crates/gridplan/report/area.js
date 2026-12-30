// The page of an area: which street first, and what it costs by when. `common.js` stands before
// it. The block keeps its names apart from those of the report when both are checked together.
{
  const streets = (count) => some(count, "Straße", "Straßen");

  /** Most dots of a picture, and most rows of the table at a time. */
  const MANY = 100;
  const perDot = (all) => Math.ceil(all / MANY);

  /** A dot for every street or for equally many, those that break first. Any that break show. */
  const picture = (all, broken) => {
    const dots = Math.ceil(all / perDot(all));
    const bad = broken === all ? dots : Math.min(dots - 1, Math.max(broken ? 1 : 0, Math.round(broken / perDot(all))));
    const svg = el("svg", { viewBox: `0 0 82 ${Math.ceil(dots / 10) * 8 + 1}`, "aria-hidden": "true" });
    for (let index = 0; index < dots; index += 1) {
      svg.append(el("circle", { cx: 4 + (index % 10) * 8, cy: 4.5 + Math.floor(index / 10) * 8, r: index < bad ? 2.6 : 3.3, class: index < bad ? "bad" : "ok" }));
    }
    return svg;
  };

  const answer = ({ streets: all, years }) => {
    const last = years[years.length - 1];
    if (!last) return ["Keine Straße beantwortet.", ""];
    const turn = years.find((year) => year.first > 0);
    const holding = (year) => all.length - year.broken;
    const still = (year) => (holding(year) ? `noch ${number(holding(year))}` : "keine mehr");
    if (!turn) return [all.length === 1 ? `Die Straße hält bis ${last.year}.` : `Alle ${number(all.length)} Straßen halten bis ${last.year}.`, ""];
    const title = turn === last || holding(turn) === holding(last)
      ? `${turn.year} halten ${still(turn)} von ${streets(all.length)}.`
      : `${turn.year} halten ${still(turn)} von ${streets(all.length)}, ${last.year} ${still(last)}.`;
    const eur = years.reduce((sum, year) => sum + year.eur, 0);
    const open = years.reduce((sum, year) => sum + year.open, 0);
    const because = [`Zuerst: ${all[0].name}, ${turn.year}.`];
    if (eur > 0) because.push(`${all.some(({ plan }) => plan?.decided) ? "Beschlossene und sonst günstigste" : "Die günstigsten"} Maßnahmen kosten für diese Straßen zusammen ${euro(eur)}.`);
    const unpriced = years.reduce((sum, year) => sum + year.no_cost, 0);
    if (unpriced > 0) because.push(`Bei ${number(unpriced)} weiteren sind die Kosten unbekannt.`);
    // Where no fix lasts, the one that holds longest is counted: the lead says so.
    const short = all.filter(({ plan }) => plan && !plan.decided && plan.ends).length;
    if (short > 0) because.push(`Für ${streets(short)} hält keine Maßnahme bis ${last.year}; gezählt ist die, die am längsten hält.`);
    if (open > 0) because.push(`Für ${streets(open)} ist keine Maßnahme bekannt.`);
    return [title, because.join(" ")];
  };

  /** What has to be built in each period, stations and lines apart as in network expansion plans. */
  const build = (periods) => {
    const when = ({ from, to }) => (to === null ? `nach ${from - 1}` : from === null ? `bis ${to}` : from === to ? String(to) : `${from} bis ${to}`);
    const rows = periods.map((period) => {
      const sizes = Object.entries(period.transformers).sort((a, b) => Number(a[0]) - Number(b[0]));
      const eur = period.cable_eur + period.transformer_eur + period.other_eur;
      const gaps = [
        period.no_length && `${some(period.no_length, "Kabel", "Kabel")} unbekannter Länge`,
        period.no_cost && `${some(period.no_cost, "Maßnahme", "Maßnahmen")} ohne bekannte Kosten`,
        period.open && `${streets(period.open)} ohne bekannte Lösung`,
        period.short && `${streets(period.short)}, deren Maßnahme nicht bis zum letzten Jahr reicht`,
      ].filter(Boolean);
      return el("tr", {}, el("th", { scope: "row" }, when(period)),
        el("td", {}, streets(period.streets), period.decided ? el("small", {}, `${number(period.decided)} beschlossen`) : null),
        el("td", { "data-what": "Trafos" }, sizes.length ? sizes.map(([kva, count]) => `${number(count)} × ${number(Number(kva))} kVA`).join(", ") : "–",
          period.regulated ? el("small", {}, `${number(period.regulated)} regelbar`) : null, period.transformer_eur ? el("small", {}, euro(period.transformer_eur)) : null),
        el("td", { "data-what": "Kabel" }, period.cable_m ? metres(period.cable_m) : "–", period.cable_eur ? el("small", {}, euro(period.cable_eur)) : null),
        el("td", { "data-what": "Zusammen" }, el("b", {}, eur ? euro(eur) : "–"), period.other_eur ? el("small", {}, `davon ${euro(period.other_eur)} weder Trafo noch Kabel`) : null,
          period.turned ? el("small", {}, `darin ${number(period.turned)} gedrehte Hausanschlüsse`) : null),
        el("td", { "data-what": "Fehlt darin" }, gaps.join(", ") || "nichts"));
    });
    $("build-part").hidden = !rows.length;
    $("build").replaceChildren(el("thead", {}, el("tr", {}, ...["Zeitraum", "Straßen", "Trafos", "Zweites Kabel", "Zusammen", "Fehlt darin"].map((text) => el("th", { scope: "col" }, text)))), el("tbody", {}, ...rows));
  };

  const head = (...names) => el("thead", {}, el("tr", {}, ...names.map((text) => el("th", { scope: "col" }, text))));

  /** In which year work has to begin. Without any lead time the list of missing figures says so. */
  const starts = (years) => {
    $("starts-part").hidden = years.every(({ year }) => year === null);
    $("starts").replaceChildren(head("Beginn", "Straßen", "Kosten"), el("tbody", {}, ...years.map(({ year, streets: count, decided, eur, no_cost }) => el("tr", {},
      el("th", { scope: "row" }, year === null ? "unbekannt" : String(year)),
      el("td", {}, streets(count), decided ? el("small", {}, `${number(decided)} beschlossen`) : null),
      el("td", { "data-what": "Kosten" }, el("b", {}, eur ? euro(eur) : "–"), no_cost ? el("small", {}, `${some(no_cost, "Maßnahme", "Maßnahmen")} ohne bekannte Kosten`) : null)))));
  };

  /** Every figure that keeps something unknown, once, with the names of its first streets. */
  const missing = ({ missing: gaps, streets: all }) => {
    $("missing-part").hidden = !gaps.length;
    $("missing").replaceChildren(head("Was fehlt", "Straßen", "Wo ergänzen"), el("tbody", {}, ...gaps.map(({ entry, de, streets: count, study }) => {
      const of = all.filter((street) => street.missing.some((what) => what.entry === entry)).slice(0, 5).map(({ name }) => name);
      const [open, what] = de.split(/: (.*)/);
      return el("tr", {}, el("th", { scope: "row" }, what ?? de, what ? el("small", {}, open) : null),
        el("td", {}, streets(count), el("small", {}, `${of.join(", ")}${count > of.length ? " …" : ""}`)),
        el("td", { "data-what": "Wo ergänzen" }, entry.startsWith("grid.") ? "in den Netzdateien" : study ?? "in den Studien der Straßen"));
    })));
  };

  const order = (area, reports, find = "") => {
    const years = area.years.map(({ year }) => year);
    const head = ["Straße", ...years.map(String), "Zuerst", "Maßnahme"];
    const wanted = area.streets.filter(({ name, file }) => `${name} ${file}`.toLowerCase().includes(find.trim().toLowerCase()));
    $("order-rest").textContent = !wanted.length ? "Keine Straße passt dazu."
      : wanted.length > MANY ? `Das sind die ersten ${MANY} von ${number(wanted.length)}. Die Suche findet jede, und area.csv enthält alle.` : "";
    const rows = wanted.slice(0, MANY).map((street) => {
      const { verdict } = street;
      const first = verdict.first_break;
      const page = `./${encodeURIComponent(street.file.replace(/\.toml$/, ".html"))}#gebiet`;
      const cells = years.map((when) => {
        const count = verdict.years.find(({ year }) => year === when);
        if (!count) return el("td", { class: "year", "data-year": when }, "–");
        const broken = first !== null && first.year <= when;
        return el("td", { class: "year", "data-year": when },
          el("svg", { width: 12, height: 12, role: "img", "aria-label": broken ? "reißt" : "hält" }, el("circle", { class: broken ? "bad" : "ok", cx: 6, cy: 6, r: broken ? 3.4 : 4 })),
          ` ${percent(count.broken / count.futures)}`);
      });
      const { plan } = street;
      const fix = plan ? [plan.name, el("small", {}, [plan.price ? euro(plan.price.eur) : plan.work.cable || plan.work.transformer_kva !== null || plan.work.turned != null ? "Kosten unbekannt" : "baut nichts", plan.decided && `beschlossen, ab ${plan.year}`, plan.start && `Beginn bis ${month(plan.start)}`].filter(Boolean).join(" · ")),
        ...lacks(plan).map((lack) => el("small", {}, lack))] : [first ? "keine mit bekannten Kosten" : "nicht nötig"];
      const notes = [some(street.homes, "Haushalt", "Haushalte"), verdict.settled ? "" : "knapp", street.hints ? some(street.hints, "Auffälligkeit im Netz", "Auffälligkeiten im Netz") : ""];
      return el("tr", {},
        el("th", { scope: "row" }, reports ? el("a", { href: page }, street.name) : street.name, el("small", {}, notes.filter(Boolean).join(" · "))),
        ...cells,
        el("td", { class: "first" }, first ? breakAt(first.limit, first.element, street.transformer, street.named) : "–"),
        el("td", { class: "fix" }, ...fix));
    });
    $("order").replaceChildren(el("thead", {}, el("tr", {}, ...head.map((text) => el("th", { scope: "col" }, text)))), el("tbody", {}, ...rows));
  };

  const show = ({ area, reports }) => {
    document.title = `${area.name} · gridplan`;
    $("name").textContent = area.name;
    $("size").textContent = `· ${streets(area.streets.length)}`;
    const [title, because] = answer(area);
    $("answer").textContent = title;
    $("because").textContent = because;
    $("when").replaceChildren(...area.years.map((year) => el("li", {}, el("h3", {}, String(year.year)), picture(area.streets.length, year.broken),
      el("p", {}, el("b", {}, number(area.streets.length - year.broken)), ` von ${number(area.streets.length)} halten`),
      el("small", {}, year.first ? `${number(year.first)} reißen neu, ihre Maßnahmen: ${year.eur > 0 ? euro(year.eur) : "keine Kosten bekannt"}${year.no_cost && year.eur > 0 ? `, ${number(year.no_cost)} ohne bekannte Kosten` : ""}${year.open ? `, ${number(year.open)} ohne bekannte Lösung` : ""}` : "nichts Neues"))));
    $("order-note").textContent = `Die Prozente sagen, in wie vielen der möglichen Zukünfte die Straße eine Grenze reißt.${reports ? " Ein Name öffnet den Bericht der Straße." : ""}`;
    const each = perDot(area.streets.length);
    if (each > 1) $("dot").textContent = `Jeder Punkt steht für ${number(each)} Straßen, die dringendste zuerst.`;
    const find = /** @type {HTMLInputElement} */ ($("find"));
    find.hidden = each <= 1;
    find.addEventListener("input", () => order(area, reports, find.value));
    build(area.build);
    starts(area.starts);
    missing(area);
    order(area, reports);
    $("refused").hidden = !area.refused.length;
    $("refused-list").replaceChildren(...area.refused.map(({ file, problems }) => el("li", {}, el("b", {}, file), ...problems.map(({ place, message }) => el("small", {}, `${place.de}: ${message.de}`)))));
    const parts = [];
    if (area.others.length) parts.push(el("h3", {}, "Nicht mit denselben Annahmen"), el("p", {}, `Diese Studien nehmen anderes Wachstum, andere Grenzen, eine andere Mittelspannung, einen anderen Tarif, eine andere Einspeisung, Spitzenkappung oder Blindleistung, eine andere Verdrahtung oder andere Jahre an. Ihr Platz in der Reihenfolge sagt deshalb weniger: ${area.others.join(", ")}.`));
    if (area.assumed) parts.push(el("h3", {}, area.others.length ? "Die meisten Straßen" : "Alle Straßen"), list([...growthOf(area.assumed), ...mediumOf(area.assumed), ...feedOf(area.assumed), ...shavingOf(area.assumed), ...reactiveOf(area.assumed), limitsOf(area.assumed)]));
    parts.push(el("h3", {}, "Zu den Kosten"), el("p", {}, "Ohne Beschluss zählt eine Maßnahme in dem untersuchten Jahr, in dem ihre Straße zum ersten Mal nicht mehr hält, mit Beschluss in dem Jahr, ab dem sie in Betrieb ist. Die Beträge folgen den Studien, ohne Preissteigerung und ohne Abzinsung. Mittelspannung, Hausanschlüsse und der Ersatz alter Anlagen fehlen. Das ist kein Netzausbauplan nach § 14d EnWG, aber diese Mengen der Niederspannung können in einen eingehen."));
    if (area.versions) parts.push(el("p", { class: "sub" }, `gridplan ${area.versions.gridplan}, gridflow ${area.versions.gridflow}. Dieselben Studien geben überall dieselben Zahlen.`));
    $("rests").replaceChildren(...parts);
  };

  unpack("data").then((data) => show(JSON.parse(new TextDecoder().decode(/** @type {Uint8Array} */ (data))))).catch((error) => {
    $("answer").textContent = "Die Übersicht lässt sich nicht öffnen.";
    $("because").textContent = `Dieser Browser ist zu alt oder die Datei beschädigt (${error instanceof Error ? error.message : error}).`;
  });
}
