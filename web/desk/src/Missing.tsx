import { ALL, type Choice, query } from "./choice";
import { Frame, Heading, Section, Small, Sub, TABLE } from "./parts";
import { type Now, streets } from "./words";

type Part = { missing: Now["missing"]; choose: (choice: Choice) => void };

/** Every figure that keeps something unknown, once, with the way to its streets. */
export function Missing({ missing, choose }: Part) {
  if (!missing.length) return null;
  return (
    <Section aria-labelledby="missing-title">
      <Heading id="missing-title">Welche Angaben fehlen?</Heading>
      <Sub>
        Diese Straßen sind gerechnet. Was hier fehlt, lässt Kosten, Beginn oder ein Urteil offen. Die Zahl
        öffnet die Straßen, denen es fehlt.
      </Sub>
      <Frame>
        <table id="missing" aria-labelledby="missing-title" className={TABLE}>
          <thead>
            <tr>
              {["Was fehlt", "Straßen", "Wo ergänzen"].map((text) => (
                <th key={text} scope="col">
                  {text}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {missing.map(({ entry, de, streets: count, study }) => {
              const next = { ...ALL, missing: entry };
              const [open, what] = de.split(/: (.*)/);
              return (
                <tr key={entry}>
                  <th scope="row" className="[overflow-wrap:anywhere]">
                    {what ?? de}
                    {what && <Small>{open}</Small>}
                  </th>
                  <td className="whitespace-nowrap tabular-nums">
                    <a
                      href={`/streets${query(next)}`}
                      onClick={(event) => {
                        if (event.metaKey || event.ctrlKey || event.shiftKey) return;
                        event.preventDefault();
                        choose(next);
                      }}
                    >
                      {streets(count)}
                    </a>
                  </td>
                  <td className="[overflow-wrap:anywhere]">
                    {entry.startsWith("grid.") ? (
                      "in den Netzdateien"
                    ) : study ? (
                      <>
                        <a href={`/street/${encodeURIComponent(study)}`}>{study}</a>
                        {count > 1 && <Small>Gilt für alle, die selbst nichts angeben.</Small>}
                      </>
                    ) : (
                      "in den Studien der Straßen"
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
