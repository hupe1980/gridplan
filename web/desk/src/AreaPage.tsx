import { useEffect, useId, useRef, useState } from "react";
import { Assumptions } from "./AssumedPage";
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
import { Icon } from "./design/Icon";
import { Missing } from "./Missing";
import { NewGrids } from "./NewGrids";
import { Mark, MarkAll, type Marking, Programme, useProgramme } from "./Programme";
import {
  Bar,
  Button,
  Dot,
  Dots,
  Failed,
  Frame,
  Heading,
  Key,
  Lead,
  Loading,
  Note,
  PATHS,
  Page,
  perDot,
  Section,
  Small,
  Sub,
  TABLE,
  Title,
  type View,
  viewOf,
} from "./parts";
import { useRead } from "./read";
import { Starts } from "./Starts";
import {
  about,
  areaAnswer,
  builds,
  chosen,
  cost,
  euro,
  first,
  holds,
  lacks,
  month,
  type Now,
  named,
  number,
  percent,
  type Row,
  some,
  streets,
} from "./words";

export function AreaPage({ view: first }: { view: View }) {
  const [choice, setChoice] = useState(() => readChoice(location.search));
  const [view, setView] = useState(first);
  const kept = query(choice);
  const { data, error, again } = useRead<Now>(`/api/v1/area${kept}`, (now) => now.waiting > 0);
  // While another choice is on its way, what was read last stays.
  const [shown, setShown] = useState<Now>();
  if (data && data !== shown) setShown(data);
  // The way back of the browser undoes a choice, and a change of place.
  useEffect(() => {
    const back = () => {
      setChoice(readChoice(location.search));
      setView(viewOf(location.pathname) ?? "overview");
    };
    addEventListener("popstate", back);
    return () => removeEventListener("popstate", back);
  }, []);
  const move = (to: View, next: Choice, replace = false) => {
    const path = PATHS[to] + query(next);
    if (path !== location.pathname + location.search)
      history[replace ? "replaceState" : "pushState"](null, "", path);
    if (to !== view) scrollTo({ top: 0 });
    setView(to);
    setChoice(next);
  };
  const choose = (next: Choice) => move(view, next);
  // The last page went away, such as by deciding all its streets: the one before it is the last now.
  const lost = data !== undefined && data.found > 0 && choice.from >= data.found;
  // biome-ignore lint/correctness/useExhaustiveDependencies: moves once when a page is lost
  useEffect(() => {
    if (lost && data) move(view, { ...choice, from: Math.floor((data.found - 1) / PAGE) * PAGE }, true);
  }, [lost]);
  // A year or a period chosen in the overview opens its streets.
  const lead = (next: Choice) => move("streets", next);
  // Letters typed are one step, not one each; a search finds streets.
  const find = (text: string) =>
    move(
      view === "open" || view === "assumptions" ? "streets" : view,
      { ...choice, find: text, from: 0 },
      Boolean(choice.find),
    );
  const go = (to: View) => move(to, { ...choice, from: to === "streets" ? choice.from : 0 });
  const bar = (
    <Bar
      here={view}
      kept={query({ ...choice, from: 0 })}
      go={go}
      counts={shown && { streets: shown.total, open: shown.grids_total + shown.refused_total }}
      find={{
        value: choice.find,
        set: find,
        scope: shown && choice.find.trim() ? `${number(shown.total)} von ${streets(shown.all)}` : undefined,
      }}
    />
  );
  if (!shown)
    return (
      <>
        {bar}
        <Page>
          {error ? (
            <Failed
              what={error}
              next="Sieh nach, ob gridpland läuft. Die Seite fragt alle fünf Sekunden von selbst wieder."
            />
          ) : (
            <Loading title="Wird geöffnet …" />
          )}
        </Page>
      </>
    );
  const names = { overview: "Überblick", streets: "Straßen", open: "Zu klären", assumptions: "Annahmen" };
  return (
    <>
      <title>{`${names[view]} · ${shown.name} · gridplan`}</title>
      {bar}
      <Page>
        {view === "overview" && (
          <>
            <Answer now={shown} choice={choice} error={error} go={go} />
            {shown.total > 0 && (
              <>
                <Years now={shown} choice={choice} choose={lead} />
                <Build periods={shown.build} choice={choice} choose={lead} />
                <Starts starts={shown.starts} choice={choice} choose={lead} />
              </>
            )}
          </>
        )}
        {view === "streets" &&
          (shown.total > 0 ? (
            <Order now={shown} choice={choice} choose={choose} again={again} />
          ) : (
            <Answer now={shown} choice={choice} error={error} go={go} />
          ))}
        {view === "open" && <Open now={shown} again={again} choose={lead} />}
        {view === "assumptions" && <Assumptions now={shown} />}
      </Page>
    </>
  );
}

