import { type Choice, withTime } from "./choice";
import { Button, Frame, Heading, Section, Small, Sub, TABLE, Tag } from "./parts";
import { euro, type Now, number, some, streets } from "./words";

type Part = { starts: Now["starts"]; choice: Choice; choose: (choice: Choice) => void };

/** In which year work has to begin. Without any lead time the list of missing figures says so. */
export function Starts({ starts, choice, choose }: Part) {
  if (!starts.some(({ year }) => year !== null)) return null;
  const now = new Date().getFullYear();
  return (
    <Section aria-labelledby="starts-title">
      <Heading id="starts-title">Wann muss es losgehen?</Heading>
      <Sub>
        Dieselben Maßnahmen im Jahr, in dem Planung und Bestellung beginnen müssen: vor der Inbetriebnahme um
        die längste Vorlaufzeit dessen, was gebaut wird. Ein Jahr öffnet seine Straßen.
      </Sub>
      <Frame>
        <table id="starts" aria-labelledby="starts-title" className={`${TABLE} tabular-nums`}>
          <thead>
            <tr>
              {["Beginn", "Straßen", "Kosten"].map((text) => (
                <th key={text} scope="col">
                  {text}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {starts.map(({ year, streets: count, decided, eur, no_cost }) => {
              const start = year ?? 0;
              const on = choice.start === start;
              return (
                <tr key={start}>
                  <th scope="row" className="whitespace-nowrap">
                    <Button aria-pressed={on} onClick={() => choose(withTime(choice, on ? {} : { start }))}>
                      {year ?? "unbekannt"}
                    </Button>
                    {year !== null && year <= now && (
                      <span className="ml-2">
                        <Tag tone={year < now ? "critical" : "soon"}>
                          {year < now ? "schon vorbei" : "dieses Jahr"}
                        </Tag>
                      </span>
                    )}
                  </th>
                  <td>
                    {streets(count)}
                    {decided > 0 && <Small>{number(decided)} beschlossen</Small>}
                  </td>
                  <td>
                    <span className="font-semibold">{eur ? euro(eur) : "–"}</span>
                    {no_cost > 0 && (
                      <Small>{some(no_cost, "Maßnahme", "Maßnahmen")} ohne bekannte Kosten</Small>
                    )}
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </Frame>
    </Section>
  );
}
