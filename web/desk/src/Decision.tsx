import { type ReactNode, useEffect, useRef, useState } from "react";
import { writeDecision } from "./assumptions";
import { Icon } from "./design/Icon";
import { Button, FIELD, Heading, LABEL, Note, Problems, Section, Small, Sub } from "./parts";
import type { Editing } from "./study";
import { cost, lacks, month, type Outcome, type Street, sentence, startOf } from "./words";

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
  quiet,
}: {
  street: Street;
  outcome: Outcome;
  editing: Editing;
  /** The fix that is about to be decided, if the form is open. */
  fix?: string;
  take: (fix?: string) => void;
  /** The way to the next street of the list. */
  next: ReactNode;
  /** An open form stays where it is, without the focus: the gallery shows it among others. */
  quiet?: boolean;
}) {
  const { decision } = outcome.study;
  const { plan, read_only: fixed } = street;
  // Closing the form gives the focus back to the button that opened it.
  const opener = useRef<HTMLButtonElement>(null);
  const was = useRef(fix);
  useEffect(() => {
    if (was.current && !fix && !quiet) opener.current?.focus();
    was.current = fix;
  }, [fix, quiet]);
  if ((!decision && outcome.fixes.every((one) => one.left_out)) || (!decision && fixed)) return null;
  const write = (next?: typeof decision) => writeDecision(editing.base.study, decision !== undefined, next);
  const keep = async (study?: string) => {
    if (study !== undefined && (await editing.save(study))) take();
  };
  const reason = editing.changed
    ? "Speichere oder verwirf zuerst deine Änderung an den Annahmen."
    : write(decision) === undefined
      ? street.current
        ? "Der Beschluss steht so im Text, dass er sich nur dort ändern lässt."
        : "Die Studie ist neuer als diese Antwort. Gleich steht hier, was sie beschließt."
      : undefined;
  return (
    // A heading, not a landmark: the gallery shows it in several states on one page.
    <Section>
      <Heading>Was ist beschlossen?</Heading>
      {decision ? (
        <div className="decided my-4 grid max-w-[46rem] gap-1 border-l-2 border-done py-1 pl-4 [overflow-wrap:anywhere]">
          <p>
            <span className="font-semibold">„{decision.fix}“</span>, ab {decision.year} in Betrieb
            {plan?.decided && plan.start && `, Beginn bis ${month(plan.start)}`}. {sentence(decision.reason)}
          </p>
          {plan?.decided && lacks(plan).length > 0 && <p>{lacks(plan).join(" ")}</p>}
          <Small>
            {decision.by}, {month(decision.date)}
          </Small>
        </div>
      ) : (
        <Sub>Noch nichts. Ein Beschluss ersetzt in der Übersicht die günstigste Maßnahme.</Sub>
      )}
      {fixed ? null : fix ? (
        <Form
          key={fix}
          fix={fix}
          outcome={outcome}
          busy={editing.busy}
          blocked={reason}
          quiet={quiet}
          keep={(next) => keep(write(next))}
          close={() => take()}
        />
      ) : (
        <p className="flex flex-wrap items-center gap-2">
          {decision && next}
          <Button
            ref={opener}
            variant={decision ? "secondary" : "primary"}
            onClick={() =>
              take(decision?.fix ?? outcome.cheapest ?? outcome.fixes.find((one) => !one.left_out)?.fix.name)
            }
          >
            {decision ? "Ändern" : "Maßnahme beschließen"}
          </Button>
          {decision && (
            <Button disabled={editing.busy || reason !== undefined} onClick={() => keep(write())}>
              <Icon name="undo" size={14} /> Zurücknehmen
            </Button>
          )}
          {decision && reason && <span className="text-text-2">{reason}</span>}
        </p>
      )}
      <div role="alert">
        {editing.said && !editing.changed && (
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

export const thisMonth = (now = new Date()) =>
  `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, "0")}`;

type Next = NonNullable<Outcome["study"]["decision"]>;

function Form({
  outcome,
  fix,
  busy,
  blocked,
  quiet,
  keep,
  close,
}: {
  outcome: Outcome;
  fix: string;
  busy: boolean;
  blocked?: string;
  quiet?: boolean;
  keep: (next: Next) => void;
  close: () => void;
}) {
  const { study, fixes, verdict, cheapest } = outcome;
  const form = useRef<HTMLFormElement>(null);
  // Opened from the table above, the form comes into sight with the reason in focus.
  useEffect(() => {
    if (quiet) return;
    form.current?.scrollIntoView({ block: "nearest" });
    form.current?.querySelector("textarea")?.focus();
  }, [quiet]);
  const breaks = verdict.first_break?.year ?? null;
  const [next, setNext] = useState<Next>(() => ({
    year: Math.max(new Date().getFullYear() + 1, breaks ?? 0),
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
  const start = taken?.months == null || !next.year ? undefined : startOf(next.year, taken.months);
  const open = lacks({
    left_out: taken?.left_out ?? null,
    until,
    ends: until !== verdict.years.at(-1)?.year,
    idle: breaks !== null && (until ?? 0) <= (verdict.until ?? 0),
    late: breaks !== null && breaks < next.year ? breaks : null,
    bridge: taken?.fix.limit_14a === true,
  });
  return (
    <form
      ref={form}
      className="decide mt-4 grid max-w-[40rem] gap-4"
      // Escape steps back, as everywhere on the desk.
      onKeyDown={(event) => {
        if (event.key === "Escape") close();
      }}
      onSubmit={(event) => {
        event.preventDefault();
        localStorage.setItem(BY, next.by);
        keep(next);
      }}
    >
      <fieldset className="grid min-w-0 gap-1.5">
        <legend className="mb-1 font-semibold">Maßnahme</legend>
        {useful.map((one) => (
          <label
            key={one.fix.name}
            className="flex cursor-pointer items-baseline gap-2.5 rounded-control border border-separator px-3 py-2 transition-colors hover:bg-fill has-checked:border-accent has-checked:bg-fill"
          >
            <input
              type="radio"
              name="fix"
              checked={one.fix.name === next.fix}
              onChange={() => set({ fix: one.fix.name })}
            />
            <span>
              {one.fix.name}
              <small className="block text-callout text-text-2">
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
      <label className={LABEL}>
        In Betrieb ab
        <input
          type="number"
          className={`${FIELD} w-40`}
          required
          min={2000}
          max={2100}
          value={next.year || ""}
          onChange={(event) => set({ year: Math.trunc(event.target.valueAsNumber) || 0 })}
        />
      </label>
      <label className={LABEL}>
        Warum diese?
        <textarea
          className={`${FIELD} py-1.5`}
          rows={2}
          required
          value={next.reason}
          onChange={(event) => set({ reason: event.target.value })}
        />
      </label>
      <label className={LABEL}>
        Wer hat entschieden?
        <input
          className={FIELD}
          required
          value={next.by}
          placeholder="Person oder Team"
          onChange={(event) => set({ by: event.target.value })}
        />
      </label>
      <p className="text-text-2" aria-live="polite">
        {blocked ??
          [
            start &&
              (start < thisMonth()
                ? `Die Arbeit hätte schon ${month(start)} beginnen müssen.`
                : `Die Arbeit muss bis ${month(start)} beginnen.`),
            ...open,
          ]
            .filter(Boolean)
            .join(" ")}
      </p>
      <p className="flex flex-wrap gap-2">
        <Button type="submit" variant="primary" disabled={busy || blocked !== undefined}>
          {busy ? "Wird gespeichert …" : "Beschluss festhalten"}
        </Button>
        <Button onClick={close} aria-keyshortcuts="Escape">
          Abbrechen
        </Button>
      </p>
    </form>
  );
}
