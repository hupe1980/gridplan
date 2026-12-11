// The figures of a study that a form can change, read from its text and written back into it.
// Everything else in the text, comments included, stays as it is.
import type { Decision } from "./words";

export const DEVICES = [
  ["heat_pump", "Wärmepumpen"],
  ["car", "E-Autos"],
  ["solar", "Solaranlagen"],
] as const;
export type Device = (typeof DEVICES)[number][0];
export type Growth = { shares: [year: string, share: number][]; source: string; date: string };
export type Assumptions = { accept: number; growth: Record<Device, Growth> };

const STRING = /^"[^"\\\p{Cc}]*"$/u;

/** Where the part of one device stands in the text. */
function part(text: string, device: Device): [from: number, to: number] | undefined {
  const head = new RegExp(`^\\[growth\\.${device}\\][^\\n]*\\n`, "m").exec(text);
  if (!head) return undefined;
  const from = head.index + head[0].length;
  const next = text.slice(from).search(/^\s*\[/m);
  return [from, next < 0 ? text.length : from + next];
}

const field = (name: string, value: string) => new RegExp(`^(${name}[ \\t]*=[ \\t]*)(${value})`, "m");
const SHARES = field("share", "\\{[^}\\n#]*\\}");
const ACCEPT = field("accept", "[0-9.]+");
const text = (name: string) => field(name, '"[^"\\\\\\n]*"');

/** The figures, or nothing if the text writes them in a way the form cannot change. */
export function readAssumptions(study: string): Assumptions | undefined {
  const top = study.slice(0, /^\s*\[/m.exec(study)?.index ?? study.length);
  const accept = Number(ACCEPT.exec(top)?.[2] ?? "x");
  if (Number.isNaN(accept)) return undefined;
  const growth: Partial<Record<Device, Growth>> = {};
  for (const [device] of DEVICES) {
    const at = part(study, device);
    if (!at) return undefined;
    const own = study.slice(...at);
    const found = [SHARES, text("source"), text("date")].map((field) => field.exec(own)?.[2]);
    const [share, source, date] = found;
    if (!share || !source || !date) return undefined;
    const shares: [string, number][] = [];
    for (const pair of share.slice(1, -1).split(",")) {
      const [, year, value] = /^\s*"?(\d{4})"?\s*=\s*([0-9.]+)\s*$/.exec(pair) ?? [];
      if (!year || Number.isNaN(Number(value))) return undefined;
      shares.push([year, Number(value)]);
    }
    growth[device] = { shares, source: source.slice(1, -1), date: date.slice(1, -1) };
  }
  return { accept, growth: growth as Record<Device, Growth> };
}

const share = (value: number) => String(Math.round(value * 1e4) / 1e4);

/** The text with one device's figures in place of its old ones. */
export function writeGrowth(study: string, device: Device, { shares, source, date }: Growth): string {
  const at = part(study, device);
  // What a text in quotes cannot hold is left out; the study would be refused anyway.
  const quoted = (value: string) => `"${value.replace(/["\\\p{Cc}]/gu, "")}"`;
  if (!at || !STRING.test(quoted(source))) return study;
  const pairs = shares.map(([year, value]) => `${year} = ${share(value)}`).join(", ");
  const own = study
    .slice(...at)
    .replace(SHARES, (_, name) => `${name}{ ${pairs} }`)
    .replace(text("source"), (_, name) => name + quoted(source))
    .replace(text("date"), (_, name) => name + quoted(date));
  return study.slice(0, at[0]) + own + study.slice(at[1]);
}

const HEAD = /^\[decision\][ \t]*(?:#[^\n]*)?$/m;
const PAIR = /^[a-z]+[ \t]*=[ \t]*(?:"(?:[^"\\\n]|\\[^\n])*"|\d+)[ \t]*(?:#.*)?$/;

/**
 * The text with this decision in place of the one it has, or without any; everything else stays.
 * Nothing if the text writes `stands`, the decision it has, in a way that cannot be replaced.
 */
export function writeDecision(study: string, stands: boolean, decision?: Decision): string | undefined {
  // What a person typed becomes one line of a text in quotes; JSON writes it as TOML does.
  const quoted = (value: string) => JSON.stringify(value.replace(/\p{Cc}+/gu, " ").trim());
  const own =
    decision &&
    [
      "[decision]",
      `fix = ${quoted(decision.fix)}`,
      `year = ${decision.year}`,
      `reason = ${quoted(decision.reason)}`,
      `by = ${quoted(decision.by)}`,
      `date = ${quoted(decision.date)}`,
    ].join("\n");
  const head = HEAD.exec(study);
  if (!head) {
    if (stands) return undefined;
    return own ? `${study.trimEnd()}\n\n${own}\n` : study;
  }
  // The part ends with its last pair; a comment below it belongs to what follows.
  let end = head.index + head[0].length;
  let at = end;
  for (const line of study.slice(end).split("\n").slice(1)) {
    const from = at + 1;
    at = from + line.length;
    if (/^\s*(#|$)/.test(line)) continue;
    if (/^\s*\[/.test(line)) break;
    if (!PAIR.test(line)) return undefined;
    end = at;
  }
  const [before, after] = [study.slice(0, head.index), study.slice(end)];
  return own ? before + own + after : `${before.trimEnd()}\n${after.replace(/^\n/, "")}`;
}

export const writeAccept = (study: string, accept: number) =>
  study.replace(ACCEPT, (_, name) => name + share(accept));
