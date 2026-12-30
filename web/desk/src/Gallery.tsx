// Every part of the desk in every state, on invented data, at `/?gallery`. A change to the design is
// reviewed here first, in light, dark and more contrast; the browser test runs axe over it in all
// of them. `&theme=light|dark` fixes the colour scheme, as the switch does.
import { type ReactNode, useEffect, useId, useState } from "react";
import { Answer, Open, Order, Years } from "./AreaPage";
import { Assumptions } from "./AssumedPage";
import { Build } from "./Build";
import { ALL, type Choice } from "./choice";
import { Decision } from "./Decision";
import { Icon, STATUS_ICON } from "./design/Icon";
import { AREA, COUNTING, DECIDED, EMPTY, OUTCOME, PARTIAL, STREET } from "./invented";
import {
  Bar,
  Button,
  ButtonLink,
  Dot,
  Dots,
  Failed,
  FIELD,
  Key,
  LABEL,
  Loading,
  Note,
  Problems,
  Tag,
  type Tone,
} from "./parts";
import { Requests } from "./Requests";
import { Starts } from "./Starts";
import { Fixes, Head, Hints } from "./StreetPage";
import { StudyForm } from "./StudyForm";
import { useStudy } from "./study";
import { named, type Street } from "./words";

type Theme = "system" | "light" | "dark";
const THEMES: [Theme, string][] = [
  ["system", "Wie das System"],
  ["light", "Hell"],
  ["dark", "Dunkel"],
];

const TONES: [Tone, string, string][] = [
  ["critical", "Reißt", "Der Dienst antwortet nicht. Nichts wurde gespeichert."],
  ["soon", "Bau fällig 2027", "Der Bau muss 2027 beginnen, damit die Straße 2030 hält."],
  ["done", "Beschlossen", "2 Straßen beschlossen."],
  ["info", "Wird gerechnet", "2 Straßen werden noch gerechnet, etwa 4 Minuten."],
];

const nothing = () => undefined;

function Example({ name, wide, children }: { name: string; wide?: boolean; children: ReactNode }) {
  return (
    <div className={`grid min-w-0 content-start gap-2 ${wide ? "md:col-span-2" : ""}`}>
      <p className="text-callout text-text-2">{name}</p>
      <div className="min-w-0 rounded-panel border border-separator bg-bg p-4">{children}</div>
    </div>
  );
}

function Part({ title, children }: { title: string; children: ReactNode }) {
  const id = useId();
  return (
    <section aria-labelledby={id} className="grid gap-4 border-t border-separator pt-6">
      <h2 id={id} className="text-title1 font-semibold">
        {title}
      </h2>
      <div className="grid gap-6 md:grid-cols-2">{children}</div>
    </section>
  );
}

function Asked({ street }: { street: Street }) {
  const editing = useStudy(street, nothing);
  return street.outcome && <Requests street={street} outcome={street.outcome} editing={editing} />;
}

/** A street with its decision, as on its page; the gallery's own clicks open and close the form. */
function Decided({ street, open, quiet }: { street: Street; open?: string; quiet?: boolean }) {
  const editing = useStudy(street, nothing);
  const [fix, setFix] = useState(open);
  if (!street.outcome) return null;
  return (
    <Decision
      street={street}
      outcome={street.outcome}
      editing={editing}
      fix={fix}
      take={setFix}
      quiet={quiet}
      next={
        <ButtonLink variant="primary" href="?gallery">
          Nächste Straße <Icon name="chevron" size={14} />
        </ButtonLink>
      }
    />
  );
}

function Studied({ street }: { street: Street }) {
  const editing = useStudy(street, nothing);
  return <StudyForm street={street} editing={editing} />;
}

