// Many streets decided at once, each for its own cheapest fix that lasts.
import { useRef, useState } from "react";
import { writeDecision } from "./assumptions";
import { BY, thisMonth } from "./Decision";
import { Icon } from "./design/Icon";
import { Button, FIELD, LABEL, Note, toList } from "./parts";
import { put } from "./study";
import { euro, type Now, named, number, type Row, type Street, streets } from "./words";

/** A street can be marked if it has a known measure nobody decided yet. */
const markable = ({ plan }: Row) => plan !== null && !plan.decided;

export type Marking = ReturnType<typeof useProgramme>;

/** Largest page the service gives. */
const MOST = 1_000;

const BOX = "size-[1.15rem] cursor-pointer";

/** Every street of a selection that can be marked, `kept` being its query. */
async function every(kept: string): Promise<Row[]> {
  const rows: Row[] = [];
  for (let from = 0, found = 1; from < found; from += MOST) {
    const part = new URLSearchParams(kept);
    part.set("from", String(from));
    part.set("limit", String(MOST));
    const response = await fetch(`/api/v1/area?${part}`);
    if (!response.ok) throw new Error();
    const now = (await response.json()) as Now;
    rows.push(...now.streets);
    found = now.found;
  }
  return rows.filter(markable);
}

/** Marks belong to the selection they were made in, `kept` being its query, and to all its pages. */
export function useProgramme(now: Now, kept: string, again: () => void) {
  const [marks, setMarks] = useState<{ kept: string; rows: Row[]; whole?: boolean }>({ kept, rows: [] });
  const rows = now.streets.filter(markable);
  const here = new Map(now.streets.map((street) => [street.file, street]));
  // A street of this page counts as it is now.
  const chosen = (marks.kept === kept ? marks.rows : [])
    .map((row) => here.get(row.file) ?? row)
    .filter(markable);
  const mark = (rows: Row[], on: boolean) => {
    const files = new Set(rows.map(({ file }) => file));
    setMarks({ kept, rows: [...chosen.filter(({ file }) => !files.has(file)), ...(on ? rows : [])] });
  };
  const all = rows.length > 0 && rows.every(({ file }) => chosen.some((row) => row.file === file));
  return {
    open: !now.read_only && (rows.length > 1 || chosen.length > 0),
    rows,
    chosen,
    all,
    mark,
    keep: (rows: Row[]) => setMarks({ kept, rows }),
    /** Marks the other pages too; nothing to do if there are none. */
    rest:
      all && !marks.whole && now.found > now.streets.length
        ? async () => setMarks({ kept, rows: await every(kept), whole: true })
        : undefined,
    again,
  };
}

export function MarkAll({ of: { rows, chosen, all, mark } }: { of: Marking }) {
  return (
    <th scope="col" className="w-9">
      <input
        type="checkbox"
        className={BOX}
        aria-label={named.markAll}
        checked={all}
        ref={(box) => {
          if (box) box.indeterminate = !all && chosen.length > 0;
        }}
        onChange={() => mark(rows, !all)}
      />
    </th>
  );
}

export function Mark({ street, of: { chosen, mark } }: { street: Row; of: Marking }) {
  const on = chosen.some(({ file }) => file === street.file);
  return (
    <td className="w-9">
      {markable(street) && (
        <input
          type="checkbox"
          className={`${BOX} mt-0.5`}
          aria-label={named.mark(street.name)}
          checked={on}
          onChange={() => mark([street], !on)}
        />
      )}
    </td>
  );
}

type Done = { saved: number; left: number; failed: { file: string; name: string; why: string }[] };

/** Most streets that are named one by one. */
const NAMED = 20;

