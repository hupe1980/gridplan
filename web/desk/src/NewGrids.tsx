import { useState } from "react";
import { Button, FIELD, Heading, LABEL, Note, Section, Sub } from "./parts";
import { type Now, number, type Refused, some } from "./words";

/** Grids that lie in the folder without a study, and the way to give them one. */
export function NewGrids({ now, again }: { now: Now; again: () => void }) {
  const { grids, grids_total: total, leaders, read_only } = now;
  const [like, setLike] = useState<string>();
  const [busy, setBusy] = useState(false);
  const [wrong, setWrong] = useState<string[]>([]);
  if (!total) return null;
  const chosen = like ?? leaders[0]?.file;
  const write = async () => {
    setBusy(true);
    const response = await fetch("/api/v1/studies", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ like: chosen }),
    }).catch(() => undefined);
    const answer = (await response?.json().catch(() => undefined)) as { refused?: Refused[] } | undefined;
    setWrong(
      response?.ok
        ? (answer?.refused ?? []).map(
            ({ file, problems }) => `${file}: ${problems.map(({ message }) => message.de).join(" ")}`,
          )
        : ["Es wurde keine Studie geschrieben."],
    );
    setBusy(false);
    again();
  };
  return (
    <Section aria-labelledby="grids-title">
      <Heading id="grids-title">{some(total, "Netz", "Netze")} ohne Studie</Heading>
      <Sub className="[overflow-wrap:anywhere]">
        {grids.slice(0, 5).join(", ")}
        {total > 5 && ` und ${number(total - 5)} weitere`}. Ohne Studie wird ein Netz nicht gerechnet.
      </Sub>
      {!read_only && chosen && (
        <p className="flex flex-wrap items-end gap-3">
          <label className={`${LABEL} min-w-0 max-w-full`}>
            Annahmen von{" "}
            <select
              className={`${FIELD} w-full max-w-full`}
              value={chosen}
              onChange={(event) => setLike(event.target.value)}
            >
              {leaders.map(({ file, name }) => (
                <option key={file} value={file}>
                  {name}
                </option>
              ))}
            </select>
          </label>
          <Button variant="primary" disabled={busy} onClick={write}>
            {busy ? "Wird geschrieben …" : total === 1 ? "Studie anlegen" : "Studien anlegen"}
          </Button>
        </p>
      )}
      <div role="alert">
        {wrong.map((text) => (
          <Note key={text} tone="critical" role="none">
            {text}
          </Note>
        ))}
      </div>
    </Section>
  );
}
