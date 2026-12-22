// The stack's design lint: a component takes every colour, duration and font size from the tokens
// in src/design/, and every accessible name it does not show from the catalogue (src/words.ts).
// Fails on a raw colour, a raw duration, a size or weight off the type ramp, and an `aria-label`
// written as a literal. Tailwind drops an unknown class silently, so this is where it shows.
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative, resolve } from "node:path";

// GRIDPLAN_DESK_ROOT points the lint at a planted copy, to see that it fails.
const root = process.env.GRIDPLAN_DESK_ROOT ?? resolve(import.meta.dirname, "..");
const design = join(root, "src", "design");

function walk(dir: string): string[] {
  if (dir === design) return [];
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    return statSync(path).isDirectory() ? walk(path) : /\.(ts|tsx)$/.test(name) ? [path] : [];
  });
}

const rules: [RegExp, string][] = [
  [/#[0-9a-fA-F]{3,8}\b(?!-)/, "a raw colour; use a colour token"],
  [/\b(rgba?|hsla?|oklch|oklab|lab|lch|color-mix)\(/, "a raw colour; use a colour token"],
  [/\b(bg|text|border|fill|stroke|ring|outline|from|to|via)-\[#/, "a raw colour; use a colour token"],
  [
    /\b(bg|text|border|fill|stroke)-(white|black|slate|gray|zinc|neutral|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose)\b/,
    "a Tailwind colour; use a colour token",
  ],
  [/\b\d+(\.\d+)?ms\b/, "a raw duration; use --dur-fade or --dur-move"],
  [/\b(duration|delay)-(\d|\[)/, "a raw duration; use --dur-fade or --dur-move"],
  [/\btext-\[\d[^\]]*\]/, "an off-ramp font size; use the type ramp"],
  [/\btext-(xs|sm|base|lg|[2-9]?xl)\b/, "an off-ramp font size; use the type ramp"],
  [/font-size|fontSize/, "a raw font size; use the type ramp"],
  [/\bfont-(thin|extralight|light|medium|bold|extrabold|black|\[)/, "Regular and Semibold only"],
  [/\b(uppercase|tracking-)/, "no all-caps and no letter-spacing"],
  [
    /aria-label=\{?\s*["'`]|["']aria-label["']\s*:\s*["'`]/,
    "an aria-label written in the component; take it from the catalogue in words.ts",
  ],
];

const problems: string[] = [];
for (const file of walk(join(root, "src"))) {
  // The generated interface names no class.
  if (file.endsWith("schema.ts")) continue;
  readFileSync(file, "utf8")
    .split("\n")
    .forEach((line, at) => {
      // A comment may name what it forbids.
      if (/^\s*(\/\/|\*|\/\*)/.test(line)) return;
      for (const [rule, why] of rules)
        if (rule.test(line)) problems.push(`${relative(root, file)}:${at + 1}: ${why}`);
    });
}

if (problems.length > 0) {
  process.stderr.write(
    `design-lint: ${problems.length} problem(s)\n${problems.map((problem) => `  ${problem}`).join("\n")}\n`,
  );
  process.exit(1);
}
process.stdout.write("design-lint: colours, durations and sizes from the tokens, names from the catalogue\n");