export function Answer({
  now,
  choice,
  error,
  go,
}: {
  now: Now;
  choice: Choice;
  error?: string;
  go: (view: View) => void;
}) {
  const { total, all, refused_total, unanswered, waiting, answering, seconds_left, trouble, first, next } =
    now;
  const known = all + refused_total;
  const empty = !known && !waiting;
  // Streets that were never answered would make a sentence about all of them wrong.
  const id = useId();
  const [title, because] = empty
    ? ["In diesem Ordner liegt noch keine Studie.", ""]
    : unanswered
      ? [`${number(known)} von ${streets(known + unanswered)} gerechnet …`, ""]
      : !total && all
        ? [`Keine Straße passt zu „${choice.find.trim()}“.`, ""]
        : areaAnswer(now);
  return (
    <Section aria-labelledby={id}>
      <Title id={id}>{title}</Title>
      {empty ? (
        <Lead>
          Leg ein Netz hinein und schreib mit <code>gridplan new netz.json</code> seine Studie. Die Antwort
          erscheint hier von selbst.
        </Lead>
      ) : (
        <Lead>
          {first && now.years.some((year) => year.first > 0) && (
            <>
              Zuerst: <a href={`/street/${encodeURIComponent(first.file)}`}>{first.name}</a>.{" "}
            </>
          )}
          {next && next.file !== first?.file && (
            <>
              Als Nächstes zu entscheiden:{" "}
              <a href={`/street/${encodeURIComponent(next.file)}`}>{next.name}</a>.{" "}
            </>
          )}
          {because}
        </Lead>
      )}
      {now.grids_total + refused_total > 0 && (
        <Note tone="info">
          {`${some(now.grids_total + refused_total, "Datei wartet", "Dateien warten")} auf eine Klärung und ${now.grids_total + refused_total === 1 ? "ist" : "sind"} hier nicht mitgezählt. `}
          <a
            href={`/open${query({ ...choice, from: 0 })}`}
            onClick={(event) => {
              event.preventDefault();
              go("open");
            }}
          >
            Zu klären
          </a>
        </Note>
      )}
      {(error || trouble) && (
        <Note tone="critical">
          {error
            ? `${error} Was hier steht, ist der Stand von vorhin; die Seite fragt von selbst wieder.`
            : `Der Ordner lässt sich nicht lesen: ${trouble?.de}`}
        </Note>
      )}
      {waiting > 0 && (
        <Note tone="info">
          {`${streets(waiting)} ${waiting === 1 ? "wird" : "werden"} noch gerechnet${seconds_left ? `, ${about(seconds_left)}` : ""}.`}
          {answering && ` Gerade: ${answering.replace(/\.toml$/, "")}.`}
        </Note>
      )}
    </Section>
  );
}

export type Part = { now: Now; choice: Choice; choose: (choice: Choice) => void };

export function Years({ now: { total, years }, choice, choose }: Part) {
  const each = perDot(total);
  return (
    <Section aria-labelledby="when-title">
      <Heading id="when-title">Wie viele halten?</Heading>
      <Sub>
        {each === 1 ? "Jeder Punkt ist eine Straße" : `Jeder Punkt steht für ${number(each)} Straßen`}, die
        dringendste zuerst. Ein Jahr öffnet die Straßen, die dann zum ersten Mal reißen. <Key />
      </Sub>
      <ol className="when grid grid-cols-2 gap-3 sm:grid-cols-[repeat(auto-fit,minmax(10rem,1fr))] sm:gap-4">
        {years.map(({ year, broken, first, eur, no_cost, open }) => {
          const on = choice.year === year;
          return (
            <li key={year} className="rounded-panel border border-separator bg-surface">
              <button
                type="button"
                aria-pressed={on}
                disabled={!first}
                className="flex size-full cursor-pointer flex-col items-start rounded-panel p-4 text-left transition-colors hover:enabled:bg-fill disabled:cursor-default aria-pressed:outline-2 aria-pressed:outline-accent"
                onClick={() => choose(withTime(choice, on ? {} : { year }))}
              >
                <span className="text-title3 font-semibold tabular-nums">{year}</span>
                <Dots total={total} broken={broken} />
                <span>
                  <span className="font-semibold tabular-nums">{number(total - broken)}</span> von{" "}
                  {number(total)} halten
                </span>
                <small className="mt-0.5 text-callout text-text-2">
                  {first
                    ? `${number(first)} neu: ${eur > 0 ? euro(eur) : "keine Kosten bekannt"}${no_cost && eur > 0 ? `, ${number(no_cost)} ohne bekannte Kosten` : ""}${open ? `, ${number(open)} ohne bekannte Lösung` : ""}`
                    : "nichts Neues"}
                </small>
              </button>
            </li>
          );
        })}
      </ol>
    </Section>
  );
}

