# /// script
# requires-python = ">=3.11,<3.14"
# dependencies = ["pandapower==3.5.6", "simbench==1.6.3"]
# ///
"""Writes the invented street of the tests as pandapower writes it and as SimBench's tables.

usage: uv run --script tools/checks/exports.py crates/gridplan/tests/exports
"""
import pathlib
import sys
import warnings

import pandapower as pp
from simbench import converter

warnings.filterwarnings("ignore")
out = pathlib.Path(sys.argv[1])
net = pp.create_empty_network(name="Erfundene Straße")
mv = pp.create_bus(net, 20, name="MV1 Bus 1", subnet="MV1", voltLvl=5)
lv = pp.create_bus(net, 0.4, name="LV1 Bus 0", subnet="LV1", voltLvl=7)
pp.create_ext_grid(net, mv, vm_pu=1.0, name="MV1 grid", subnet="MV1", voltLvl=5)
trafo = pp.create_transformer(net, mv, lv, "0.25 MVA 20/0.4 kV", name="LV1 Trafo 1", subnet="LV1", voltLvl=6)
# German distribution transformers are wound Dyn5; SimBench's tables cannot say so.
net.trafo.at[trafo, "vector_group"] = "Dyn5"
n = 0
for feeder in range(2):
    before = lv
    for k in range(6):
        n += 1
        bus = pp.create_bus(net, 0.4, name=f"LV1 Bus {n}", subnet="LV1", voltLvl=7)
        pp.create_line(net, before, bus, 0.05 if k else 0.1, "NAYY 4x50 SE", name=f"LV1 Line {n}", subnet="LV1", voltLvl=7)
        pp.create_load(net, bus, p_mw=0.002, q_mvar=0.0005, name=f"LV1 Load {n}", subnet="LV1", voltLvl=7)
        before = bus
pp.runpp(net)
(out / "street").mkdir(parents=True, exist_ok=True)
pp.to_json(net, str(out / "street.pandapower.json"))
converter.pp2csv(net, str(out / "street"), export_pp_std_types=False)
# What gridflow does not read is left out.
for extra in ["Coordinates.csv", "NodePFResult.csv"]:
    (out / "street" / extra).unlink(missing_ok=True)
