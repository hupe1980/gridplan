import { useEffect, useRef, useState } from "react";
import { Build, when } from "./Build";
import {
  type Choice,
  lastStreet,
  PAGE,
  query,
  readChoice,
  type State,
  stateOf,
  withState,
  withTime,
} from "./choice";
import { NewGrids } from "./NewGrids";
import { Mark, MarkAll, type Marking, Programme, useProgramme } from "./Programme";
import { Dot, Dots, Key, Note, perDot, toList } from "./parts";
import { useRead } from "./read";
import {
  about,
  areaAnswer,
  chosen,
  cost,
  euro,
  first,
  holds,
  lacks,
  type Now,
  number,
  percent,
  type Row,
  some,
  streets,
} from "./words";

export function AreaPage() {
  const [choice, setChoice] = useState(() => readChoice(location.search));
  const kept = query(choice);
  const { data, error, again } = useRead<Now>(`/api/v1/area${kept}`, (now) => now.waiting > 0);
  // While another choice is on its way, what was read last stays.
  const [shown, setShown] = useState<Now>();
  if (data && data !== shown) setShown(data);
  // The way back of the browser undoes a choice.
  useEffect(() => {
    const back = () => setChoice(readChoice(location.search));
    addEventListener("popstate", back);
    return () => removeEventListener("popstate", back);
  }, []);
  if (!shown) return <h1>{error ?? "Wird geöffnet …"}</h1>;
  const choose = (next: Choice) => {
    if (query(next) !== query(choice)) history.pushState(null, "", `/${query(next)}`);
    setChoice(next);
  };
  // What is chosen above the list brings the list into sight.
  const lead = (next: Choice) => {
    choose(next);
    toList();
  };
  const find = (text: string) => {
    const next = { ...choice, find: text, from: 0 };
    // Letters typed are one step, not one each.
    history[choice.find ? "replaceState" : "pushState"](null, "", `/${query(next)}`);
    setChoice(next);
  };
  return (
    <>
      <title>{`${shown.name} · gridplan`}</title>
      {(shown.all > 1 || choice.find) && (
        <p className="scope">
          <input
            type="search"
            aria-label="Straße oder Teil des Namens suchen"
            placeholder="Straße, Nummer oder Bezirk suchen"
            value={choice.find}
            onChange={(event) => find(event.target.value)}
          />
          {choice.find.trim() && (
            <span aria-live="polite">
              {`Alles auf dieser Seite gilt für ${number(shown.total)} von ${streets(shown.all)}.`}
            </span>
          )}
        </p>
      )}
      <Answer now={shown} choice={choice} error={error} />
      <NewGrids now={shown} again={again} />
      {shown.total > 0 && (
        <>
          <Years now={shown} choice={choice} choose={lead} />
          <Build periods={shown.build} choice={choice} choose={lead} />
          <Order now={shown} choice={choice} choose={choose} again={again} />
        </>
      )}
      <Open now={shown} />
    </>
  );
}

function Answer({ now, choice, error }: { now: Now; choice: Choice; error?: string }) {
  const { total, all, refused_total, unanswered, waiting, answering, seconds_left, trouble, first } = now;
  const known = all + refused_total;
  const empty = !known && !waiting;
  // Streets that were never answered would make a sentence about all of them wrong.
  const [title, because] = empty
    ? ["In diesem Ordner liegt noch keine Studie.", ""]
    : unanswered
      ? [`${number(known)} von ${streets(known + unanswered)} gerechnet …`, ""]
      : !total && all
        ? [`Keine Straße passt zu „${choice.find.trim()}“.`, ""]
        : areaAnswer(now);
  return (
    <section aria-label="Antwort">
      <h1>{title}</h1>
      {empty ? (
        <p className="lead">
          Leg ein Netz hinein und schreib mit <code>gridplan new netz.json</code> seine Studie. Die Antwort
          erscheint hier von selbst.
        </p>
      ) : (
        <p className="lead">
          {first && now.years.some((year) => year.first > 0) && (
            <>
              Zuerst: <a href={`/street/${encodeURIComponent(first.file)}`}>{first.name}</a>.{" "}
            </>
          )}
          {because}
        </p>
      )}
      {(error || trouble) && <Note>{error ?? `Der Ordner lässt sich nicht lesen: ${trouble?.de}`}</Note>}
      {waiting > 0 && (
        <Note>
          {`${streets(waiting)} ${waiting === 1 ? "wird" : "werden"} noch gerechnet${seconds_left ? `, ${about(seconds_left)}` : ""}.`}
          {answering && ` Gerade: ${answering.replace(/\.toml$/, "")}.`}
        </Note>
      )}
    </section>
  );
}

