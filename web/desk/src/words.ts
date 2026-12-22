// Numbers and findings in German, worded as in the report.
import { type Choice, stateOf } from "./choice";
import type { components } from "./schema";

type Schemas = components["schemas"];
export type Now = Schemas["Now"];
export type Row = Schemas["Row"];
export type Street = Schemas["Street"];
export type Outcome = Schemas["Outcome"];
export type Verdict = Schemas["Verdict"];
export type Fix = Schemas["Fix"];
export type Problem = Schemas["Problem"];
export type Refused = Schemas["Refused"];
export type Plan = Schemas["Plan"];
export type Period = Schemas["Period"];
export type Offer = Schemas["Offer"];
export type Fixed = Schemas["Fixed"];
export type Decision = Schemas["Decision"];

/** The names a screen reader says where the page shows no text, or shows less of it. Every
 * `aria-label` of the desk comes from here, so a word is changed in one place. */
export const named = {
  areas: "Bereiche",
  find: "Straße oder Teil des Namens suchen",
  pages: "Seiten",
  list: "Straßen",
  holds: "hält",
  breaks: "reißt",
  markAll: "Alle auf dieser Seite markieren",
  mark: (street: string) => `${street} markieren`,
  decide: (fix: string) => `${fix} beschließen`,
  lift: (time: string) => `${time}: aufheben`,
  share: (device: string, year: string) => `${device} ${year}, Anteil der Haushalte in Prozent`,
  accept: "Zugelassener Anteil der Zukünfte in Prozent",
  theme: "Farbschema",
} as const;

export const number = (value: number) => value.toLocaleString("de-DE", { maximumFractionDigits: 0 });
const short = (value: number) => value.toLocaleString("de-DE", { maximumFractionDigits: 1 });
/** An amount that stays on one line; from a million on in millions, as network plans state it. */
export const euro = (amount: number) =>
  amount >= 1e6 ? `${short(amount / 1e6)}\u00a0Mio.\u00a0€` : `${number(amount)}\u00a0€`;
export const length = (metres: number) =>
  metres >= 1e4 ? `${short(metres / 1e3)}\u00a0km` : `${number(metres)}\u00a0m`;
export const percent = (share: number) => `${number(share * 100)} %`;
export const some = (count: number, one: string, many: string) =>
  `${number(count)} ${count === 1 ? one : many}`;
export const streets = (count: number) => some(count, "Straße", "Straßen");
const clock = (minute: number) =>
  `${String(Math.floor(minute / 60)).padStart(2, "0")}:${String(minute % 60).padStart(2, "0")}`;

/** What breaks first and where, with the name the export gives it: "zu niedrige Spannung an Knoten 124 „LV1 Bus 7“". */
export function first({ first_break: found }: Verdict, transformer: boolean, name?: string | null) {
  if (!found) return "–";
  if (found.limit === "no_solution" || found.element === null)
    return "das Netz kann die Last gar nicht tragen";
  const named = name ? ` „${name}“` : "";
  if (found.limit === "overload")
    return `Überlast, ${transformer ? "Trafo" : "Kabel"} ${found.element}${named}`;
  return `${found.limit === "low_voltage" ? "zu niedrige" : "zu hohe"} Spannung an Knoten ${found.element}${named}`;
}

/** Whether a year still counts as held: only years before the first that breaks do. */
export const holds = ({ first_break: found }: Verdict, year: number) => !found || year < found.year;