const STATES: [State, (last?: number) => string][] = [
  ["undecided", () => "Noch zu entscheiden"],
  ["decided", () => "Beschlossen"],
  ["short", () => "Beschluss reicht nicht"],
  ["unsolved", () => "Ohne bekannte Lösung"],
  ["holding", (last) => `Halten bis ${last}`],
];

export function Order({ now, choice, choose, again }: Part & { again: () => void }) {
  const years = now.years.map(({ year }) => year);
  const state = stateOf(choice);
  const period = now.build.find(({ to }) => (to ?? 0) === choice.build);
  const time = choice.year
    ? `Reißen zuerst ${choice.year}`
    : choice.start !== undefined
      ? `Beginn ${choice.start || "unbekannt"}`
      : choice.build === undefined
        ? undefined
        : `Bau ${period ? when(period) : `bis ${choice.build}`}`;
  const table = query({ ...choice, from: 0 });
  const programme = useProgramme(now, table, again);
  return (
    <Section aria-labelledby="order-title">
      <div className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
        <Title id="order-title" className="scroll-mt-20">
          {query({ ...choice, from: 0 }) ? chosen(choice) : "Welche Straße zuerst?"}
        </Title>
        <a href={`/api/v1/area.csv${table}`} download className="inline-flex items-center gap-1.5">
          <Icon name="download" />
          {table ? "Diese" : "Alle"} {number(now.found)} als Tabelle (CSV)
        </a>
      </div>
      <Sub>Die Prozente sagen, in wie vielen der möglichen Zukünfte die Straße eine Grenze reißt.</Sub>
      <div className="mb-4 flex flex-wrap gap-2">
        {time && (
          <Button aria-label={named.lift(time)} aria-pressed onClick={() => choose(withTime(choice, {}))}>
            {time} <Icon name="close" size={14} />
          </Button>
        )}
        {choice.missing && (
          <Button
            aria-label={named.lift(`Es fehlt ${choice.missing}`)}
            aria-pressed
            onClick={() => choose({ ...choice, missing: undefined, from: 0 })}
          >
            Es fehlt {choice.missing} <Icon name="close" size={14} />
          </Button>
        )}
        <Button aria-pressed={state === "any"} onClick={() => choose(withState(choice, "any"))}>
          {time || choice.missing ? "Alle davon" : "Alle"} · {number(now.counts.any)}
        </Button>
        {STATES.map(([one, name]) =>
          // Streets that hold have no year to break in: beside a year or a period that chip would drop it.
          one !== "any" && (now.counts[one] > 0 || state === one) && !(time && one === "holding") ? (
            <Button key={one} aria-pressed={state === one} onClick={() => choose(withState(choice, one))}>
              {name(years.at(-1))} · {number(now.counts[one])}
            </Button>
          ) : null,
        )}
      </div>
      <Programme of={programme} />
      {now.streets.length > 0 ? (
        <Frame>
          <table id="order" aria-labelledby="order-title" className={TABLE}>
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
        </Frame>
      ) : (
        <Lead>Keine Straße passt dazu. Nimm einen Filter zurück oder such nach etwas anderem.</Lead>
      )}
      {now.found > PAGE && (
        <nav className="mt-4 flex flex-wrap items-center gap-3" aria-label={named.pages}>
          <Button
            disabled={choice.from === 0}
            onClick={() => choose({ ...choice, from: Math.max(0, choice.from - PAGE) })}
          >
            <Icon name="back" size={14} /> Davor
          </Button>
          <span aria-live="polite" className="tabular-nums">
            {number(now.from + 1)} bis {number(now.from + now.streets.length)} von {number(now.found)}
          </span>
          <Button
            disabled={choice.from + PAGE >= now.found}
            onClick={() => choose({ ...choice, from: choice.from + PAGE })}
          >
            Danach <Icon name="chevron" size={14} />
          </Button>
        </nav>
      )}
    </Section>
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
    <tr ref={row} className={`scroll-m-24 ${left ? "left bg-fill" : ""}`}>
      {programme.open && <Mark street={street} of={programme} />}
      <td className="place text-callout text-text-2 tabular-nums">{number(street.place)}</td>
      <th scope="row">
        <a href={`/street/${encodeURIComponent(street.file)}${kept}`}>{street.name}</a>
        <Small>{notes.filter(Boolean).join(" · ")}</Small>
      </th>
      {years.map((year) => {
        const count = verdict.years.find((one) => one.year === year);
        const ok = holds(verdict, year);
        return (
          <td key={year} className="year whitespace-nowrap tabular-nums" data-year={year}>
            {count ? (
              <>
                <Dot holds={ok} label={ok ? named.holds : named.breaks} />{" "}
                {percent(count.broken / count.futures)}
              </>
            ) : (
              "–"
            )}
          </td>
        );
      })}
      <td className="first">{first(verdict, street.transformer, street.named)}</td>
      <td className="fix">
        {plan ? (
          <>
            {plan.name}
            <Small>
              {plan.price
                ? cost({ ...plan, missing: null })
                : builds(plan.work)
                  ? "Kosten unbekannt"
                  : "baut nichts"}
              {plan.decided && ` · beschlossen, ab ${plan.year}`}
              {plan.start && ` · Beginn bis ${month(plan.start)}`}
            </Small>
            {lacks(plan).map((lack) => (
              <Small key={lack}>{lack}</Small>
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

/** What a person has to settle before a street is counted: grids without a study, and studies
 * without an answer. */
export function Open({
  now,
  again,
  choose,
}: {
  now: Now;
  again: () => void;
  choose: (choice: Choice) => void;
}) {
  const { refused, refused_total, missing } = now;
  const more = (total: number, named: unknown[]) =>
    total > named.length ? ` und ${number(total - named.length)} weitere` : "";
  const due = now.grids_total + refused_total;
  const id = useId();
  return (
    <>
      <Section aria-labelledby={id}>
        <Title id={id}>
          {due
            ? `${some(due, "Datei wartet", "Dateien warten")} auf eine Klärung.`
            : missing.length
              ? `Alles gerechnet, ${some(missing.length, "Angabe fehlt", "Angaben fehlen")}.`
              : "Nichts zu klären."}
        </Title>
        <Lead>
          {!due
            ? `Jedes Netz hat eine Studie, jede Studie eine Antwort${missing.length ? "" : ", und keine Angabe fehlt"}.`
            : "Erst mit Studie und Antwort zählt ein Netz im Überblick und in der Liste der Straßen."}
        </Lead>
        {!due && !missing.length && (
          <Note tone="done" role="none">
            Alles gezählt.
          </Note>
        )}
      </Section>
      <NewGrids now={now} again={again} />
      {refused.length > 0 && (
        <Section id="refused" aria-labelledby="refused-title">
          <Heading id="refused-title">Ohne Antwort</Heading>
          <Sub>{streets(refused_total)}, im Überblick nicht mitgezählt. Wie es um sie steht, ist offen.</Sub>
          <ul className="grid gap-2 [overflow-wrap:anywhere]">
            {refused.map(({ file, problems }) => (
              <li key={file}>
                <a href={`/street/${encodeURIComponent(file)}`}>{file}</a>
                {problems.map(({ place, message }) => (
                  <Small key={place.de + message.de}>{`${place.de}: ${message.de}`}</Small>
                ))}
              </li>
            ))}
          </ul>
          {refused_total > refused.length && (
            <p className="mt-2">
              {more(refused_total, refused)}, alle in der <a href="/api/v1/area.csv">Tabelle (CSV)</a>
            </p>
          )}
        </Section>
      )}
      <Missing missing={missing} choose={choose} />
    </>
  );
}
