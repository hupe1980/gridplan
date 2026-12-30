// @ts-check
// What the report and the page of an area share. Text from a file only ever becomes text,
// never markup.
"use strict";

/** @type {(id: string) => any} */
const $ = (id) => document.getElementById(id);
const SVG = "http://www.w3.org/2000/svg";
const DEVICES = [["heat_pump", "Wärmepumpen"], ["car", "E-Autos"], ["solar", "Solaranlagen"]];
const LIMITS = { low_voltage: "zu niedrige Spannung", high_voltage: "zu hohe Spannung", overload: "Überlast", no_solution: "Zusammenbruch" };

const number = (value, digits = 0) =>
  value.toLocaleString("de-DE", { minimumFractionDigits: digits, maximumFractionDigits: digits });
const some = (count, one, many) => `${number(count)} ${count === 1 ? one : many}`;
const percent = (share, digits = 0) => `${number(share * 100, digits)} %`;
/** A share as short as it can be said: 10 %, 7,5 %. */
const short = (share) => `${(share * 100).toLocaleString("de-DE", { maximumFractionDigits: 1 })} %`;
const clock = (minute) => `${String(Math.floor(minute / 60)).padStart(2, "0")}:${String(minute % 60).padStart(2, "0")}`;
const month = (date) => `${date.slice(5)}/${date.slice(0, 4)}`;

/** An element with attributes and children; strings become text. */
function el(name, attributes = {}, ...children) {
  const svg = ["svg", "circle", "line", "polyline", "text"].includes(name);
  const node = svg ? document.createElementNS(SVG, name) : document.createElement(name);
  for (const [key, value] of Object.entries(attributes)) {
    if (value !== null && value !== undefined && value !== false) node.setAttribute(key, value === true ? "" : String(value));
  }
  node.append(...children.filter((child) => child !== null && child !== undefined));
  return /** @type {any} */ (node);
}

// ---------------------------------------------------------------- what the file holds

/** @returns {Promise<Uint8Array | null>} */
async function unpack(id) {
  const packed = $(id).textContent.trim();
  if (!packed) return null;
  const bytes = Uint8Array.from(atob(packed), (c) => c.charCodeAt(0));
  const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream("gzip"));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}

// ---------------------------------------------------------------- what both pages say

/** The stated years of a growth and their shares, in order. */
const points = (growth) => Object.entries(growth.share).sort((a, b) => Number(a[0]) - Number(b[0]));

const branch = (id, transformer) => `${transformer ? "Trafo" : "Kabel"} ${id}`;

/** What broke and where: "zu niedrige Spannung an Knoten 124". */
function breakAt(limit, element, transformer, name) {
  if (limit === "no_solution" || element === null) return "das Netz kann die Last gar nicht tragen";
  const named = name ? ` „${name}“` : "";
  return limit === "overload" ? `Überlast, ${branch(element, transformer)}${named}` : `${LIMITS[limit]} an Knoten ${element}${named}`;
}

/** What a fix does here, from what it builds. */
function measures(fix, { cable, cable_to: to, cable_m, transformer_kva: kva, turned }) {
  const nodes = `${to.length === 1 ? "zweites" : "zweite"} Kabel bis Knoten ${to.join(" und ")}${cable_m ? `, ${metres(cable_m)}` : ""}`;
  return [
    cable && nodes,
    !cable && fix.second_cable != null && "kein zweites Kabel nötig",
    kva !== null && `Trafo ${number(kva)} kVA`,
    fix.regulated_voltage != null && `regelt auf ${short(fix.regulated_voltage)}`,
    turned != null && `${number(turned)} ${turned === 1 ? "Hausanschluss" : "Hausanschlüsse"} auf andere Phasen gedreht`,
    turned == null && fix.balance_phases && "kein Hausanschluss zu drehen",
    fix.limit_14a && "Wärmepumpen und Wallboxen gedrosselt",
  ].filter(Boolean).join(" · ");
}