/** The area in one sentence, and what follows from it. */
export function areaAnswer({ total, years, build }: Now): [title: string, because: string] {
  const last = years.at(-1);
  const turn = years.find((year) => year.first > 0);
  if (!last) return ["Noch keine Straße beantwortet.", ""];
  if (!turn)
    return [
      total === 1
        ? `Die Straße hält bis ${last.year}.`
        : `Alle ${number(total)} Straßen halten bis ${last.year}.`,
      "",
    ];
  const still = (broken: number) => (total > broken ? `noch ${number(total - broken)}` : "keine mehr");
  const later = turn.broken === last.broken ? "" : `, ${last.year} ${still(last.broken)}`;
  const eur = years.reduce((sum, year) => sum + year.eur, 0);
  const open = years.reduce((sum, year) => sum + year.open, 0);
  const because = [];
  if (eur > 0)
    because.push(
      `${build.some(({ decided }) => decided) ? "Beschlossene und sonst günstigste" : "Die günstigsten"} Maßnahmen kosten für diese Straßen zusammen ${euro(eur)}.`,
    );
  const unpriced = years.reduce((sum, year) => sum + year.no_cost, 0);
  if (unpriced > 0) because.push(`Bei ${number(unpriced)} weiteren sind die Kosten unbekannt.`);
  if (open > 0) because.push(`Für ${streets(open)} ist keine Maßnahme bekannt.`);
  return [`${turn.year} halten ${still(turn.broken)} von ${streets(total)}${later}.`, because.join(" ")];
}

/** What somebody looks at, as a heading over it. */
export function chosen(choice: Choice) {
  const { find, year, build } = choice;
  const state = stateOf(choice);
  const parts = [
    state === "holding"
      ? "Straßen, die halten"
      : `${state === "unsolved" ? "Straßen ohne bekannte Lösung" : state === "decided" ? "Straßen mit Beschluss" : state === "undecided" ? "Noch zu entscheiden" : "Alle Straßen"}`,
  ];
  if (year) parts.push(`reißen zuerst ${year}`);
  if (build !== undefined) parts.push(build ? `Bau bis ${build}` : "Bau später");
  if (find.trim()) parts.push(`„${find.trim()}“`);
  return parts.join(" · ");
}

/** A time nobody can know exactly: "etwa 3 Stunden". */
export function about(seconds: number) {
  if (seconds < 20) return "wenige Sekunden";
  if (seconds < 90) return "etwa eine Minute";
  if (seconds < 5_400) return `etwa ${number(seconds / 60)} Minuten`;
  return `etwa ${number(seconds / 3_600)} Stunden`;
}

/** The answer for one street. */
export function streetAnswer({
  verdict,
  fixes,
  cheapest,
  longest,
  transformers,
  names,
}: Outcome): [string, string] {
  const last = verdict.years.at(-1)?.year;
  const found = verdict.first_break;
  if (!found) return [`Die Straße hält bis ${last}, ohne Maßnahme.`, ""];
  const until =
    verdict.until === null
      ? `Die Straße hält schon ${found.year} nicht.`
      : `Die Straße hält bis ${verdict.until}.`;
  const cost = fixes.find(({ fix }) => fix.name === cheapest)?.price;
  const long = fixes.find(({ fix }) => fix.name === longest);
  const fix = cost
    ? `Am günstigsten hält sie bis ${last} mit „${cheapest}“: ${euro(cost.eur)}.`
    : long?.price && long.verdict.until
      ? `Keine Maßnahme mit bekannten Kosten hält sicher bis ${last}. Am längsten hält sie mit „${longest}“, bis ${long.verdict.until}: ${euro(long.price.eur)}; danach braucht sie mehr.`
      : `Keine Maßnahme mit bekannten Kosten hält sicher bis ${last}.`;
  const count = verdict.years.find(({ year }) => year === found.year);
  const season =
    found.season === "winter"
      ? ", an einem kalten Tag"
      : found.season === "summer"
        ? ", an einem klaren Sommertag"
        : "";
  const time = found.minute === null ? "" : ` gegen ${clock(found.minute)} Uhr`;
  const where = first(
    verdict,
    transformers.includes(found.element ?? -1),
    found.element === null ? null : names[String(found.element)],
  );
  const close = verdict.settled ? "" : " Das ist knapp: Andere Ziehungen könnten es anders sehen.";
  return [
    `${until} ${fix}`,
    `${found.year} reißt in ${count?.broken} von ${number(count?.futures ?? 0)} Zukünften eine Grenze. Zuerst: ${where}${season}${time}.${close}`,
  ];
}