type Part = { now: Now; choice: Choice; choose: (choice: Choice) => void };

function Years({ now: { total, years }, choice, choose }: Part) {
  const each = perDot(total);
  return (
    <section aria-labelledby="when-title">
      <h2 id="when-title">Wie viele halten?</h2>
      <p className="sub">
        {each === 1 ? "Jeder Punkt ist eine Straße" : `Jeder Punkt steht für ${number(each)} Straßen`}, die
        dringendste zuerst. Ein Jahr zeigt unten die Straßen, die dann zum ersten Mal reißen. <Key />
      </p>
      <ol className="when">
        {years.map(({ year, broken, first, eur, no_cost, open }) => {
          const on = choice.year === year;
          return (
            <li key={year}>
              <button
                type="button"
                aria-pressed={on}
                disabled={!first}
                onClick={() => choose(withTime(choice, on ? {} : { year }))}
              >
                <strong>{year}</strong>
                <Dots total={total} broken={broken} />
                <span>
                  <b>{number(total - broken)}</b> von {number(total)} halten
                </span>
                <small>
                  {first
                    ? `${number(first)} neu: ${eur > 0 ? euro(eur) : "keine Kosten bekannt"}${no_cost && eur > 0 ? `, ${number(no_cost)} ohne bekannte Kosten` : ""}${open ? `, ${number(open)} ohne bekannte Lösung` : ""}`
                    : "nichts Neues"}
                </small>
              </button>
            </li>
          );
        })}
      </ol>
    </section>
  );
}

const STATES: [State, (last?: number) => string][] = [
  ["undecided", () => "Noch zu entscheiden"],
  ["decided", () => "Beschlossen"],
  ["unsolved", () => "Ohne bekannte Lösung"],
  ["holding", (last) => `Halten bis ${last}`],
];

