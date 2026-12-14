import { DEVICES } from "./assumptions";
import { type Now, number, percent, some, streets } from "./words";

type Assumed = NonNullable<Now["assumed"]>;

const month = (date: string) => {
  const [year, at] = date.split("-");
  return at ? `${at}/${year}` : date;
};
const cos = (value: number) => value.toLocaleString("de-DE", { minimumFractionDigits: 2 });

/** What the answers of most streets rest on, each with where it comes from. */
function lines(assumed: Assumed): [said: string, from: string][] {
  const { years, accept, voltage, growth, loading, medium_voltage: mv, feed_in, reactive, tariff } = assumed;
  const said: [string, string][] = [
    [
      `Jahre ${years.join(", ")}. Zugelassen: ${percent(accept)} der Zukünfte, die eine Grenze reißen.`,
      "Studie",
    ],
    [
      `Spannung ${percent(voltage.min)} bis ${percent(voltage.max)} der Nennspannung; ${
        loading
          ? `Trafo bis ${percent(loading.transformer)}, Kabel bis ${percent(loading.cable)} der Bemessung.`
          : "Trafo und Kabel bis 100 % der Bemessung."
      }`,
      loading ? `${loading.source}, Stand ${month(loading.date)}` : "Studie",
    ],
  ];
  for (const [key, name] of DEVICES) {
    const of = growth[key];
    if (!of) continue;
    const shares = Object.entries(of.share).map(([year, share]) => `${year} ${percent(share)}`);
    said.push([`${name}: ${shares.join(", ")} der Haushalte.`, `${of.source}, Stand ${month(of.date)}`]);
  }
  if (mv)
    said.push([
      `Mittelspannung ${percent(mv.winter)} an kalten Tagen, ${percent(mv.summer)} am klaren Tag.`,
      `${mv.source}, Stand ${month(mv.date)}`,
    ]);
  else said.push(["Mittelspannung, wie die Netzdatei sie gibt, zu jeder Zeit.", "Netzdatei"]);
  said.push(
    feed_in
      ? [
          `Neue Solaranlagen speisen höchstens ${percent(feed_in.solar)} ihrer Nennleistung ein${feed_in.years ? `, ${feed_in.years === 1 ? "ein Jahr" : `${feed_in.years} Jahre`} lang ab ihrem Bau` : ""}.`,
          `${feed_in.source}, Stand ${month(feed_in.date)}`,
        ]
      : ["Solaranlagen speisen alles ein, was der Haushalt nicht braucht.", "eigene Annahme"],
    reactive
      ? [
          `Neue Solaranlagen beziehen Blindleistung nach ${reactive.curve === "q_u" ? "Q(U) ab 1,03 der Nennspannung" : "cos φ(P)"}, bis cos φ ${cos(reactive.solar)} bei Nennleistung.`,
          `${reactive.source}, Stand ${month(reactive.date)}`,
        ]
      : ["Solaranlagen beziehen keine Blindleistung.", "eigene Annahme"],
  );
  if (tariff)
    said.push([
      `${percent(tariff.share)} der E-Autos warten auf ein günstiges Zeitfenster ab ${tariff.from} Uhr.`,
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
  const { assumed, leaders, others, others_total, all } = now;
  const rest = others_total - others.length;
  return (
    <>
      <section aria-label="Antwort">
        <h1>
          {!assumed
            ? "Noch keine Annahmen."
            : others_total
              ? `${streets(all - others_total)} ${all - others_total === 1 ? "rechnet" : "rechnen"} mit denselben Annahmen, ${number(others_total)} mit anderen.`
              : `Alle ${streets(all)} rechnen mit denselben Annahmen.`}
        </h1>
        <p className="lead">
          Darauf beruht jede Antwort im Überblick und in der Liste. Geändert wird eine Annahme in der Studie,
          der die Straßen folgen; dann rechnen alle neu.
        </p>
      </section>
      {assumed && (
        <section aria-labelledby="assumed-title">
          <h2 id="assumed-title">{others_total ? "Die meisten Straßen" : "Alle Straßen"}</h2>
          <ul className="assumed">
            {lines(assumed).map(([said, from]) => (
              <li key={said}>
                {said} <small>{from}</small>
              </li>
            ))}
          </ul>
        </section>
      )}
      {leaders.length > 0 && (
        <section aria-labelledby="leaders-title">
          <h2 id="leaders-title">Studien, denen andere folgen</h2>
          <p className="sub">Hier wird geändert, was für alle gilt, die ihnen folgen.</p>
          <ul>
            {leaders.map(({ file, name }) => (
              <li key={file}>
                <a href={`/street/${encodeURIComponent(file)}`}>{name}</a>
              </li>
            ))}
          </ul>
        </section>
      )}
      {others.length > 0 && (
        <section aria-labelledby="others-title">
          <h2 id="others-title">Nicht mit denselben Annahmen</h2>
          <p className="sub">
            {`Anderes Wachstum, andere Grenzen oder andere Jahre, ihr Platz in der Liste sagt deshalb weniger. ${some(others_total, "Studie", "Studien")}:`}
          </p>
          <ul>
            {others.map((file) => (
              <li key={file}>
                <a href={`/street/${encodeURIComponent(file)}`}>{file.replace(/\.toml$/, "")}</a>
              </li>
            ))}
            {rest > 0 && <li>{`und ${number(rest)} weitere`}</li>}
          </ul>
        </section>
      )}
    </>
  );
}
