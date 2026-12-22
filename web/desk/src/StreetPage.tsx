import { useEffect, useId, useState } from "react";
import { openStreet, PAGE, query, readChoice } from "./choice";
import { Decision } from "./Decision";
import { Icon } from "./design/Icon";
import {
  Bar,
  Button,
  ButtonLink,
  Dot,
  Failed,
  Frame,
  Heading,
  Key,
  Lead,
  Loading,
  Note,
  Page,
  Problems,
  Section,
  Small,
  Sub,
  TABLE,
  Tag,
  Title,
} from "./parts";
import { useRead } from "./read";
import { StudyForm } from "./StudyForm";
import { useStudy } from "./study";
import {
  chosen,
  cost,
  euro,
  measures,
  month,
  named,
  number,
  type Outcome,
  offered,
  percent,
  type Street,
  streetAnswer,
} from "./words";

export function StreetPage({ file }: { file: string }) {
  const url = `/api/v1/streets/${encodeURIComponent(file)}`;
  const choice = readChoice(location.search);
  const kept = query(choice);
  const { data, error, gone, again } = useRead<Street>(url + kept, (street) => !street.current);
  useEffect(() => openStreet(file), [file]);
  const bar = <Bar here="streets" kept={query({ ...choice, from: 0 })} />;
  if (!data)
    return (
      <>
        {bar}
        <Page>
          {error ? (
            <Failed
              what={error}
              next={
                <span>
                  {gone
                    ? "Keine Studie im Ordner hat diesen Namen. Kommt eine dazu, erscheint sie hier von selbst."
                    : "Die Seite fragt alle fünf Sekunden von selbst wieder."}{" "}
                  <a href={`/streets${query({ ...choice, from: 0 })}`}>Zur Liste der Straßen</a>
                </span>
              }
            />
          ) : (
            <Loading title="Wird geöffnet …" />
          )}
        </Page>
      </>
    );
  return (
    <>
      <title>{`${nameOf(data) || file} · gridplan`}</title>
      {bar}
      <Page>
        <Head street={data} file={file} error={error} />
        <Studied street={data} kept={kept} saved={again} />
      </Page>
    </>
  );
}

const nameOf = ({ outcome, file }: Street) => String(outcome?.study.name || file.replace(/\.toml$/, ""));

/** Where the street stands in its list, and its answer. */
export function Head({ street: data, file, error }: { street: Street; file: string; error?: string }) {
  const choice = readChoice(location.search);
  const kept = query(choice);
  const url = `/api/v1/streets/${encodeURIComponent(file)}`;
  const id = useId();
  const { outcome, current } = data;
  // The way back leads to the page of the list this street is on.
  const from = data.place === null ? 0 : Math.floor((data.place - 1) / PAGE) * PAGE;
  const name = nameOf(data);
  const [title, because] = outcome
    ? streetAnswer(outcome)
    : data.problems.length
      ? ["Diese Studie hat keine Antwort.", "Sieh nach, was an ihr oder am Netz nicht stimmt."]
      : ["Wird zum ersten Mal gerechnet …", ""];
  return (
    <Section aria-labelledby={id}>
      <nav
        className="crumb mb-3 flex flex-wrap justify-between gap-x-6 gap-y-1 text-text-2"
        aria-label={named.list}
      >
        <p className="[overflow-wrap:anywhere]">
          <a href={`/streets${query({ ...choice, from })}`}>{chosen(choice)}</a> / {name}
        </p>
        {(data.before || data.after) && (
          <p className="flex flex-wrap items-center gap-3 tabular-nums">
            <Next to={data.before} kept={kept} word="Davor" icon="back" />
            <span>
              {data.place === null
                ? `nicht mehr dabei, noch ${number(data.found)}`
                : `${number(data.place)} von ${number(data.found)}`}
            </span>
            <Next to={data.after} kept={kept} word="Danach" icon="chevron" />
          </p>
        )}
      </nav>
      <Title id={id}>{title}</Title>
      {because && <Lead>{because}</Lead>}
      {error && (
        <Note tone="critical">
          {`${error} Was hier steht, ist der Stand von vorhin; die Seite fragt von selbst wieder.`}
        </Note>
      )}
      {!current && outcome && (
        <Note tone="info">Die Dateien sind neuer als diese Antwort. Sie wird gerade neu gerechnet.</Note>
      )}
      <Problems of={data.problems} />
      {outcome && (
        <p className="mt-5">
          <ButtonLink href={`${url}/report`} target="_blank" rel="noreferrer">
            <Icon name="external" /> Bericht öffnen
          </ButtonLink>
        </p>
      )}
    </Section>
  );
}

/** What can be changed: the decision and the assumptions, both in one file. */
export function Studied({ street, kept, saved }: { street: Street; kept: string; saved: () => void }) {
  const editing = useStudy(street, saved);
  // The fix somebody is about to decide.
  const [fix, setFix] = useState<string>();
  return (
    <>
      {street.outcome && (
        <>
          <Fixes outcome={street.outcome} take={street.read_only ? undefined : setFix} />
          <Offers outcome={street.outcome} />
          <Decision
            street={street}
            outcome={street.outcome}
            editing={editing}
            fix={fix}
            take={setFix}
            next={
              street.after && (
                <Next to={street.after} kept={kept} word="Nächste Straße" icon="chevron" button />
              )
            }
          />
        </>
      )}
      <StudyForm street={street} editing={editing} />
    </>
  );
}