function Order({ now, choice, choose, again }: Part & { again: () => void }) {
  const years = now.years.map(({ year }) => year);
  const state = stateOf(choice);
  const period = now.build.find(({ to }) => (to ?? 0) === choice.build);
  const time = choice.year
    ? `Reißen zuerst ${choice.year}`
    : choice.build === undefined
      ? undefined
      : `Bau ${period ? when(period) : `bis ${choice.build}`}`;
  const table = query({ ...choice, from: 0 });
  const programme = useProgramme(now, table, again);
  return (
    <section aria-labelledby="order-title">
      <div className="head">
        <h2 id="order-title">{query({ ...choice, from: 0 }) ? chosen(choice) : "Welche Straße zuerst?"}</h2>
        <a href={`/api/v1/area.csv${table}`} download>
          {table ? "Diese" : "Alle"} {number(now.found)} als Tabelle (CSV)
        </a>
      </div>
      <p className="sub">
        Die Prozente sagen, in wie vielen der möglichen Zukünfte die Straße eine Grenze reißt.
      </p>
      <div className="choice">
        {time && (
          <button
            type="button"
            aria-label={`${time}: aufheben`}
            aria-pressed
            onClick={() => choose(withTime(choice, {}))}
          >
            {time} <span aria-hidden="true">×</span>
          </button>
        )}
        <button type="button" aria-pressed={state === "any"} onClick={() => choose(withState(choice, "any"))}>
          Alle · {number(now.counts.any)}
        </button>
        {STATES.map(([one, name]) =>
          one !== "any" && (now.counts[one] > 0 || state === one) ? (
            <button
              key={one}
              type="button"
              aria-pressed={state === one}
              onClick={() => choose(withState(choice, one))}
            >
              {name(years.at(-1))} · {number(now.counts[one])}
            </button>
          ) : null,
        )}
      </div>
      <Programme of={programme} />
      {now.streets.length > 0 ? (
        <div className="frame">
          <table id="order" aria-labelledby="order-title">
            <thead>
              <tr>
                {programme.open && <MarkAll of={programme} />}
                {["Nr.", "Straße", ...years, "Zuerst", "Maßnahme"].map((text) => (
                  <th key={text} scope="col">
                    {text}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {now.streets.map((street) => (
                <StreetRow
                  key={street.file}
                  street={street}
                  years={years}
                  kept={query({ ...choice, from: 0 })}
                  programme={programme}
                />
              ))}
            </tbody>
          </table>
        </div>
      ) : (
        <p className="lead">Keine Straße passt dazu.</p>
      )}
      {now.found > PAGE && (
        <nav className="actions" aria-label="Seiten">
          <button
            type="button"
            disabled={choice.from === 0}
            onClick={() => choose({ ...choice, from: Math.max(0, choice.from - PAGE) })}
          >
            ← Davor
          </button>
          <span aria-live="polite">
            {number(now.from + 1)} bis {number(now.from + now.streets.length)} von {number(now.found)}
          </span>
          <button
            type="button"
            disabled={choice.from + PAGE >= now.found}
            onClick={() => choose({ ...choice, from: choice.from + PAGE })}
          >
            Danach →
          </button>
        </nav>
      )}
    </section>
  );
}

/** Scrolling to the last street happens once, not while somebody searches. */
let returned = false;

type Shown = { street: Row; years: number[]; kept: string; programme: Marking };

function StreetRow({ street, years, kept, programme }: Shown) {
  const { verdict, plan } = street;
  const row = useRef<HTMLTableRowElement>(null);
  const left = lastStreet() === street.file;
  // Somebody who comes back from a street finds the list where it was left.
  useEffect(() => {
    if (!left || returned) return;
    returned = true;
    row.current?.scrollIntoView({ block: "nearest" });
  }, [left]);
  const notes = [
    some(street.homes, "Haushalt", "Haushalte"),
    !verdict.settled && "knapp",
    street.hints > 0 && some(street.hints, "Auffälligkeit im Netz", "Auffälligkeiten im Netz"),
    !street.current && "wird neu gerechnet",
    left && "zuletzt geöffnet",
  ];
  return (
    <tr ref={row} className={left ? "left" : undefined}>
      {programme.open && <Mark street={street} of={programme} />}
      <td className="place">{number(street.place)}</td>
      <th scope="row">
        <a href={`/street/${encodeURIComponent(street.file)}${kept}`}>{street.name}</a>
        <small>{notes.filter(Boolean).join(" · ")}</small>
      </th>
      {years.map((year) => {
        const count = verdict.years.find((one) => one.year === year);
        const ok = holds(verdict, year);
        return (
          <td key={year} className="year" data-year={year}>
            {count ? (
              <>
                <Dot holds={ok} label={ok ? "hält" : "reißt"} /> {percent(count.broken / count.futures)}
              </>
            ) : (
              "–"
            )}
          </td>
        );
      })}
      <td className="first">{first(verdict, street.transformer)}</td>
      <td className="fix">
        {plan ? (
          <>
            {plan.name}
            <small>
              {plan.price
                ? cost({ ...plan, missing: null })
                : plan.work.cable || plan.work.transformer_kva !== null
                  ? "Kosten unbekannt"
                  : "baut nichts"}
              {plan.decided && ` · beschlossen, ab ${plan.year}`}
            </small>
            {lacks(plan).map((lack) => (
              <small key={lack}>{lack}</small>
            ))}
          </>
        ) : verdict.first_break ? (
          "keine bekannt"
        ) : (
          "nicht nötig"
        )}
      </td>
    </tr>
  );
}

/** What the list above does not say. */
function Open({ now: { refused, refused_total, others, others_total } }: { now: Now }) {
  const more = (total: number, named: unknown[]) =>
    total > named.length ? ` und ${number(total - named.length)} weitere` : "";
  return (
    <>
      {refused.length > 0 && (
        <section id="refused" aria-labelledby="refused-title">
          <h2 id="refused-title">Ohne Antwort</h2>
          <p className="sub">
            {streets(refused_total)}, oben nicht mitgezählt. Wie es um sie steht, ist offen.
          </p>
          <ul>
            {refused.map(({ file, problems }) => (
              <li key={file}>
                <a href={`/street/${encodeURIComponent(file)}`}>{file}</a>
                {problems.map(({ place, message }) => (
                  <small key={place.de + message.de}>{`${place.de}: ${message.de}`}</small>
                ))}
              </li>
            ))}
          </ul>
          {refused_total > refused.length && <p>{more(refused_total, refused)}</p>}
        </section>
      )}
      {others.length > 0 && (
        <section aria-labelledby="others-title">
          <h2 id="others-title">Nicht mit denselben Annahmen</h2>
          <p className="sub">
            {`Anderes Wachstum, andere Grenzen oder andere Jahre, ihr Platz sagt deshalb weniger: ${others.join(", ")}${more(others_total, others)}.`}
          </p>
        </section>
      )}
    </>
  );
}
