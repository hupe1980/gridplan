// One core of the page: the module, opened once, answers requests one after the other.
let module;

function ask(request) {
  const bytes = new TextEncoder().encode(JSON.stringify(request));
  const at = module.input(bytes.length) >>> 0;
  new Uint8Array(module.memory.buffer, at, bytes.length).set(bytes);
  const packed = BigInt.asUintN(64, module.call());
  const text = new Uint8Array(module.memory.buffer, Number(packed >> 32n), Number(packed & 0xffffffffn));
  return JSON.parse(new TextDecoder().decode(text));
}

onmessage = async ({ data: { id, bytes, request } }) => {
  try {
    if (bytes) module = (await WebAssembly.instantiate(bytes)).instance.exports;
    postMessage({ id, ...ask(request) });
  } catch (error) {
    postMessage({ id, problems: [{ place: { en: "module", de: "Rechenkern" }, message: { en: String(error), de: String(error) } }] });
  }
};
