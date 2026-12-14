# /// script
# requires-python = ">=3.11,<3.14"
# dependencies = ["pandapower==3.5.6", "simbench==1.6.3"]
# ///
"""Answers the six low-voltage grids of SimBench, from their tables and from pandapower's file,
and once more four-wire (TN-C-S, every home earthed through 10 Ω).

SimBench: Meinecke et al., SimBench - A Benchmark Dataset of Electric Power Systems to Compare
Innovative Solutions Based on Power Flow Analysis. Energies 13(12):3290 (2020). The data is under
ODbL 1.0 and comes with the Python package; none of it is in this repository.

usage: grids.py GRIDPLAN FOLDER
"""

import json
import pathlib
import subprocess
import sys
import warnings

import pandapower as pp
import simbench
from simbench import converter

GRIDS = ["rural1", "rural2", "rural3", "semiurb4", "semiurb5", "urban6"]
# The same rules for every grid; the sizes are usual ones, the rates those of the demonstration.
RULES = """
[prices]
cable_m = 150
transformer = { 250 = 25000, 400 = 30000, 630 = 37000, 800 = 45000 }
source = "invented"
date = "2026-12"

[[fix]]
name = "cable"
second_cable = 0.65

[[fix]]
name = "transformer"
transformer_steps = 1

[[fix]]
name = "both"
second_cable = 0.65
transformer_steps = 1
"""
# Four-wire: the neutral as large as a phase, as in NAYY 4x150, and a foundation earth electrode at
# every home. Both invented here.
CABLE = '\n[cable]\nneutral = 1.0\nsource = "invented"\ndate = "2026-12"\n'
EARTHING = '\n[earthing]\ncustomer_ohm = 10\nsource = "invented"\ndate = "2026-12"\n'
GROWTH = {"heat_pump": "2026 = 0.05, 2045 = 0.60", "car": "2026 = 0.05, 2045 = 0.70", "solar": "2026 = 0.10, 2045 = 0.40"}


def answer(gridplan: str, grid: pathlib.Path, study: pathlib.Path, four_wire: bool = False) -> dict:
    study.unlink(missing_ok=True)
    subprocess.run([gridplan, "new", grid], check=True, capture_output=True)
    # The statement about the neutral, the growth and the accepted share are invented here.
    text = study.read_text().replace('source = ""', 'source = "invented"').replace('date = ""', 'date = "2026-12"')
    text = text.replace("accept = 0.0", "accept = 0.1")
    for device, share in GROWTH.items():
        head, tail = text.split(f"[growth.{device}]\nshare = {{ }}")
        text = f"{head}[growth.{device}]\nshare = {{ {share} }}{tail}"
    if four_wire:
        text += ("" if "\n[cable]" in text else CABLE) + EARTHING
    study.write_text(text + RULES)
    run = subprocess.run([gridplan, "run", study, "--json"], check=True, capture_output=True, text=True)
    return json.loads(run.stdout)


def changed(three: dict, four: dict) -> str:
    """Four-wire against three-wire: the year it holds until, and broken futures in the year three-wire breaks first."""
    until = four["until"] or "not now"
    first = (three["first_break"] or {}).get("year")
    if first is None:
        return str(until)
    count = {y["year"]: y["broken"] / y["futures"] for y in three["years"]}
    other = {y["year"]: y["broken"] / y["futures"] for y in four["years"]}
    if first not in other:
        return str(until)
    return f"{until} {100 * (other[first] - count[first]):+.0f}"


def exported(folder: pathlib.Path, name: str) -> tuple[pathlib.Path, pathlib.Path]:
    """The grid as SimBench's tables and as pandapower's file."""
    net = simbench.get_simbench_net(f"1-LV-{name}--0-no_sw")
    tables, file = folder / name, folder / f"{name}.pandapower.json"
    tables.mkdir(exist_ok=True)
    converter.pp2csv(net, str(tables), export_pp_std_types=False)
    pp.to_json(net, str(file))
    return tables, file


def main() -> None:
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    warnings.filterwarnings("ignore")
    folder = pathlib.Path(sys.argv[2])
    folder.mkdir(parents=True, exist_ok=True)
    print(f"{'grid':<10} homes  solar  large  filled  holds until  same  four-wire  first limit; what each rule comes to")
    for name in GRIDS:
        tables, file = exported(folder, name)
        out = answer(sys.argv[1], tables, folder / f"{name}.toml")
        # pandapower's file names the windings of the transformer, SimBench's tables do not.
        same = answer(sys.argv[1], file, file.with_suffix(".toml"))["verdict"] == out["verdict"]
        four = answer(sys.argv[1], tables, folder / f"{name}.toml", four_wire=True)["verdict"]
        verdict, large = out["verdict"], [h for h in out["hints"] if "three times" in h["text"]["en"]]
        first = verdict["first_break"] or {"limit": "none"}
        fixes = []
        for fixed in out["fixes"]:
            work, until = fixed["work"], fixed["verdict"]["until"] or "not now"
            did = [*(f"node {node}" for node in work["cable_to"]), *([f"{work['transformer_kva']:g} kVA"] if work["transformer_kva"] else [])]
            why = fixed["left_out"]
            fixes.append(f"{fixed['fix']['name']}: " + (why["en"] if why else f"{', '.join(did)}, {work['cable_m'] or 0:.0f} m, until {until}"))
        print(
            f"{name:<10} {out['homes']:>5}  {out['roofs']:>5}  {len(large[0]['elements']) if large else 0:>5}"
            f"  {len(out['filled']):>6}  {verdict['until'] or 'not now':>11}  {'yes' if same else 'no':>4}  {changed(verdict, four):>9}  {first['limit']}; "
            + "; ".join(fixes)
        )


if __name__ == "__main__":
    main()
