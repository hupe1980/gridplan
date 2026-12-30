import { useId } from "react";
import { DEVICES } from "./assumptions";
import { Heading, Lead, Section, Small, Sub, Title } from "./parts";
import { type Now, number, some, stated, streets } from "./words";

type Assumed = NonNullable<Now["assumed"]>;

const month = (date: string) => {
  const [year, at] = date.split("-");
  return at ? `${at}/${year}` : date;
};
const cos = (value: number) => value.toLocaleString("de-DE", { minimumFractionDigits: 2 });

/** What the answers of most streets rest on, each with where it comes from. */
function lines(assumed: Assumed): [said: string, from: string][] {
  const {
    years,
    accept,
    voltage,
    growth,
    loading,
    medium_voltage: mv,
    feed_in,
    peak_shaving: shaving,
    reactive,
    tariff,
  } = assumed;
  const said: [string, string][] = [
    [
      `Jahre ${years.join(", ")}. Zugelassen: ${stated(accept)} der Zukünfte, die eine Grenze reißen.`,
      "Studie",
    ],
    [
      `Spannung ${stated(voltage.min)} bis ${stated(voltage.max)} der Nennspannung; ${
        loading
          ? `Trafo bis ${stated(loading.transformer)}, Kabel bis ${stated(loading.cable)} der Bemessung.`
          : "Trafo und Kabel bis 100 % der Bemessung."
      }`,
      loading ? `${loading.source}, Stand ${month(loading.date)}` : "Studie",
    ],
  ];
  for (const [key, name] of DEVICES) {
    const of = growth[key];
    if (!of) continue;
    const shares = Object.entries(of.share).map(([year, share]) => `${year} ${stated(share)}`);
    said.push([`${name}: ${shares.join(", ")} der Haushalte.`, `${of.source}, Stand ${month(of.date)}`]);
  }
  if (mv)
    said.push([
      `Mittelspannung ${stated(mv.winter)} an kalten Tagen, ${stated(mv.summer)} am klaren Tag.`,
      `${mv.source}, Stand ${month(mv.date)}`,
    ]);
  else said.push(["Mittelspannung, wie die Netzdatei sie gibt, zu jeder Zeit.", "Netzdatei"]);
  said.push(
    feed_in
      ? [
          `Neue Solaranlagen speisen höchstens ${stated(feed_in.solar)} ihrer Nennleistung ein${feed_in.years ? `, ${feed_in.years === 1 ? "ein Jahr" : `${feed_in.years} Jahre`} lang ab ihrem Bau` : ""}.`,
          `${feed_in.source}, Stand ${month(feed_in.date)}`,
        ]
      : ["Solaranlagen speisen alles ein, was der Haushalt nicht braucht.", "eigene Annahme"],
    ...(shaving
      ? [
          [
            `Spitzenkappung: Jede Solaranlage zählt mit höchstens ${stated(shaving.solar)} ihrer Modulleistung.`,
            `${shaving.source}, Stand ${month(shaving.date)}`,
          ] as [string, string],
        ]
      : []),
    reactive
      ? [
          `Neue Solaranlagen beziehen Blindleistung nach ${reactive.curve === "q_u" ? "Q(U) ab 1,03 der Nennspannung" : "cos φ(P)"}, bis cos φ ${cos(reactive.solar)} bei Nennleistung.`,
          `${reactive.source}, Stand ${month(reactive.date)}`,
        ]
      : ["Solaranlagen beziehen keine Blindleistung.", "eigene Annahme"],
  );
  if (tariff)
    said.push([
      `${stated(tariff.share)} der E-Autos warten auf ein günstiges Zeitfenster ab ${tariff.from} Uhr.`,
      `${tariff.source}, Stand ${month(tariff.date)}`,
    ]);
  said.push([
    assumed.four_wire
      ? "Vieradrig gerechnet, Spannungen gegen den Neutralleiter."
      : "Dreiadrig gerechnet, wie die Netzdatei es gibt.",
    "Studie",
  ]);
  return said;
}

/** The planning principles of the area: what most streets assume, the studies they follow, and
 * the streets that assume otherwise. Each is changed in its study. */
export function Assumptions({ now }: { now: Now }) {
  const { assumed, leaders, followers, others, others_total, all } = now;
  const rest = others_total - others.length;
  const id = useId();
  return (
    <>
      <Section aria-labelledby={id}>
        <Title id={id}>
          {!assumed
            ? "Noch keine Annahmen."
            : others_total
              ? `${streets(all - others_total)} ${all - others_total === 1 ? "rechnet" : "rechnen"} mit denselben Annahmen, ${number(others_total)} mit anderen.`
              : `Alle ${streets(all)} rechnen mit denselben Annahmen.`}
        </Title>
        <Lead>
          {assumed
            ? "Darauf beruht jede Antwort im Überblick und in der Liste."
            : "Sobald eine Straße gerechnet ist, steht hier, womit. Leg dazu ein Netz mit seiner Studie in den Ordner."}
        </Lead>
      </Section>
      {assumed && (
        <Section aria-labelledby="assumed-title">
          <Heading id="assumed-title">{others_total ? "Die meisten Straßen" : "Alle Straßen"}</Heading>
          <ul className="assumed mt-3 max-w-[62em]">
            {lines(assumed).map(([said, from]) => (
              <li key={said} className="border-b border-separator py-2">
                {said} <Small>{from}</Small>
              </li>
            ))}
          </ul>
        </Section>
      )}
      {assumed && followers === 0 && all > 1 && (
        <Section aria-labelledby="alone-title">
          <Heading id="alone-title">Jede Studie steht für sich</Heading>
          <Sub>
            Keine folgt einer anderen, deshalb gilt eine Änderung nur für ihre Straße. Soll eine für viele
            gelten, bekommen sie in ihrer Studie die Zeile <code>like = "Studie.toml"</code> statt eigener
            Annahmen. Neue Netze können beim Anlegen gleich einer Studie folgen.
          </Sub>
        </Section>
      )}
      {followers > 0 && leaders.length > 0 && (
        <Section aria-labelledby="leaders-title">
          <Heading id="leaders-title">Studien, denen andere folgen</Heading>
          <Sub>Hier wird geändert, was für alle gilt, die ihnen folgen; dann rechnen sie alle neu.</Sub>
          <ul className="grid list-disc gap-1 pl-5">
            {leaders.map(({ file, name }) => (
              <li key={file}>
                <a href={`/street/${encodeURIComponent(file)}`}>{name}</a>
              </li>
            ))}
          </ul>
        </Section>
      )}
      {others.length > 0 && (
        <Section aria-labelledby="others-title">
          <Heading id="others-title">Nicht mit denselben Annahmen</Heading>
          <Sub>
            {`Anderes Wachstum, andere Grenzen oder andere Jahre, ihr Platz in der Liste sagt deshalb weniger. ${some(others_total, "Studie", "Studien")}:`}
          </Sub>
          <ul className="grid list-disc gap-1 pl-5 [overflow-wrap:anywhere]">
            {others.map((file) => (
              <li key={file}>
                <a href={`/street/${encodeURIComponent(file)}`}>{file.replace(/\.toml$/, "")}</a>
              </li>
            ))}
            {rest > 0 && <li>{`und ${number(rest)} weitere`}</li>}
          </ul>
        </Section>
      )}
    </>
  );
}
