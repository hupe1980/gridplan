import { type Choice, withTime } from "./choice";
import { Button, Frame, Heading, Section, Small, Sub, TABLE } from "./parts";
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
    <Section aria-labelledby="build-title">
      <Heading id="build-title">Was muss gebaut werden?</Heading>
      <Sub>
        Je Straße die beschlossene Maßnahme, sonst die günstigste, die hält. Ein Zeitraum öffnet seine
        Straßen. Kosten stehen hier im Jahr der Inbetriebnahme, oben im Jahr, in dem die Straße reißt.
        Mittelspannung, Hausanschlüsse und der Ersatz alter Anlagen fehlen.
      </Sub>
      <Frame>
        <table id="build" aria-labelledby="build-title" className={`${TABLE} tabular-nums`}>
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
                period.short > 0 &&
                  `${streets(period.short)}, deren Maßnahme nicht bis zum letzten Jahr reicht`,
              ].filter(Boolean);
              return (
                <tr key={build}>
                  <th scope="row" className="whitespace-nowrap">
                    <Button aria-pressed={on} onClick={() => choose(withTime(choice, on ? {} : { build }))}>
                      {when(period)}
                    </Button>
                  </th>
                  <td>
                    {streets(period.streets)}
                    {period.decided > 0 && <Small>{number(period.decided)} beschlossen</Small>}
                  </td>
                  <td data-what="Trafos">
                    {sizes
                      .map(([kva, count]) => `${number(count)} × ${number(Number(kva))} kVA`)
                      .join(", ") || "–"}
                    {period.regulated > 0 && <Small>{number(period.regulated)} regelbar</Small>}
                    {period.transformer_eur > 0 && <Small>{euro(period.transformer_eur)}</Small>}
                    {period.unpriced_transformers > 0 && (
                      <Small>{number(period.unpriced_transformers)} davon ohne bekannte Kosten</Small>
                    )}
                  </td>
                  <td data-what="Kabel">
                    {period.cable_m ? length(period.cable_m) : "–"}
                    {period.cable_eur > 0 && <Small>{euro(period.cable_eur)}</Small>}
                    {period.unpriced_cable_m > 0 && (
                      <Small>{length(period.unpriced_cable_m)} davon ohne bekannte Kosten</Small>
                    )}
                  </td>
                  <td data-what="Zusammen">
                    <span className="font-semibold">{eur ? euro(eur) : "–"}</span>
                    {period.other_eur > 0 && (
                      <Small>davon {euro(period.other_eur)} weder Trafo noch Kabel</Small>
                    )}
                    {period.turned > 0 && (
                      <Small>darin {number(period.turned)} gedrehte Hausanschlüsse</Small>
                    )}
                  </td>
                  <td data-what="Fehlt darin">{gaps.join(", ") || "nichts"}</td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </Frame>
    </Section>
  );
}
