import { type Choice, withTime } from "./choice";
import { euro, length, number, type Period, some, streets } from "./words";

export const when = ({ from, to }: Pick<Period, "from" | "to">) => {
  if (to === null) return `nach ${(from ?? 1) - 1}`;
  if (from === null) return `bis ${to}`;
  return from === to ? String(to) : `${from} bis ${to}`;
};

type Part = { periods: Period[]; choice: Choice; choose: (choice: Choice) => void };

/** What has to be built in each period, stations and lines apart as in network expansion plans. */
export function Build({ periods, choice, choose }: Part) {
  if (!periods.length) return null;
  return (
    <section aria-labelledby="build-title">
      <h2 id="build-title">Was muss gebaut werden?</h2>
      <p className="sub">
        Je Straße die beschlossene Maßnahme, sonst die günstigste, die hält. Ein Zeitraum zeigt unten seine
        Straßen. Mittelspannung, Hausanschlüsse und der Ersatz alter Anlagen fehlen.
      </p>
      <div className="frame">
        <table id="build" aria-labelledby="build-title">
          <thead>
            <tr>
              {["Zeitraum", "Straßen", "Trafos", "Zweites Kabel", "Zusammen", "Fehlt darin"].map((text) => (
                <th key={text} scope="col">
                  {text}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {periods.map((period) => {
              const build = period.to ?? 0;
              const on = choice.build === build;
              const sizes = Object.entries(period.transformers).sort(([a], [b]) => Number(a) - Number(b));
              const eur = period.cable_eur + period.transformer_eur + period.other_eur;
              const gaps = [
                period.no_length > 0 && `${number(period.no_length)} Kabel unbekannter Länge`,
                period.no_cost > 0 && `${some(period.no_cost, "Maßnahme", "Maßnahmen")} ohne bekannte Kosten`,
                period.open > 0 && `${streets(period.open)} ohne bekannte Lösung`,
              ].filter(Boolean);
              return (
                <tr key={build}>
                  <th scope="row">
                    <button
                      type="button"
                      aria-pressed={on}
                      onClick={() => choose(withTime(choice, on ? {} : { build }))}
                    >
                      {when(period)}
                    </button>
                  </th>
                  <td>
                    {streets(period.streets)}
                    {period.decided > 0 && <small>{number(period.decided)} beschlossen</small>}
                  </td>
                  <td data-what="Trafos">
                    {sizes
                      .map(([kva, count]) => `${number(count)} × ${number(Number(kva))} kVA`)
                      .join(", ") || "–"}
                    {period.regulated > 0 && <small>{number(period.regulated)} regelbar</small>}
                    {period.transformer_eur > 0 && <small>{euro(period.transformer_eur)}</small>}
                  </td>
                  <td data-what="Kabel">
                    {period.cable_m ? length(period.cable_m) : "–"}
                    {period.cable_eur > 0 && <small>{euro(period.cable_eur)}</small>}
                  </td>
                  <td data-what="Zusammen">
                    <b>{eur ? euro(eur) : "–"}</b>
                    {period.other_eur > 0 && <small>{euro(period.other_eur)} davon nicht aufgeteilt</small>}
                  </td>
                  <td data-what="Fehlt darin">{gaps.join(", ") || "nichts"}</td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </section>
  );
}