/** The form for the marked streets, and what became of them. */
export function Programme({ of: { chosen, keep, rest, again } }: { of: Marking }) {
  const [busy, setBusy] = useState<{ at: number; of: number }>();
  const [done, setDone] = useState<Done>();
  const [trouble, setTrouble] = useState(false);
  const stop = useRef(false);
  const [year, setYear] = useState("");
  const [reason, setReason] = useState("");
  const [by, setBy] = useState(() => localStorage.getItem(BY) ?? "");
  const decide = async () => {
    localStorage.setItem(BY, by);
    const result: Done = { saved: 0, left: 0, failed: [] };
    const open: Row[] = [];
    stop.current = false;
    for (const [index, row] of chosen.entries()) {
      const { file, name, plan } = row;
      if (stop.current) {
        open.push(row);
        result.left += 1;
        continue;
      }
      setBusy({ at: index + 1, of: chosen.length });
      const wrong = await one(file, {
        fix: plan?.name ?? "",
        year: Number(year) || Math.max(new Date().getFullYear() + 1, plan?.year ?? 0),
        reason,
        by,
      });
      if (wrong) {
        if (wrong.again) open.push(row);
        result.failed.push({ file, name, why: wrong.why });
      } else result.saved += 1;
    }
    setBusy(undefined);
    setDone(result);
    keep(open);
    again();
    // The form may have been sent from far down the list.
    toList();
  };
  const priced = chosen.flatMap(({ plan }) => (plan?.price ? [plan.price.eur] : []));
  const ends = chosen.filter(({ plan }) => plan?.ends).length;
  const sum = priced.reduce((all, eur) => all + eur, 0);
  return (
    <>
      <div role="status">
        {done && !busy && (
          <Note role="none" tone={done.failed.length ? "critical" : done.left ? "info" : "done"}>
            <p>
              {done.saved > 0 && `${streets(done.saved)} beschlossen.`}
              {done.left > 0 && ` Angehalten: ${streets(done.left)} noch markiert.`}
            </p>
            {done.failed.slice(0, NAMED).map(({ file, name, why }) => (
              <p key={file}>{`${name}: ${why}`}</p>
            ))}
            {done.failed.length > NAMED && <p>{`und ${number(done.failed.length - NAMED)} weitere`}</p>}
          </Note>
        )}
      </div>
      {(chosen.length > 0 || busy) && (
        <form
          className="programme material z-[5] mb-4 flex flex-wrap items-end gap-x-4 gap-y-3 rounded-panel border border-separator px-4 py-3 lg:sticky lg:top-[calc(var(--topbar)+0.5rem)]"
          onSubmit={(event) => {
            event.preventDefault();
            decide();
          }}
        >
          <p className="basis-full">
            <span className="font-semibold">{streets(chosen.length)} markiert</span>, je die günstigste
            Maßnahme, zusammen {euro(sum)}
            {priced.length < chosen.length &&
              ` und ${number(chosen.length - priced.length)} mit unbekannten Kosten`}
            . {ends > 0 && `Bei ${streets(ends)} reicht sie nicht bis zum letzten Jahr. `}
            {rest && !busy && (
              <Button
                variant="plain"
                onClick={() => {
                  setTrouble(false);
                  rest().catch(() => setTrouble(true));
                }}
              >
                Auch alle anderen Seiten markieren
              </Button>
            )}
            {trouble && " Der Dienst antwortet nicht."}
          </p>
          <label className={LABEL}>
            In Betrieb ab
            <input
              type="number"
              className={`${FIELD} w-40`}
              min={2000}
              max={2100}
              placeholder="je nach Straße"
              title="Ohne Angabe: das Jahr, in dem die Straße sonst zum ersten Mal reißt, frühestens nächstes"
              value={year}
              onChange={(event) => setYear(event.target.value)}
            />
          </label>
          <label className={`${LABEL} min-w-0 flex-[1_1_16rem]`}>
            Warum?
            <input
              required
              className={FIELD}
              value={reason}
              onChange={(event) => setReason(event.target.value)}
            />
          </label>
          <label className={LABEL}>
            Wer?
            <input required className={FIELD} value={by} onChange={(event) => setBy(event.target.value)} />
          </label>
          <Button type="submit" variant="primary" disabled={busy !== undefined}>
            {busy ? `${number(busy.at)} von ${number(busy.of)} …` : "Gemeinsam beschließen"}
          </Button>
          {busy !== undefined && (
            <Button
              onClick={() => {
                stop.current = true;
              }}
            >
              <Icon name="stop" size={14} /> Anhalten
            </Button>
          )}
        </form>
      )}
    </>
  );
}

type Wish = { fix: string; year: number; reason: string; by: string };

/** Decides for one street, over the study as it is now. Says what went wrong, if anything, and whether
 *  the same wish may work later. */
async function one(file: string, wish: Wish): Promise<{ why: string; again: boolean } | undefined> {
  const response = await fetch(`/api/v1/streets/${encodeURIComponent(file)}`).catch(() => undefined);
  if (!response?.ok) return { why: "Der Dienst antwortet nicht.", again: true };
  const street = (await response.json()) as Street;
  // The study may hold a decision the answer does not know yet: its text counts.
  const faster = { why: "Jemand hat inzwischen schon entschieden.", again: false };
  if (street.plan?.decided) return faster;
  if (street.plan?.name !== wish.fix)
    return { why: "Die günstigste Maßnahme ist inzwischen eine andere.", again: false };
  const text = writeDecision(street.study, false, { ...wish, date: thisMonth() });
  if (text === undefined) return faster;
  const wrong = await put(file, street.etag, text);
  return (
    wrong && {
      why: [wrong.text, ...wrong.problems.map(({ message }) => message.de)].join(" "),
      again: true,
    }
  );
}
