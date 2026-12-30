// Invented streets for the gallery: no operator's grid, customer or meter, and the same every time.
import type { Now, Offer, Outcome, Row, Street } from "./words";

type Verdict = Row["verdict"];
const YEARS = [2026, 2035, 2045];

/** A verdict from how many of 200 futures break in each year. */
function verdict(broken: number[], limit: "low_voltage" | "overload" = "low_voltage"): Verdict {
  const years = YEARS.map((year, at) => {
    const count = broken[at] ?? 0;
    const state = count > 20 ? "breaks" : count > 10 ? ("open" as const) : ("holds" as const);
    return { year, broken: count, futures: 200, range: [], state: state as "breaks" | "open" | "holds" };
  });
  const first = years.find(({ state }) => state === "breaks");
  const before = years.filter(({ year }) => !first || year < first.year).at(-1);
  const share = Math.round((years.find(({ state }) => state === "breaks")?.broken ?? 0) / 20);
  const at = first?.year ?? 2045;
  return {
    until: first ? (before?.year ?? null) : 2045,
    said: {
      en: `In ${at} a limit breaks in ${share} of 10 futures.`,
      de: `${at} reißt in ${share} von 10 Zukünften eine Grenze.`,
    },
    settled: !years.some(({ state }) => state === "open"),
    years,
    first_break: first
      ? { year: first.year, limit, futures: first.broken, element: 7, season: "winter", minute: 1095 }
      : null,
  };
}

const work = (cable_m: number | null, kva: number | null) => ({
  cable: cable_m !== null,
  cable_to: cable_m === null ? [] : [7],
  cable_m,
  transformer_kva: kva,
  regulated: false,
});

const plan = (name: string, eur: number | null, decided = false): Row["plan"] => ({
  name,
  left_out: null,
  decided,
  year: 2035,
  start: "2033-01",
  work: work(320, 630),
  price: eur === null ? null : { eur, cable_eur: null, transformer_eur: null, own: false },
  until: 2045,
  ends: false,
  idle: false,
  bridge: false,
  late: null,
});

const row = (place: number, name: string, broken: number[], more: Partial<Row> = {}): Row => ({
  file: `${name}.toml`,
  name,
  homes: 40 + place * 7,
  verdict: verdict(broken),
  transformer: false,
  named: "Verteiler Ost",
  cheapest: null,
  hints: 0,
  missing: [],
  like: null,
  place,
  current: true,
  plan: plan("Kabel und Trafo", 156_000),
  ...more,
});

const STREETS: Row[] = [
  row(1, "Ahornweg", [4, 60, 150], { hints: 1 }),
  row(2, "Birkenstraße", [0, 18, 90], { plan: plan("Kabel und Trafo", 156_000, true) }),
  row(3, "Lindenallee", [0, 2, 40], { plan: plan("Regelbarer Trafo", null) }),
  row(4, "Am Mühlbach", [0, 0, 6], { plan: null }),
];

const SOURCE = { source: "Beispielannahme", date: "2026-12" };