/** What the street answers to each connection request: it fits, or the most that does. */
function Offers({ outcome }: { outcome: Outcome }) {
  const offers = outcome.offers ?? [];
  if (!offers.length) return null;
  return (
    <Section id="requests" aria-labelledby="requests-title">
      <Heading id="requests-title">Anschlussanfragen</Heading>
      <Sub>
        Jede Anfrage allein, an der Straße, wie sie ist, in ihrem Jahr, auf denselben Zukünften wie ohne sie.
        Sie passt, wenn sie in keiner Zukunft eine Grenze reißen lässt, die diese ohne sie hält. Eine Last
        zieht ihre volle Leistung zu jeder Zeit, eine Solaranlage speist am klaren Tag ein.
      </Sub>
      <ul className="grid gap-3">
        {offers.map((offer) => {
          const { asked, said, notes } = offered(offer, outcome.names?.[offer.request.node]);
          return (
            <li key={offer.request.name}>
              <b>{offer.request.name}</b>: {asked} <Tag tone={offer.fits ? "done" : "critical"}>{said}</Tag>
              {notes && <Small>{notes}</Small>}
            </li>
          );
        })}
      </ul>
    </Section>
  );
}

type Neighbour = NonNullable<Street["after"]>;

/** The street before or after this one in the list somebody came from. */
type Way = { to: Neighbour | null; kept: string; word: string; icon: "back" | "chevron"; button?: boolean };

function Next({ to, kept, word, icon, button }: Way) {
  if (!to) return null;
  const href = `/street/${encodeURIComponent(to.file)}${kept}`;
  const mark = <Icon name={icon} size={14} />;
  const text =
    icon === "back" ? (
      <>
        {mark} {word}
      </>
    ) : (
      <>
        {word} {mark}
      </>
    );
  return button ? (
    <ButtonLink variant="primary" href={href} title={to.name}>
      {text}
    </ButtonLink>
  ) : (
    <a href={href} title={to.name} className="inline-flex items-center gap-1">
      {text}
    </a>
  );
}

export function Fixes({ outcome, take }: { outcome: Outcome; take?: (fix: string) => void }) {
  const { prices, decision } = outcome.study;
  const rates = prices && [
    prices.cable_m !== undefined && `${euro(prices.cable_m)} je Meter Kabel`,
    ...Object.entries(prices.transformer ?? {}).map(([kva, eur]) => `Trafo ${kva} kVA ${euro(eur)}`),
    prices.regulated !== undefined && `Regelung ${euro(prices.regulated)}`,
    prices.phase_turn !== undefined && `${euro(prices.phase_turn)} je gedrehtem Hausanschluss`,
  ];
  return (
    <Section aria-labelledby="fixes-title">
      <Heading id="fixes-title">Was hält wie lange?</Heading>
      <Sub>
        In wie vielen der möglichen Zukünfte eine Grenze reißt. Der Bericht zeigt jede einzelne. <Key />
      </Sub>
      <Frame>
        <table id="fixes" aria-labelledby="fixes-title" className={TABLE}>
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
                  <th scope="row" className="min-w-56">
                    {fix?.name ?? "Ohne Maßnahme"}
                    {fixed && !idle && <Small>{measures(fixed.fix, fixed.work)}</Small>}
                    {fixed && !idle && <Small>{cost(fixed)}</Small>}
                    {fix && fix.name === decision?.fix && (
                      <Tag tone="done">beschlossen, ab {decision.year}</Tag>
                    )}
                    {fix?.limit_14a && <Tag>Brücke: Die Ausbaupflicht bleibt</Tag>}
                    {fix && fix.name === outcome.cheapest && <Tag>am günstigsten</Tag>}
                    {fix && fix.name === outcome.longest && <Tag>hält am längsten</Tag>}
                  </th>
                  {idle && (
                    <td className="text-text-2" colSpan={verdict.years.length + 1}>
                      <span className="font-semibold text-text">Bewirkt hier nichts.</span> {idle.de}
                    </td>
                  )}
                  {(idle ? [] : verdict.years).map(({ year, broken, futures, state }) => (
                    <td key={year} className="year whitespace-nowrap tabular-nums" data-year={year}>
                      <Dot
                        holds={state !== "breaks"}
                        label={state === "breaks" ? named.breaks : named.holds}
                      />{" "}
                      {percent(broken / futures)}
                      {state === "open" && <Small>knapp</Small>}
                    </td>
                  ))}
                  {!idle && (
                    <td>
                      <span className="font-semibold tabular-nums">{verdict.until ?? "nicht"}</span>
                      {fix && take && fix.name !== decision?.fix && (
                        <span className="mt-1.5 block">
                          <Button
                            className="min-h-7 px-2.5 text-callout"
                            aria-label={named.decide(fix.name)}
                            onClick={() => take(fix.name)}
                          >
                            Beschließen
                          </Button>
                        </span>
                      )}
                    </td>
                  )}
                </tr>
              );
            })}
          </tbody>
        </table>
      </Frame>
      {prices && (
        <Sub className="mt-3">
          Preise: {rates?.filter(Boolean).join(", ")} ({prices.source}, Stand {month(prices.date)}). Was an
          einer Maßnahme selbst als Kosten steht, geht vor.
        </Sub>
      )}
    </Section>
  );
}