/** What a fix costs, or why nobody can say. */
export function cost({ price, missing, work }: Pick<Fixed, "price" | "missing" | "work">) {
  if (price) return euro(price.eur);
  if (missing) return missing.de;
  return builds(work) ? "keine Kosten genannt" : "baut nichts";
}

/** Whether a fix builds or does something that costs: a cable, a transformer, turned connections. */
export const builds = (work: Fixed["work"]) =>
  work.cable || work.transformer_kva !== null || (work.turned ?? null) !== null;

/** What a measure does not achieve. */
export const lacks = ({
  left_out,
  until,
  ends,
  late,
  bridge,
}: Pick<Plan, "left_out" | "until" | "ends" | "late" | "bridge">) =>
  [
    left_out !== null && `Sie bewirkt hier nichts. ${left_out.de}`,
    ends &&
      (until === null ? "Auch damit hält die Straße nicht." : `Damit hält die Straße nur bis ${until}.`),
    late !== null && `Schon ${late} reißt eine Grenze, vor der Inbetriebnahme.`,
    bridge && "Das ist nur eine Brücke: Die Ausbaupflicht bleibt.",
  ].filter((lack) => lack !== false);

/** A sentence ends with one full stop, however it was typed. */
export const sentence = (text: string) => text.replace(/[.\s]*$/, ".");
export const month = (date: string) => `${date.slice(5)}/${date.slice(0, 4)}`;

/** What a fix does here, from what it builds. */
export const measures = (
  fix: Fix,
  { cable, cable_to: to, cable_m, transformer_kva: kva, turned }: Fixed["work"],
) =>
  [
    cable &&
      `${to.length === 1 ? "zweites" : "zweite"} Kabel bis Knoten ${to.join(" und ")}${cable_m ? `, ${length(cable_m)}` : ""}`,
    !cable && fix.second_cable !== undefined && "kein zweites Kabel nötig",
    kva !== null && `Trafo ${number(kva)} kVA`,
    fix.regulated_voltage !== undefined && `regelt auf ${percent(fix.regulated_voltage)}`,
    turned != null &&
      `${number(turned)} ${turned === 1 ? "Hausanschluss" : "Hausanschlüsse"} auf andere Phasen gedreht`,
    turned == null && fix.balance_phases && "kein Hausanschluss zu drehen",
    fix.limit_14a && "Wärmepumpen und Wallboxen gedrosselt",
  ]
    .filter(Boolean)
    .join(" · ");

const hours = (minutes: number) => `${short(minutes / 60)} h`;

/** A connection request and its answer: what was asked, whether it fits, and what that rests on. */
export function offered(
  { request, fits, already, examined, most_kw, minutes, futures }: Offer,
  name?: string | null,
) {
  const where = `Knoten ${request.node}${name ? ` „${name}“` : ""}`;
  const asked = `${short(request.kw)} kW ${request.kind === "solar" ? "Solar" : "Last"} an ${where} ab ${request.year}`;
  const said = fits
    ? "Passt."
    : most_kw
      ? `Passt nicht; höchstens ${short(most_kw)} kW passen.`
      : "Passt nicht; keine feste Leistung passt.";
  const [middle = 0, longest = 0] = minutes ?? [];
  const limited =
    longest > 0
      ? `Bei voller Leistung kommen ${hours(middle)} der sechs betrachteten Tage hinzu, in denen eine Grenze reißt, in der mittleren von ${futures} Zukünften, höchstens ${hours(longest)}. So lange müsste ein flexibler Anschluss sie begrenzen.`
      : null;
  const before = already
    ? `${already} von ${examined} Zukünften reißen ${request.year} schon ohne sie; das wird ihr nicht angelastet.`
    : null;
  return { asked, said, notes: [limited, before].filter(Boolean).join(" ") || null };
}