export const AREA: Now = {
  name: "Beispielstadt",
  total: 4,
  all: 4,
  found: 4,
  from: 0,
  years: [
    { year: 2026, broken: 0, first: 0, eur: 0, no_cost: 0, open: 0 },
    { year: 2035, broken: 1, first: 1, eur: 156_000, no_cost: 0, open: 0 },
    { year: 2045, broken: 3, first: 2, eur: 156_000, no_cost: 1, open: 0 },
  ],
  streets: STREETS,
  refused_total: 1,
  refused: [
    {
      file: "Kirchgasse.toml",
      problems: [
        {
          place: { en: "grid", de: "Netz" },
          message: { en: "the file is missing", de: "Die Netzdatei fehlt im Ordner." },
        },
      ],
    },
  ],
  assumed: {
    four_wire: false,
    years: YEARS,
    accept: 0.1,
    voltage: { min: 0.9, max: 1.1 },
    growth: {
      heat_pump: { share: { 2035: 0.3, 2045: 0.8 }, ...SOURCE },
      car: { share: { 2035: 0.35, 2045: 0.9 }, ...SOURCE },
      solar: { share: { 2035: 0.4, 2045: 0.6 }, ...SOURCE },
    },
  },
  others_total: 1,
  others: ["Lindenallee.toml"],
  waiting: 0,
  unanswered: 0,
  seconds_left: null,
  answering: null,
  read_only: false,
  trouble: null,
  first: { file: "Ahornweg.toml", name: "Ahornweg" },
  next: { file: "Ahornweg.toml", name: "Ahornweg" },
  followers: 3,
  build: [
    {
      from: null,
      to: 2035,
      streets: 1,
      decided: 0,
      cable_m: 320,
      cable_eur: 48_000,
      no_length: 0,
      transformers: { 630: 1 },
      regulated: 0,
      transformer_eur: 108_000,
      turned: 0,
      unpriced_transformers: 0,
      unpriced_cable_m: 0,
      other_eur: 0,
      no_cost: 0,
      open: 0,
      short: 0,
    },
    {
      from: 2036,
      to: 2045,
      streets: 2,
      decided: 1,
      cable_m: 320,
      cable_eur: 48_000,
      no_length: 0,
      transformers: { 630: 1, 400: 1 },
      regulated: 1,
      transformer_eur: 108_000,
      turned: 0,
      unpriced_transformers: 0,
      unpriced_cable_m: 0,
      other_eur: 0,
      no_cost: 1,
      open: 0,
      short: 0,
    },
  ],
  starts: [
    { year: 2025, streets: 1, decided: 1, eur: 156_000, no_cost: 0 },
    { year: 2033, streets: 1, decided: 0, eur: 156_000, no_cost: 0 },
    { year: null, streets: 1, decided: 0, eur: 0, no_cost: 1 },
  ],
  missing: [
    {
      entry: "prices.regulated",
      en: "cost unknown: prices.regulated is missing",
      de: "Kosten unbekannt: In prices fehlt regulated, der Aufschlag für einen regelbaren Trafo",
      streets: 3,
      study: "Ahornweg.toml",
    },
    {
      entry: "grid.rating",
      en: "loading not judged: the grid gives lines without a rating",
      de: "Auslastung nicht beurteilt: Das Netz nennt für Kabel keine Bemessung",
      streets: 1,
      study: null,
    },
  ],
  counts: { any: 4, undecided: 2, decided: 1, short: 0, unsolved: 0, holding: 1 },
  grids_total: 2,
  grids: ["Neubaugebiet Süd.json", "Gewerbepark.json"],
  leaders: [{ file: "Ahornweg.toml", name: "Ahornweg" }],
};

/** A folder with nothing in it yet. */
export const EMPTY: Now = {
  ...AREA,
  total: 0,
  all: 0,
  found: 0,
  years: [],
  streets: [],
  refused_total: 0,
  refused: [],
  assumed: null,
  others_total: 0,
  others: [],
  first: null,
  next: null,
  followers: 0,
  build: [],
  starts: [],
  missing: [],
  counts: { any: 0, undecided: 0, decided: 0, short: 0, unsolved: 0, holding: 0 },
  grids_total: 0,
  grids: [],
  leaders: [],
};

/** Three streets answered, two still calculated. */
export const PARTIAL: Now = { ...AREA, waiting: 2, seconds_left: 240, answering: "Lindenallee.toml" };
export const COUNTING: Now = { ...AREA, unanswered: 2, waiting: 2, seconds_left: 240 };

const STUDY = `name = "Ahornweg"
grid = "Ahornweg.json"
years = [2026, 2035, 2045]
accept = 0.10

[growth.heat_pump]
share = { 2035 = 0.30, 2045 = 0.80 }
source = "Beispielannahme"
date = "2026-12"

[growth.car]
share = { 2035 = 0.35, 2045 = 0.90 }
source = "Beispielannahme"
date = "2026-12"

[growth.solar]
share = { 2035 = 0.40, 2045 = 0.60 }
source = "Beispielannahme"
date = "2026-12"
`;

const fixed = (name: string, eur: number | null, broken: number[], more: object = {}) => ({
  fix: { name, ...more },
  left_out: null,
  verdict: verdict(broken),
  work: work(320, 630),
  rules: { cables: [7], turn: null },
  price: eur === null ? null : { eur, cable_eur: 48_000, transformer_eur: 108_000, own: false },
  missing: eur === null ? { entry: "prices", en: "no price", de: "keine Kosten genannt" } : null,
  months: eur === null ? null : 24,
});

