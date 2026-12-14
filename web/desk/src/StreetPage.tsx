import { useEffect, useState } from "react";
import { openStreet, PAGE, query, readChoice } from "./choice";
import { Decision } from "./Decision";
import { Bar, Dot, Key, Note, Problems } from "./parts";
import { useRead } from "./read";
import { StudyForm } from "./StudyForm";
import { useStudy } from "./study";
import {
  chosen,
  cost,
  euro,
  measures,
  month,
  number,
  type Outcome,
  percent,
  type Street,
  streetAnswer,
} from "./words";

export function StreetPage({ file }: { file: string }) {
  const url = `/api/v1/streets/${encodeURIComponent(file)}`;
  const choice = readChoice(location.search);
  const kept = query(choice);
  const { data, error, again } = useRead<Street>(url + kept, (street) => !street.current);
  useEffect(() => openStreet(file), [file]);
  const bar = <Bar here="streets" kept={query({ ...choice, from: 0 })} />;
  if (!data)
    return (
      <>
        {bar}
        <main>
          <h1>{error ?? "Wird geöffnet …"}</h1>
        </main>
      </>
    );
  const { outcome, current } = data;
  // The way back leads to the page of the list this street is on.
  const from = data.place === null ? 0 : Math.floor((data.place - 1) / PAGE) * PAGE;
  const name = String(outcome?.study.name || file.replace(/\.toml$/, ""));
  const [title, because] = outcome
    ? streetAnswer(outcome)
    : data.problems.length
      ? ["Diese Studie hat keine Antwort.", "Sieh nach, was an ihr oder am Netz nicht stimmt."]
      : ["Wird zum ersten Mal gerechnet …", ""];
  return (
    <>
      <title>{`${name} · gridplan`}</title>
      {bar}
      <main>
        <section aria-label="Antwort">
          <nav className="crumb" aria-label="Straßen">
            <p>
              <a href={`/streets${query({ ...choice, from })}`}>{chosen(choice)}</a> / {name}
            </p>
            {(data.before || data.after) && (
              <p>
                <Next to={data.before} kept={kept} word="← Davor" />
                <span>
                  {data.place === null
                    ? `nicht mehr dabei, noch ${number(data.found)}`
                    : `${number(data.place)} von ${number(data.found)}`}
                </span>
                <Next to={data.after} kept={kept} word="Danach →" />
              </p>
            )}
          </nav>
          <h1>{title}</h1>
          <p className="lead">{because}</p>
          {error && <Note>{error}</Note>}
          {!current && outcome && (
            <Note>Die Dateien sind neuer als diese Antwort. Sie wird gerade neu gerechnet.</Note>
          )}
          <Problems of={data.problems} />
          {outcome && (
            <p>
              <a className="button" href={`${url}/report`} target="_blank" rel="noreferrer">
                Bericht öffnen
              </a>
            </p>
          )}
        </section>
        <Studied street={data} kept={kept} saved={again} />
      </main>
    </>
  );
}

/** What can be changed: the decision and the assumptions, both in one file. */
function Studied({ street, kept, saved }: { street: Street; kept: string; saved: () => void }) {
  const editing = useStudy(street, saved);
  // The fix somebody is about to decide.
  const [fix, setFix] = useState<string>();
  return (
    <>
      {street.outcome && (
        <>
          <Fixes outcome={street.outcome} take={street.read_only ? undefined : setFix} />
          <Decision
            street={street}
            outcome={street.outcome}
            editing={editing}
            fix={fix}
            take={setFix}
            next={street.after && <Next to={street.after} kept={kept} word="Nächste Straße →" button />}
          />
        </>
      )}
      <StudyForm street={street} editing={editing} />
    </>
  );
}

type Neighbour = NonNullable<Street["after"]>;

/** The street before or after this one in the list somebody came from. */
type Way = { to: Neighbour | null; kept: string; word: string; button?: boolean };

function Next({ to, kept, word, button }: Way) {
  if (!to) return null;
  return (
    <a
      className={button ? "button" : undefined}
      href={`/street/${encodeURIComponent(to.file)}${kept}`}
      title={to.name}
    >
      {word}
    </a>
  );
}

function Fixes({ outcome, take }: { outcome: Outcome; take?: (fix: string) => void }) {
  const { prices, decision } = outcome.study;
  const rates = prices && [
    prices.cable_m !== undefined && `${euro(prices.cable_m)} je Meter Kabel`,
    ...Object.entries(prices.transformer ?? {}).map(([kva, eur]) => `Trafo ${kva} kVA ${euro(eur)}`),
    prices.regulated !== undefined && `Regelung ${euro(prices.regulated)}`,
  ];
  return (
    <section aria-labelledby="fixes-title">
      <h2 id="fixes-title">Was hält wie lange?</h2>
      <p className="sub">
        In wie vielen der möglichen Zukünfte eine Grenze reißt. Der Bericht zeigt jede einzelne. <Key />
      </p>
      <div className="frame">
        <table id="order" aria-labelledby="fixes-title">
          <thead>
            <tr>
              {["Maßnahme", ...outcome.verdict.years.map(({ year }) => year), "Hält bis"].map((text) => (
                <th key={text} scope="col">
                  {text}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {[undefined, ...outcome.fixes].map((fixed) => {
              const { fix, verdict } = fixed ?? { verdict: outcome.verdict };
              const idle = fixed?.left_out;
              return (
                <tr key={fix?.name ?? ""}>
                  <th scope="row">
                    {fix?.name ?? "Ohne Maßnahme"}
                    {fixed && !idle && <small>{measures(fixed.fix, fixed.work)}</small>}
                    {fixed && !idle && <small>{cost(fixed)}</small>}
                    {fix && fix.name === decision?.fix && (
                      <span className="tag">beschlossen, ab {decision.year}</span>
                    )}
                    {fix?.limit_14a && <span className="tag">Brücke: Die Ausbaupflicht bleibt</span>}
                    {fix && fix.name === outcome.cheapest && <span className="tag">am günstigsten</span>}
                    {fix && fix.name === outcome.longest && <span className="tag">hält am längsten</span>}
                  </th>
                  {idle && (
                    <td className="idle" colSpan={verdict.years.length + 1}>
                      <b>Bewirkt hier nichts.</b> {idle.de}
                    </td>
                  )}
                  {(idle ? [] : verdict.years).map(({ year, broken, futures, state }) => (
                    <td key={year} className="year" data-year={year}>
                      <Dot holds={state !== "breaks"} label={state === "breaks" ? "reißt" : "hält"} />{" "}
                      {percent(broken / futures)}
                      {state === "open" && <small>knapp</small>}
                    </td>
                  ))}
                  {!idle && (
                    <td className="first">
                      <b>{verdict.until ?? "nicht"}</b>
                      {fix && take && fix.name !== decision?.fix && (
                        <button
                          type="button"
                          className="take"
                          aria-label={`${fix.name} beschließen`}
                          onClick={() => take(fix.name)}
                        >
                          Beschließen
                        </button>
                      )}
                    </td>
                  )}
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
      {prices && (
        <p className="sub">
          Preise: {rates?.filter(Boolean).join(", ")} ({prices.source}, Stand {month(prices.date)}). Was an
          einer Maßnahme selbst als Kosten steht, geht vor.
        </p>
      )}
    </section>
  );
}
