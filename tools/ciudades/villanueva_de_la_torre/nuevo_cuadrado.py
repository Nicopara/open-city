#!/usr/bin/env python3
"""Haz un cuadrado nuevo de Villanueva de la Torre (F1) de principio a fin.

    venv/bin/python tools/ciudades/villanueva_de_la_torre/nuevo_cuadrado.py d0_0

Pasos: ficha del dossier → reconstructor (dossier + alturas MDSnE) → OSM del cuadrado (API 0.6) →
genera.py → calles.py → gente.py → mobiliario.py → [[district]] en city.toml → validate.
El relieve es de toda la ciudad (`relieve_ciudad.py`, rejilla de 2 m, 512 × 512 m).
"""
from __future__ import annotations

import json
import os
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
BASE = ROOT.parent
PY = BASE / "venv" / "bin" / "python"
X0, Y_TOP, CELL = 473086.0, 4493445.0, 256.0

from pyproj import Transformer  # noqa: E402

T = Transformer.from_crs(25830, 4326, always_xy=True)


def ll(x: float, y: float) -> tuple[float, float]:
    lon, lat = T.transform(X0 + x, Y_TOP - y)
    return lat, lon


def run(cmd, cwd=None, env=None, check=True) -> int:
    print("+", " ".join(str(c) for c in cmd)[:160], flush=True)
    r = subprocess.run(cmd, cwd=cwd, env=env)
    if check and r.returncode != 0:
        raise SystemExit(f"falló ({r.returncode}): {' '.join(str(c) for c in cmd)[:120]}")
    return r.returncode


def main() -> None:
    dist = sys.argv[1]
    c, r = (int(v) for v in dist[1:].split("_"))
    x, z = c * CELL, r * CELL
    lat_c, lon_c = ll(x + 128, z + 128)
    print(f"{dist}: x {x:.0f}..{x+CELL:.0f} · z {z:.0f}..{z+CELL:.0f} · centro {lat_c:.6f}, {lon_c:.6f}")

    ficha = ROOT / "reconstructor" / "data" / f"villanueva_de_la_torre_{dist}.json"
    try:
        ok = ficha.exists() and bool(json.loads(ficha.read_text(encoding="utf-8")))
    except (ValueError, OSError):
        ok = False
    if not ok:
        ficha.write_text(json.dumps({
            "id": f"villanueva_de_la_torre_{dist}", "title": f"Villanueva de la Torre — {dist} (cuadrado del casco)",
            "lat": round(lat_c, 6), "lon": round(lon_c, 6), "radius": 190, "epsg": 25830}, ensure_ascii=False, indent=2),
            encoding="utf-8")

    rec = ROOT / "reconstructor"
    if not (rec / "data" / "dossiers" / f"villanueva_de_la_torre_{dist}" / "alturas-mds.json").exists():
        run(["npm", "run", "dossier", "--", f"data/villanueva_de_la_torre_{dist}.json", "--fotos", "2"], cwd=rec,
            env={**os.environ, "npm_config_loglevel": "error"}, check=False)
        run(["npm", "run", "alturas", "--", f"data/dossiers/villanueva_de_la_torre_{dist}", "--mds"], cwd=rec,
            env={**os.environ, "npm_config_loglevel": "error"})
        if not (rec / "data" / "dossiers" / f"villanueva_de_la_torre_{dist}" / "alturas-mds.json").exists():
            raise SystemExit(f"el dossier de {dist} no tiene alturas-mds.json")

    osm = BASE / "trabajo" / "villanueva_de_la_torre" / f"osm_{dist}.xml"
    if not osm.exists():
        la0, lo0 = ll(x - 20, z - 20)
        la1, lo1 = ll(x + CELL + 20, z + CELL + 20)
        url = (f"https://api.openstreetmap.org/api/0.6/map?bbox={lo0:.6f},{min(la0, la1):.6f},"
               f"{lo1:.6f},{max(la0, la1):.6f}")
        run(["curl", "-sS", "-m", "150", "-o", str(osm), url])

    env = {**os.environ, "VLL_DIST": dist}
    for script in ("genera.py", "calles.py", "gente.py", "mobiliario.py"):
        run([str(PY), str(HERE / script)], cwd=ROOT, env=env)

    city = ROOT / "ciudades" / "villanueva_de_la_torre" / "city.toml"
    s = city.read_text(encoding="utf-8")
    if f"at = [{c}, {r}]" not in s:
        s = s.rstrip("\n") + f'\n\n[[district]]\nat = [{c}, {r}]\nkind = "free"\ncars = 0\n'
        city.write_text(s, encoding="utf-8")
        print("city.toml: distrito añadido", c, r)

    run(["cargo", "run", "-q", "-p", "city_tools", "--", "validate", "villanueva_de_la_torre"], cwd=ROOT)


if __name__ == "__main__":
    main()