const tenths = (value) => value.toLocaleString("de-DE", { maximumFractionDigits: 1 });
/** An amount that stays on one line; from a million on in millions, as network plans state it. */
const euro = (amount) => (amount >= 1e6 ? `${tenths(amount / 1e6)}\u00a0Mio.\u00a0€` : `${number(amount)}\u00a0€`);
const metres = (value) => (value >= 1e4 ? `${tenths(value / 1e3)}\u00a0km` : `${number(value)}\u00a0m`);

/** The month by which work has to begin to be in service from January of `year`, `YYYY-MM`. */
const startOf = (year, months) => `${Math.floor((year * 12 - months) / 12)}-${String(((year * 12 - months) % 12) + 1).padStart(2, "0")}`;

/** What a measure does not achieve, from a plan or the same figures. */
const lacks = ({ left_out, until, ends, idle, late, bridge }) => [
  left_out && `Sie bewirkt hier nichts. ${left_out.de}`,
  ends && (until === null ? "Auch damit hält die Straße nicht." : `Damit hält die Straße nur bis ${until}.`),
  idle && !left_out && "Ohne sie hielte die Straße genauso lange.",
  late !== null && `Schon ${late} reißt eine Grenze, vor der Inbetriebnahme.`,
  bridge && "Das ist nur eine Brücke: Die Ausbaupflicht bleibt.",
].filter(Boolean);

/** Statements, each with where it comes from. */
const list = (items) => el("ul", {}, ...items.map(([text, source]) => el("li", {}, text, el("small", {}, source))));

const growthOf = ({ growth }) => DEVICES.map(([key, name]) => {
  const { share, source, date, kw } = growth[key];
  const shares = points({ share }).map(([year, at]) => `${year} ${short(at)}`).join(", ");
  return [`${name}: ${shares} der Haushalte${kw ? `, ${number(kw[0], 1)} bis ${number(kw[1], 1)} kW` : ""}.`, `${source}, Stand ${month(date)}`];
});

const mediumOf = ({ medium_voltage: mv }) => (mv ? [[`Mittelspannung: ${short(mv.winter)} an den kalten Tagen, ${short(mv.summer)} am klaren Tag.`, `${mv.source}, Stand ${month(mv.date)}`]] : []);
const feedOf = ({ feed_in: cap }) => (cap ? [[`Neue Solaranlagen speisen höchstens ${short(cap.solar)} ihrer Nennleistung in die Straße${cap.years ? `, ${cap.years === 1 ? "ein Jahr" : `${cap.years} Jahre`} lang ab ihrem Bau` : ""}.`, `${cap.source}, Stand ${month(cap.date)}`]] : []);
const shavingOf = ({ peak_shaving: p }) => (p ? [[`Spitzenkappung: Jede Solaranlage zählt mit höchstens ${short(p.solar)} ihrer Modulleistung.`, `${p.source}, Stand ${month(p.date)}`]] : []);
/** The characteristic of reactive power, as VDE-AR-N 4105 names it. */
const CURVES = { q_u: "Q(U)", cos_phi_p: "cos φ(P)" };
const reactiveOf = ({ reactive: r }) => (r ? [[`Neue Solaranlagen beziehen Blindleistung nach ${CURVES[r.curve]}${r.curve === "q_u" ? " ab 1,03 der Nennspannung" : ""}, bis cos φ ${number(r.solar, 2)} bei Nennleistung.`, `${r.source}, Stand ${month(r.date)}`]] : []);
const limitsOf = ({ voltage, loading, accept }) => [`Grenzen: ${short(voltage.min)} bis ${short(voltage.max)} der Nennspannung, ${loading ? `Trafo ${short(loading.transformer)}, Kabel ${short(loading.cable)}` : "100 %"} der Bemessung${loading ? "" : " von Trafo und Kabeln"}. Zugelassen: ${short(accept)} der Zukünfte.`, loading ? `${loading.source}, Stand ${month(loading.date)}` : "Vorgabe der Studie"];
