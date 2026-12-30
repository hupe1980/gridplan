// The connection requests of a street: what somebody asks to connect, and the answer.
import { useEffect, useId, useRef, useState } from "react";
import { type Request, writeRequest } from "./assumptions";
import { Icon } from "./design/Icon";
import { Button, FIELD, Heading, LABEL, Note, Problems, Section, Small, Sub, Tag } from "./parts";
import type { Editing } from "./study";
import { asks, fitting, named, type Outcome, type Street } from "./words";

/** Most requests a study holds. */
const MOST = 8;

export function Requests({
  street,
  outcome,
  editing,
}: {
  street: Street;
  outcome: Outcome;
  editing: Editing;
}) {
  const offers = outcome.offers ?? [];
  const [open, setOpen] = useState(false);
  const opener = useRef<HTMLButtonElement>(null);
  const was = useRef(open);
  // Closing the form gives the focus back to the button that opened it.
  useEffect(() => {
    if (was.current && !open) opener.current?.focus();
    was.current = open;
  }, [open]);
  if (street.read_only && !offers.length) return null;
  const { study } = editing.base;
  const blocked = editing.changed && "Speichere oder verwirf zuerst deine Änderung an den Annahmen.";
  const keep = async (text?: string) => {
    if (text !== undefined && (await editing.save(text))) setOpen(false);
  };
  return (
    <Section id="requests" aria-labelledby="requests-title">
      <Heading id="requests-title">Was will jemand anschließen?</Heading>
      <Sub>
        Jede Anfrage allein, in ihrem Jahr. Sie passt, wenn die Straße mit ihr nicht öfter eine Grenze reißt,
        als die Studie zulässt; reißt sie schon ohne sie zu oft, wenn sie keine Grenze weiter reißen lässt.
      </Sub>
      {offers.length > 0 && (
        <ul className="mb-4 grid max-w-[46rem] gap-3">
          {offers.map((offer) => {
            const { name, node } = offer.request;
            const without = writeRequest(study, name);
            return (
              <li key={name} className="border-b border-separator pb-3 [overflow-wrap:anywhere]">
                <span className="font-semibold">{name}</span>: {asks(offer.request, outcome.names[node])}{" "}
                <Tag tone={offer.fits ? "done" : "critical"}>{fitting(offer)}</Tag>
                <Small>{offer.said.de}</Small>
                {!street.read_only && without !== undefined && (
                  <Button
                    variant="plain"
                    aria-label={named.drop(name)}
                    disabled={editing.busy || Boolean(blocked)}
                    onClick={() => keep(without)}
                  >
                    Entfernen
                  </Button>
                )}
              </li>
            );
          })}
        </ul>
      )}
      {street.read_only ? null : open ? (
        <Form
          outcome={outcome}
          busy={editing.busy}
          blocked={blocked || undefined}
          keep={(request) => keep(writeRequest(study, request.name, request))}
          close={() => setOpen(false)}
        />
      ) : (
        <p className="flex flex-wrap items-center gap-2">
          <Button ref={opener} onClick={() => setOpen(true)} disabled={offers.length >= MOST}>
            <Icon name="add" size={14} /> Anfrage prüfen
          </Button>
          {offers.length >= MOST && (
            <span className="text-text-2">{`Mehr als ${MOST} auf einmal rechnet eine Studie nicht.`}</span>
          )}
        </p>
      )}
      <div role="alert">
        {open && editing.said && !editing.changed && (
          <>
            <Note tone="critical" role="none">
              {editing.said.text}
            </Note>
            <Problems of={editing.said.problems} />
          </>
        )}
      </div>
    </Section>
  );
}

function Form({
  outcome,
  busy,
  blocked,
  keep,
  close,
}: {
  outcome: Outcome;
  busy: boolean;
  blocked?: string;
  keep: (request: Request) => void;
  close: () => void;
}) {
  const { years } = outcome.study;
  const now = new Date().getFullYear();
  const [name, setName] = useState("");
  const [node, setNode] = useState("");
  const [kw, setKw] = useState("");
  const [kind, setKind] = useState<Request["kind"]>("load");
  const [year, setYear] = useState(years.find((year) => year >= now) ?? years[0] ?? now);
  const form = useRef<HTMLFormElement>(null);
  useEffect(() => {
    form.current?.querySelector("input")?.focus();
  }, []);
  const known = useId();
  const taken = (outcome.offers ?? []).some(({ request }) => request.name === name.trim());
  return (
    <form
      ref={form}
      className="request grid max-w-[40rem] gap-4 sm:grid-cols-2"
      // Escape steps back, as everywhere on the desk.
      onKeyDown={(event) => {
        if (event.key === "Escape") close();
      }}
      onSubmit={(event) => {
        event.preventDefault();
        keep({ name: name.trim(), node: Number(node), kind, year, ...(kw && { kw: Number(kw) }) });
      }}
    >
      <label className={`${LABEL} sm:col-span-2`}>
        Wie heißt die Anfrage?
        <input
          className={FIELD}
          required
          maxLength={60}
          value={name}
          placeholder="Ladepunkt Hausnummer 12"
          onChange={(event) => setName(event.target.value)}
        />
      </label>
      <label className={LABEL}>
        Knoten im Netz
        <input
          type="number"
          className={FIELD}
          required
          min={0}
          step={1}
          list={known}
          value={node}
          onChange={(event) => setNode(event.target.value)}
        />
        <datalist id={known}>
          {Object.entries(outcome.names).map(([id, label]) => (
            <option key={id} value={id} label={label} />
          ))}
        </datalist>
      </label>
      <label className={LABEL}>
        Leistung in kW
        <input
          type="number"
          className={FIELD}
          min={0.1}
          max={10000}
          step="any"
          value={kw}
          placeholder="leer: Wie viel passt?"
          onChange={(event) => setKw(event.target.value)}
        />
      </label>
      <label className={LABEL}>
        Was?
        <select
          className={FIELD}
          value={kind}
          onChange={(event) => setKind(event.target.value === "solar" ? "solar" : "load")}
        >
          <option value="load">Last, etwa Ladepunkt oder Wärmepumpe</option>
          <option value="solar">Solaranlage</option>
        </select>
      </label>
      <label className={LABEL}>
        Ab
        <select className={FIELD} value={year} onChange={(event) => setYear(Number(event.target.value))}>
          {years.map((year) => (
            <option key={year}>{year}</option>
          ))}
        </select>
      </label>
      <p className="text-text-2 sm:col-span-2" aria-live="polite">
        {blocked ??
          (taken
            ? "Eine Anfrage mit diesem Namen gibt es schon."
            : "Sie kommt in die Studie, und die Straße wird mit ihr neu gerechnet.")}
      </p>
      <p className="flex flex-wrap gap-2 sm:col-span-2">
        <Button type="submit" variant="primary" disabled={busy || taken || blocked !== undefined}>
          {busy ? "Wird geprüft …" : "Rechnen"}
        </Button>
        <Button onClick={close} aria-keyshortcuts="Escape">
          Abbrechen
        </Button>
      </p>
    </form>
  );
}
