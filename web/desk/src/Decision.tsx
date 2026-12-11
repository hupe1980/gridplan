import { type ReactNode, useEffect, useRef, useState } from "react";
import { writeDecision } from "./assumptions";
import { Problems } from "./parts";
import type { Editing } from "./study";
import { cost, lacks, month, type Outcome, type Street, sentence } from "./words";

/** Who decides, remembered in this browser. */
export const BY = "gridplan.by";

/** What was decided for the street and why, and the way to decide. */
export function Decision({
  street,
  outcome,
  editing,
  fix,
  take,
  next,
}: {
  street: Street;
  outcome: Outcome;
  editing: Editing;
  /** The fix that is about to be decided, if the form is open. */
  fix?: string;
  take: (fix?: string) => void;
  /** The way to the next street of the list. */
  next: ReactNode;
}) {
  const { decision } = outcome.study;
  const { plan, read_only: fixed } = street;
  if ((!decision && outcome.fixes.every((one) => one.left_out)) || (!decision && fixed)) return null;
  const write = (next?: typeof decision) => writeDecision(editing.base.study, decision !== undefined, next);
  const keep = async (study?: string) => {
    if (study !== undefined && (await editing.save(study))) take();
  };
  const reason = editing.changed
    ? "Speichere oder verwirf zuerst deine Änderung an den Annahmen."
    : write(decision) === undefined
      ? "Der Beschluss steht so im Text, dass er sich nur dort ändern lässt."
      : undefined;
  return (
    <section aria-labelledby="decision-title">
      <h2 id="decision-title">Was ist beschlossen?</h2>
      {decision ? (
        <div className="decided">
          <p>
            <b>„{decision.fix}“</b>, ab {decision.year} in Betrieb. {sentence(decision.reason)}
          </p>
          {plan?.decided && lacks(plan).length > 0 && <p>{lacks(plan).join(" ")}</p>}
          <small>
            {decision.by}, {month(decision.date)}
          </small>
        </div>
      ) : (
        <p className="sub">Noch nichts. Ein Beschluss ersetzt in der Übersicht die günstigste Maßnahme.</p>
      )}
      {fixed ? null : fix ? (
        <Form
          key={fix}
          fix={fix}
          outcome={outcome}
          busy={editing.busy}
          blocked={reason}
          keep={(next) => keep(write(next))}
          close={() => take()}
        />
      ) : (
        <p className="actions">
          {decision && next}
          <button
            type="button"
            onClick={() =>
              take(decision?.fix ?? outcome.cheapest ?? outcome.fixes.find((one) => !one.left_out)?.fix.name)
            }
          >
            {decision ? "Ändern" : "Maßnahme beschließen"}
          </button>
          {decision && (
            <button
              type="button"
              disabled={editing.busy || reason !== undefined}
              onClick={() => keep(write())}
            >
              Zurücknehmen
            </button>
          )}
          {decision && reason && <span className="sub">{reason}</span>}
        </p>
      )}
      <div role="alert">
        {editing.said && !editing.changed && (
          <>
            <p className="note">{editing.said.text}</p>
            <Problems of={editing.said.problems} />
          </>
        )}
      </div>
    </section>
  );
}

export const thisMonth = (now = new Date()) =>
  `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, "0")}`;

type Next = NonNullable<Outcome["study"]["decision"]>;

function Form({
  outcome,
  fix,
  busy,
  blocked,
  keep,
  close,
}: {
  outcome: Outcome;
  fix: string;
  busy: boolean;
  blocked?: string;
  keep: (next: Next) => void;
  close: () => void;
}) {
  const { study, fixes, verdict, cheapest } = outcome;
  const form = useRef<HTMLFormElement>(null);
  // Opened from the table above, the form comes into sight with the reason in focus.
  useEffect(() => {
    form.current?.scrollIntoView({ block: "nearest" });
    form.current?.querySelector("textarea")?.focus();
  }, []);
  const breaks = verdict.first_break?.year ?? null;
  const [next, setNext] = useState<Next>(() => ({
    year: Math.max(new Date().getFullYear(), breaks ?? 0),
    reason: "",
    by: localStorage.getItem(BY) ?? "",
    ...study.decision,
    fix,
    date: thisMonth(),
  }));
  const set = (part: Partial<Next>) => setNext({ ...next, ...part });
  // What does nothing here is no choice, but what was decided stays in sight.
  const useful = fixes.filter((one) => !one.left_out || one.fix.name === study.decision?.fix);
  const taken = fixes.find(({ fix }) => fix.name === next.fix);
  const until = taken?.verdict.until ?? null;
  const open = lacks({
    left_out: taken?.left_out ?? null,
    until,
    ends: until !== verdict.years.at(-1)?.year,
    late: breaks !== null && breaks < next.year ? breaks : null,
    bridge: taken?.fix.limit_14a === true,
  });
  return (
    <form
      ref={form}
      className="decide"
      onSubmit={(event) => {
        event.preventDefault();
        localStorage.setItem(BY, next.by);
        keep(next);
      }}
    >
      <fieldset>
        <legend>Maßnahme</legend>
        {useful.map((one) => (
          <label key={one.fix.name}>
            <input
              type="radio"
              name="fix"
              checked={one.fix.name === next.fix}
              onChange={() => set({ fix: one.fix.name })}
            />
            <span>
              {one.fix.name}
              <small>
                {[
                  cost(one),
                  one.verdict.until === null ? "hält nicht" : `hält bis ${one.verdict.until}`,
                  one.fix.name === cheapest && "am günstigsten",
                ]
                  .filter(Boolean)
                  .join(" · ")}
              </small>
            </span>
          </label>
        ))}
      </fieldset>
      <label>
        In Betrieb ab
        <input
          type="number"
          required
          min={2000}
          max={2100}
          value={next.year || ""}
          onChange={(event) => set({ year: Math.trunc(event.target.valueAsNumber) || 0 })}
        />
      </label>
      <label className="wide">
        Warum diese?
        <textarea
          rows={2}
          required
          value={next.reason}
          onChange={(event) => set({ reason: event.target.value })}
        />
      </label>
      <label className="wide">
        Wer hat entschieden?
        <input
          required
          value={next.by}
          placeholder="Person oder Team"
          onChange={(event) => set({ by: event.target.value })}
        />
      </label>
      <p className="sub" aria-live="polite">
        {blocked ?? open.join(" ")}
      </p>
      <p className="actions">
        <button type="submit" className="main" disabled={busy || blocked !== undefined}>
          {busy ? "Wird gespeichert …" : "Beschluss festhalten"}
        </button>
        <button type="button" onClick={close}>
          Abbrechen
        </button>
      </p>
    </form>
  );
}