export function Gallery() {
  const [theme, setTheme] = useState<Theme>(() => {
    const asked = new URLSearchParams(location.search).get("theme");
    return asked === "light" || asked === "dark" ? asked : "system";
  });
  useEffect(() => {
    const root = document.documentElement;
    if (theme === "system") delete root.dataset.theme;
    else root.dataset.theme = theme;
    history.replaceState(null, "", theme === "system" ? "/?gallery" : `/?gallery&theme=${theme}`);
  }, [theme]);
  const [choice, setChoice] = useState<Choice>(ALL);
  const [pressed, setPressed] = useState(true);

  return (
    <>
      <title>Galerie · gridplan</title>
      <header className="material sticky top-0 z-10 border-b border-separator">
        <div className="mx-auto flex min-h-(--topbar) max-w-6xl flex-wrap items-center justify-between gap-3 px-4 py-2 sm:px-6">
          <h1 className="text-title2 font-semibold">Galerie des Desks</h1>
          <fieldset className="flex flex-wrap gap-4">
            <legend className="sr-only">{named.theme}</legend>
            {THEMES.map(([value, label]) => (
              <label key={value} className="flex min-h-6 cursor-pointer items-center gap-1.5">
                <input
                  type="radio"
                  name="theme"
                  value={value}
                  checked={theme === value}
                  onChange={() => setTheme(value)}
                />
                {label}
              </label>
            ))}
          </fieldset>
        </div>
      </header>
      <main className="mx-auto grid max-w-6xl gap-10 px-4 py-6 pb-16 sm:px-6">
        <p className="measure text-text-2">
          Jeder Teil des Desks in jedem Zustand, mit erfundenen Straßen. Die Galerie fragt den Dienst nicht
          und speichert nichts. Mehr Kontrast folgt der Einstellung des Systems.
        </p>

        <Part title="Zustände">
          {TONES.map(([tone, word, sentence]) => (
            <Example key={tone} name={`${tone}: ${STATUS_ICON[tone]}`}>
              <div className="grid justify-items-start gap-2">
                <Tag tone={tone}>{word}</Tag>
                <Note tone={tone} role="none">
                  {sentence}
                </Note>
              </div>
            </Example>
          ))}
          <Example name="Ohne Zustandswort">
            <Tag>am günstigsten</Tag>
            <Note role="none">Ein Hinweis ohne Zustand bleibt grau.</Note>
          </Example>
          <Example name="Was an einer Studie nicht stimmt">
            <Problems
              of={[
                {
                  place: { en: "accept", de: "accept" },
                  message: { en: "", de: "Gib den Anteil der Zukünfte als Zahl von 0 bis 1 an." },
                },
                {
                  place: { en: "grid", de: "Netz" },
                  message: { en: "", de: "Die Netzdatei fehlt im Ordner." },
                },
              ]}
            />
          </Example>
          <Example name="Laden: nichts für einen Moment, dann die Form">
            <Loading title="Eine Seite wird geöffnet …" />
          </Example>
          <Example name="Fehler: nichts gelesen">
            <Failed
              what="Der Dienst antwortet nicht."
              next="Sieh nach, ob gridpland läuft. Die Seite fragt alle fünf Sekunden von selbst wieder."
            />
          </Example>
        </Part>

        <Part title="Bausteine">
          <Example name="Schaltflächen">
            <div className="flex flex-wrap items-center gap-2">
              <Button variant="primary">Speichern und neu rechnen</Button>
              <Button>Verwerfen</Button>
              <Button aria-pressed={pressed} onClick={() => setPressed(!pressed)}>
                Beschlossen · 1
              </Button>
              <Button disabled>Wird gespeichert …</Button>
              <Button variant="plain">Auch alle anderen Seiten markieren</Button>
            </div>
          </Example>
          <Example name="Felder">
            <div className="grid max-w-sm gap-3">
              <label className={LABEL}>
                Name der Studie
                <input className={FIELD} placeholder="Straße oder Strang" />
              </label>
              <label className={LABEL}>
                Jahr, falsch
                <input className={`${FIELD} w-40`} type="number" defaultValue={2120} aria-invalid />
              </label>
              <label className={LABEL}>
                Zeitraum
                <select className={FIELD}>
                  <option>bis 2035</option>
                  <option>2036 bis 2045</option>
                </select>
              </label>
            </div>
          </Example>
          <Example name="Marken: hält und reißt">
            <p>
              <Key />
            </p>
            <p className="mt-2 tabular-nums">
              <Dot holds label={named.holds} /> 2 % · <Dot holds={false} label={named.breaks} /> 30 %
            </p>
            <Dots total={40} broken={12} />
          </Example>
          <Example name="Leiste">
            <Bar here="streets" kept="" counts={{ streets: 4, open: 3 }} />
          </Example>
        </Part>

        <Part title="Überblick">
          <Example name="Gefüllt" wide>
            <Answer now={AREA} choice={choice} go={nothing} />
            <Years now={AREA} choice={choice} choose={setChoice} />
            <Build periods={AREA.build} choice={choice} choose={setChoice} />
            <Starts starts={AREA.starts} choice={choice} choose={setChoice} />
          </Example>
          <Example name="Leer">
            <Answer now={EMPTY} choice={ALL} go={nothing} />
          </Example>
          <Example name="Teilweise: noch nicht alle gerechnet">
            <Answer now={COUNTING} choice={ALL} go={nothing} />
          </Example>
          <Example name="Teilweise: wird neu gerechnet">
            <Answer now={{ ...PARTIAL, total: 3 }} choice={ALL} go={nothing} />
          </Example>
          <Example name="Fehler: der Stand von vorhin">
            <Answer
              now={{ ...AREA, total: 2 }}
              choice={ALL}
              error="Der Dienst antwortet nicht."
              go={nothing}
            />
          </Example>
          <Example name="Nichts gefunden">
            <Answer now={{ ...EMPTY, all: 4 }} choice={{ ...ALL, find: "Eichen" }} go={nothing} />
          </Example>
        </Part>

        <Part title="Straßen">
          <Example name="Gefüllt, mit Marken zum Beschließen" wide>
            <Order now={AREA} choice={choice} choose={setChoice} again={nothing} />
          </Example>
        </Part>

        <Part title="Zu klären">
          <Example name="Netze ohne Studie, Studien ohne Antwort, fehlende Angaben" wide>
            <Open now={AREA} again={nothing} choose={nothing} />
          </Example>
          <Example name="Leer">
            <Open now={EMPTY} again={nothing} choose={nothing} />
          </Example>
        </Part>

        <Part title="Annahmen">
          <Example name="Gefüllt" wide>
            <Assumptions now={AREA} />
          </Example>
          <Example name="Leer">
            <Assumptions now={EMPTY} />
          </Example>
        </Part>

        <Part title="Straße">
          <Example name="Antwort" wide>
            <Head street={STREET} file={STREET.file} />
            <Fixes outcome={OUTCOME} take={nothing} />
          </Example>
          <Example name="Noch nichts beschlossen">
            <Decided street={STREET} />
          </Example>
          <Example name="Beschlossen">
            <Decided street={DECIDED} />
          </Example>
          <Example name="Beschluss im Formular" wide>
            <Decided street={STREET} open="Kabel und Trafo" quiet />
          </Example>
          <Example name="Anschlussanfragen" wide>
            <Asked street={STREET} />
          </Example>
          <Example name="Auffällig im Netz">
            <Hints of={OUTCOME.hints} />
          </Example>
          <Example name="Annahmen der Straße" wide>
            <Studied street={STREET} />
          </Example>
        </Part>
      </main>
    </>
  );
}
