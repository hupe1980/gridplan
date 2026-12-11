# /// script
# requires-python = ">=3.11,<3.15"
# dependencies = ["h5py==3.15.1", "numpy==2.3.5"]
# ///
"""Peaks of measured homes, the yardstick of the tests in gridplan-core's home.rs.

Data: WPuQ, 38 houses with heat pumps in Lower Saxony, 2018 to 2020. Schlemminger, Ohrdes,
Schneider, Knoop: Dataset on electrical single-family house and heat pump load profiles in
Germany. Scientific Data 9:56 (2022), CC BY 4.0, https://zenodo.org/records/5642902.

usage: homes.py FOLDER    (1.4 GB are downloaded there once)
"""

import datetime
import hashlib
import pathlib
import sys
import urllib.request

RECORD = "https://zenodo.org/api/records/5642902/files/{}/content"
# The MD5 sums the record publishes. A file that differs is never opened.
FILES = {
    "2018_data_15min.hdf5": "b155e0e6e6ee835612bd9b39100e6af8",
    "2019_data_15min.hdf5": "f8971419fa5138c9e69be58a79e2e5a8",
    "2020_data_15min.hdf5": "404468c09dd4cb467828144fce6378c2",
}
ZONE = 3600  # The data is in UTC, the houses are in CET.
QUARTERS = 96


def fetch(folder: pathlib.Path) -> list[pathlib.Path]:
    folder.mkdir(parents=True, exist_ok=True)
    paths = []
    for name, expected in FILES.items():
        path = folder / name
        if not path.exists():
            print(f"fetching {name}", file=sys.stderr)
            part = path.with_suffix(".part")
            with urllib.request.urlopen(RECORD.format(name)) as source, part.open("wb") as target:
                while block := source.read(1 << 20):
                    target.write(block)
            part.rename(path)
        with path.open("rb") as file:
            if hashlib.file_digest(file, "md5").hexdigest() != expected:
                sys.exit(f"{path}: the checksum differs from the published one; delete it and try again")
        paths.append(path)
    return paths


def read(paths, meter):
    """kW by house, day, quarter of an hour and phase; NaN where nothing was measured."""
    import h5py
    import numpy as np

    rows = {}
    for path in paths:
        with h5py.File(path) as file:
            for house, meters in file["NO_PV"].items():
                if meter not in meters:
                    continue
                table = meters[meter]["table"][:]
                if "P_1" in table.dtype.names:
                    power = np.stack([table[f"P_{k}"] for k in (1, 2, 3)], axis=1)
                else:
                    power = np.repeat(table["P_TOT"][:, None] / 3, 3, axis=1)
                rows.setdefault(house, []).append((table["index"] + ZONE, power / 1e3))
    first = min(t[0] for parts in rows.values() for t, _ in parts) // 86400
    last = max(t[-1] for parts in rows.values() for t, _ in parts) // 86400
    found = np.full((len(rows), (last - first + 1) * QUARTERS, 3), np.nan)
    for house, parts in zip(found, rows.values()):
        for time, power in parts:
            house[(time - first * 86400) // 900] = power
    days = [datetime.date(1970, 1, 1) + datetime.timedelta(int(first) + d) for d in range(last - first + 1)]
    return found.reshape(len(rows), -1, QUARTERS, 3), days


def peaks(power, days, homes, rng, groups=2000):
    """Highest 30-minute mean per home within five of the days: total and worst phase, median."""
    import numpy as np

    half_hours = power.reshape(*power.shape[:2], QUARTERS // 2, 2, 3).mean(3)
    found = []
    while len(found) < groups:
        five = rng.choice(days, 5, replace=False)
        complete = np.flatnonzero(np.isfinite(half_hours[:, five]).all((1, 2, 3)))
        if len(complete) < homes:
            continue
        # How a house is connected to the phases of a street is random.
        chosen = rng.choice(complete, homes, replace=False)
        total = sum(np.roll(half_hours[house][five], rng.integers(3), -1) for house in chosen)
        found.append((total.sum(-1).max() / homes, total.max() / homes))
    return np.median(found, axis=0)


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    paths = fetch(pathlib.Path(sys.argv[1]))
    import numpy as np

    rng = np.random.default_rng(1)
    household, days = read(paths, "HOUSEHOLD")
    working = [
        n for n, day in enumerate(days)
        if day.weekday() < 5 and day.month in (11, 12, 1, 2)
        and (day.month, day.day) not in [(12, d) for d in range(23, 32)] + [(1, d) for d in range(1, 7)]
    ]
    hours = np.nanmean(household[:, working].sum(-1), axis=(0, 1)).reshape(24, -1).mean(1)
    above = (hours - 0.15) / (hours.max() - 0.15)
    print(f"{len(household)} houses, {len(working)} working days from November to February")
    print("household by hour, kW:         ", " ".join(f"{h:.2f}" for h in hours))
    print("above 0.15 kW standby, relative:", " ".join(f"{h:.2f}" for h in above))
    print("\nhighest 30-minute mean per home within five days, kW (median)")
    print("                      homes  total  worst phase")
    for homes in (1, 3, 10, 20, 30):
        total, phase = peaks(household, working, homes, rng)
        print(f"households            {homes:>5}  {total:>5.2f}  {phase:>5.2f}")
    heat_pump, _ = read(paths, "HEATPUMP")
    mean = np.nanmean(heat_pump[:, working].sum(-1), axis=(0, 2))
    coldest = [working[n] for n in np.argsort(-mean)[:20]]
    for homes in (1, 3, 10, 20, 28):
        total, phase = peaks(heat_pump, coldest, homes, rng)
        print(f"heat pumps, 20 days*  {homes:>5}  {total:>5.2f}  {phase:>5.2f}")
    print("* the working days on which the heat pumps used most")


if __name__ == "__main__":
    main()
