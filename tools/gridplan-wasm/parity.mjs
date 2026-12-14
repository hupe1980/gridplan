// The module inside the report against the program, bit for bit: every future of the
// demonstration, every fix. Usage: node parity.mjs <gridplan.wasm> <folder of the demonstration> <outcome.json>
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const [module, folder, outcome] = process.argv.slice(2);
const compiled = await WebAssembly.compile(await readFile(module));
assert.deepEqual(WebAssembly.Module.imports(compiled), [], "the module reaches for something outside");
const { exports } = await WebAssembly.instantiate(compiled);
const native = JSON.parse(await readFile(outcome, "utf8"));
const { study } = native;

function ask(request) {
  const bytes = new TextEncoder().encode(JSON.stringify(request));
  const at = exports.input(bytes.length);
  new Uint8Array(exports.memory.buffer, at >>> 0, bytes.length).set(bytes);
  const packed = BigInt.asUintN(64, exports.call());
  const answer = new Uint8Array(exports.memory.buffer, Number(packed >> 32n), Number(packed & 0xffffffffn));
  const { ok, problems } = JSON.parse(new TextDecoder().decode(answer));
  assert.equal(problems, undefined, JSON.stringify(problems));
  return ok;
}

ask({ open: { grid: await readFile(`${folder}/${study.grid}`, "utf8"), study } });
const began = performance.now();
let judged = 0;
const variants = [{ fix: null, cables: [], ...native }];
native.fixes.forEach(({ work, price, missing, left_out, ...fixed }, fix) => {
  const { cables, ...laid } = ask({ lay: { study, fix } });
  assert.deepEqual(laid, { work, price, missing, left_out });
  assert.deepEqual(cables, study.fix[fix].second_cable === undefined ? [] : work.cable_to);
  if (!left_out) variants.push({ ...fixed, fix, cables });
});
for (const { fix, cables, findings, verdict } of variants) {
  const to = findings.length / study.years.length;
  const ours = ask({ futures: { study, fix, cables, from: 1, to } });
  assert.equal(ours.length, findings.length);
  ours.forEach((finding, i) => {
    assert.deepEqual(finding, findings[i]);
  });
  assert.deepEqual(ask({ verdict: { study, findings } }), verdict);
  judged += ours.length;
}
const fixes = native.fixes.map((f) => [f.verdict, f.price?.eur ?? null]);
assert.deepEqual(ask({ cheapest: { study, without: native.verdict, fixes } }), {
  cheapest: native.cheapest,
  longest: native.longest,
});
const seconds = ((performance.now() - began) / 1000).toFixed(1);
console.log(`${judged} judgements agree with the program (${seconds} s on one core)`);