const offer = (
  request: Offer["request"],
  most_kw: number | null,
  broken: [number, number],
  said: string,
): Offer => ({
  request,
  fits: request.kw === undefined ? Boolean(most_kw) : most_kw === null,
  most_kw,
  broken,
  examined: 500,
  settled: true,
  until: null,
  minutes: null,
  futures: 0,
  counted: null,
  ways: null,
  said: { en: said, de: said },
});

const OFFERS = [
  offer(
    { name: "Ladepunkt Nr. 12", node: 7, kw: 11, kind: "load", year: 2026 },
    null,
    [4, 9],
    "Sie passt. 2026 reißt mit ihr in 9 von 500 Zukünften eine Grenze, ohne sie in 4; zugelassen sind 10 %.",
  ),
  offer(
    { name: "Ladepark", node: 7, kw: 200, kind: "load", year: 2026 },
    34.5,
    [4, 500],
    "Sie passt nicht; höchstens 34,5 kW passen. Sie passt ab 2026 mit „Kabel und Trafo“ (156.000 €).",
  ),
];

export const OUTCOME: Outcome = {
  verdict: verdict([4, 60, 150]),
  shares: [
    { accept: 0.05, until: 2026, settled: false },
    { accept: 0.2, until: 2026, settled: true },
  ],
  study: {
    name: "Ahornweg",
    grid: "Ahornweg.json",
    years: YEARS,
    accept: 0.1,
    seed: 1,
    voltage: { min: 0.9, max: 1.1 },
    growth: AREA.assumed?.growth ?? {},
    prices: { cable_m: 150, transformer: { 630: 108_000 }, ...SOURCE },
    lead_time: { cable: 18, transformer: 24, ...SOURCE },
  },
  hints: [
    {
      text: { en: "Two homes have no phase.", de: "Zwei Häuser nennen keine Phase. Üblich ist eine." },
      elements: [12, 15],
    },
  ],
  assumptions: [],
  homes: 47,
  transformers: [1],
  fixes: [
    fixed("Kabel und Trafo", 156_000, [0, 0, 8]),
    fixed("Regelbarer Trafo", 48_000, [0, 12, 70], { regulated_voltage: 1.0 }),
    fixed("Wärmepumpen drosseln", null, [0, 0, 30], { limit_14a: true }),
    {
      ...fixed("Zweites Kabel Nord", 30_000, [4, 60, 150]),
      left_out: { en: "no cable", de: "Das Kabel liegt nicht an dem Strang, der reißt." },
    },
  ],
  cheapest: "Kabel und Trafo",
  longest: "Kabel und Trafo",
  versions: { gridplan: "0.4.0", gridflow: "0.0.0" },
  roofs: 30,
  filled: [],
  not_judged: [],
  names: { 7: "Verteiler Ost" },
  lasting: null,
  fixed: [],
  peaks: [],
  offers: OFFERS,
};

export const STREET: Street = {
  file: "Ahornweg.toml",
  current: true,
  outcome: OUTCOME,
  problems: [],
  study: STUDY,
  etag: "1",
  read_only: false,
  followers: 2,
  place: 1,
  found: 4,
  before: null,
  after: { file: "Birkenstraße.toml", name: "Birkenstraße" },
  plan: plan("Kabel und Trafo", 156_000),
};

const DECISION = {
  fix: "Kabel und Trafo",
  year: 2034,
  reason: "Der Trafo ist ohnehin alt",
  by: "Netzplanung",
  date: "2026-11",
};

export const DECIDED: Street = {
  ...STREET,
  outcome: { ...OUTCOME, study: { ...OUTCOME.study, decision: DECISION } },
  study: `${STUDY}\n[decision]\nfix = "Kabel und Trafo"\nyear = 2034\nreason = "Der Trafo ist ohnehin alt"\nby = "Netzplanung"\ndate = "2026-11"\n`,
  plan: plan("Kabel und Trafo", 156_000, true),
};

/** A study the service refused, read only. */
export const REFUSED: Street = {
  ...STREET,
  file: "Kirchgasse.toml",
  outcome: null,
  read_only: true,
  followers: 0,
  before: null,
  after: null,
  place: null,
  problems: AREA.refused[0]?.problems ?? [],
};
