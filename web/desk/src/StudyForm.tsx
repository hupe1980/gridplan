import { useState } from "react";
import {
  type Assumptions,
  DEVICES,
  type Growth,
  readAssumptions,
  writeAccept,
  writeGrowth,
} from "./assumptions";
import { Problems } from "./parts";
import type { Editing } from "./study";
import { percent, type Street, streets } from "./words";

/** The study: its figures as fields, and its text as the file holds it. */
export function StudyForm({ street, editing }: { street: Street; editing: Editing }) {
  const { text, setText, changed, busy, said, save, discard } = editing;
  const followed = street.outcome?.study.like;
  const figures = readAssumptions(text);
  const shown = followed ? street.outcome?.study : undefined;
  return (
    <section aria-labelledby="study-title">
      <h2 id="study-title">Welche Annahmen?</h2>
      {followed ? (
        <p className="sub">
          Was hier nicht eigens steht, kommt aus{" "}
          <a href={`/street/${encodeURIComponent(followed)}#study-title`}>{followed}</a>. Eine Änderung dort
          gilt für alle Straßen, die ihr folgen.
        </p>
      ) : (
        <p className="sub">
          {street.followers > 0
            ? `${streets(street.followers)} ${street.followers === 1 ? "folgt" : "folgen"} diesen Annahmen und ${street.followers === 1 ? "wird" : "werden"} nach einer Änderung neu gerechnet.`
            : "Sie gelten nur für diese Straße."}{" "}
          Zum Ausprobieren ohne Speichern nimm die Regler im Bericht.
        </p>
      )}
      {shown ? (
        <Figures of={{ accept: shown.accept, growth: shown.growth }} />
      ) : (
        figures && (
          <Fields
            of={figures}
            fixed={street.read_only}
            wrong={wrongAt(changed ? said?.problems : undefined)}
            change={(write) => setText(write(text))}
          />
        )
      )}
      <details open={!shown && !figures}>
        <summary>Studie als Text</summary>
        <label className="unseen" htmlFor="study">
          Studiendatei
        </label>
        <textarea
          id="study"
          spellCheck={false}
          readOnly={street.read_only}
          rows={Math.min(30, text.split("\n").length + 1)}
          value={text}
          onChange={(event) => setText(event.target.value)}
        />
      </details>
      {street.read_only ? (
        <p className="sub">Dieser Dienst speichert nichts. Ändern lässt sich die Datei im Ordner.</p>
      ) : shown && !changed ? null : (
        <p className="actions">
          <button type="button" className="main" onClick={() => save(text)} disabled={busy || !changed}>
            {busy ? "Wird geprüft …" : "Speichern und neu rechnen"}
          </button>
          {changed && (
            <button type="button" onClick={discard}>
              Verwerfen
            </button>
          )}
        </p>
      )}
      <div role="alert">
        {said && changed && (
          <>
            <p className="note">
              {said.text} Dein Text steht noch hier. Kopier ihn und verwirf ihn, dann erscheint die Fassung
              aus dem Ordner.
            </p>
            <Problems of={said.problems} />
          </>
        )}
      </div>
    </section>
  );
}

type Change = (write: (study: string) => string) => void;

/** Whether the service named a field at or under this key, such as `growth.car` for `growth.car.share`. */
function wrongAt(problems: { place: { en: string } }[] | undefined) {
  // A place may lead with its line: "line 7, accept".
  const places = (problems ?? []).map(({ place }) => place.en.split(", ").pop() ?? "");
  return (key: string) => places.some((place) => place === key || place.startsWith(`${key}.`));
}

/** Shares of homes by year, with where they come from. */
function Fields({
  of: { accept, growth },
  fixed,
  wrong,
  change,
}: {
  of: Assumptions;
  fixed: boolean;
  wrong: (key: string) => boolean;
  change: Change;
}) {
  return (
    <fieldset className="figures" disabled={fixed}>
      <legend className="unseen">Annahmen</legend>
      {DEVICES.map(([device, name]) => {
        const own = growth[device];
        const set = (next: Partial<Growth>) =>
          change((study) => writeGrowth(study, device, { ...own, ...next }));
        return (
          <div key={device}>
            <h3>{name}</h3>
            <p className="shares">
              {own.shares.map(([year, share], index) => (
                <label key={year}>
                  {year}
                  <Percent
                    value={share}
                    wrong={wrong(`growth.${device}.share`)}
                    name={`${name} ${year}, Anteil der Haushalte in Prozent`}
                    set={(value) => set({ shares: own.shares.with(index, [year, value]) })}
                  />
                </label>
              ))}
            </p>
            <p className="origin">
              <label>
                Quelle
                <input
                  value={own.source}
                  aria-invalid={wrong(`growth.${device}.source`) || undefined}
                  onChange={(event) => set({ source: event.target.value })}
                />
              </label>
              <label>
                Stand
                <input
                  value={own.date}
                  aria-invalid={wrong(`growth.${device}.date`) || undefined}
                  placeholder="2026-12"
                  size={8}
                  onChange={(event) => set({ date: event.target.value })}
                />
              </label>
            </p>
          </div>
        );
      })}
      <div>
        <h3>Zugelassen</h3>
        <p className="shares">
          <label>
            Zukünfte, die eine Grenze reißen dürfen
            <Percent
              value={accept}
              wrong={wrong("accept")}
              name="Zugelassener Anteil der Zukünfte in Prozent"
              set={(value) => change((study) => writeAccept(study, value))}
            />
          </label>
        </p>
      </div>
    </fieldset>
  );
}

/** A share as a percentage. While somebody types, the field keeps what was typed, marked if it is no share. */
function Percent({
  value,
  name,
  wrong,
  set,
}: {
  value: number;
  name: string;
  wrong: boolean;
  set: (value: number) => void;
}) {
  const said = String(Math.round(value * 1e4) / 100);
  const [typed, setTyped] = useState<string>();
  const outside = typed !== undefined && !(Number(typed) >= 0 && Number(typed) <= 100 && typed.trim() !== "");
  return (
    <span className="percent">
      <input
        type="number"
        min={0}
        max={100}
        step="any"
        aria-label={name}
        aria-invalid={wrong || outside || undefined}
        title={outside ? "Ein Anteil von 0 bis 100 %" : undefined}
        value={typed ?? said}
        onChange={(event) => {
          setTyped(event.target.value);
          const next = event.target.valueAsNumber;
          if (next >= 0 && next <= 100) set(next / 100);
        }}
        onBlur={() => setTyped(undefined)}
      />
      %
    </span>
  );
}

type Shown = {
  accept: number;
  growth: Record<string, { share: Record<string, number>; source: string; date: string }>;
};

/** The same figures to read. */
function Figures({ of: { accept, growth } }: { of: Shown }) {
  return (
    <ul className="plain">
      {DEVICES.map(([device, name]) => {
        const own = growth[device];
        const shares = Object.entries(own?.share ?? {}).map(([year, share]) => `${year} ${percent(share)}`);
        return (
          <li key={device}>
            {name}: {shares.join(", ")} der Haushalte
            <small>
              {own?.source}, Stand {own?.date}
            </small>
          </li>
        );
      })}
      <li>Eine Grenze reißen dürfen {percent(accept)} der Zukünfte</li>
    </ul>
  );
}
