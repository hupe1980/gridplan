import { useState } from "react";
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
    <section aria-labelledby="grids-title">
      <h2 id="grids-title">{some(total, "Netz", "Netze")} ohne Studie</h2>
      <p className="sub">
        {grids.slice(0, 5).join(", ")}
        {total > 5 && ` und ${number(total - 5)} weitere`}. Ohne Studie wird ein Netz nicht gerechnet.
      </p>
      {!read_only && chosen && (
        <p className="actions">
          <label>
            Annahmen von{" "}
            <select value={chosen} onChange={(event) => setLike(event.target.value)}>
              {leaders.map(({ file, name }) => (
                <option key={file} value={file}>
                  {name}
                </option>
              ))}
            </select>
          </label>
          <button type="button" className="main" disabled={busy} onClick={write}>
            {busy ? "Wird geschrieben …" : total === 1 ? "Studie anlegen" : "Studien anlegen"}
          </button>
        </p>
      )}
      <div role="alert">
        {wrong.map((text) => (
          <p key={text} className="note">
            {text}
          </p>
        ))}
      </div>
    </section>
  );
}
