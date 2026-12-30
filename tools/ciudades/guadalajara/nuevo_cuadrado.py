#!/usr/bin/env python3
"""Haz un cuadrado nuevo de Guadalajara (F1) de principio a fin.

    venv/bin/python tools/ciudades/guadalajara/nuevo_cuadrado.py d14_10

Pasos: ficha del dossier → reconstructor (dossier + alturas MDSnE) → OSM del cuadrado (API 0.6) →
genera.py → calles.py → gente.py → mobiliario.py → [[district]] en city.toml → validate.

El relieve es de toda la ciudad (`relieve_ciudad.py`, rejilla de 8 m) y ya cubre cualquier distrito.
"""
from __future__ import annotations

import json
import os
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]                     # open-city
BASE = ROOT.parent                         # /home/potato/gta-espana
PY = BASE / "venv" / "bin" / "python"
X0, Y_TOP, CELL = 482784.0, 4500240.0, 256.0

from pyproj import Transformer  # noqa: E402

T = Transformer.from_crs(25830, 4326, always_xy=True)


def dist_xy(dist: str) -> tuple[float, float]:
    c, r = (int(v) for v in dist[1:].split("_"))
    return c * CELL, r * CELL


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
    x, z = dist_xy(dist)
    lat_c, lon_c = ll(x + 128, z + 128)
    lat_n, lon_w = ll(x, z)
    lat_s, lon_e = ll(x + CELL, z + CELL)
    print(f"{dist}: x {x:.0f}..{x+CELL:.0f} · z {z:.0f}..{z+CELL:.0f} · centro {lat_c:.6f}, {lon_c:.6f}")

    # 1. ficha del dossier
    ficha = ROOT / "reconstructor" / "data" / f"guadalajara_{dist}.json"
    try:
        ok = ficha.exists() and bool(json.loads(ficha.read_text(encoding="utf-8")))
    except (ValueError, OSError):
        ok = False
    if not ok:
        ficha.write_text(json.dumps({
            "id": f"guadalajara_{dist}", "title": f"Guadalajara — {dist} (cuadrado del casco)",
            "lat": round(lat_c, 6), "lon": round(lon_c, 6), "radius": 190, "epsg": 25830}, ensure_ascii=False, indent=2),
            encoding="utf-8")

    # 2. dossier + alturas
    rec = ROOT / "reconstructor"
    if not (rec / "data" / "dossiers" / f"guadalajara_{dist}" / "alturas-mds.json").exists():
        # el dossier sale con 2 si Overpass no contesta (osm.json): el resto sí vale
        run(["npm", "run", "dossier", "--", f"data/guadalajara_{dist}.json", "--fotos", "2"], cwd=rec,
            env={**os.environ, "npm_config_loglevel": "error"}, check=False)
        run(["npm", "run", "alturas", "--", f"data/dossiers/guadalajara_{dist}", "--mds"], cwd=rec, env={**os.environ, "npm_config_loglevel": "error"})
        if not (rec / "data" / "dossiers" / f"guadalajara_{dist}" / "alturas-mds.json").exists():
            raise SystemExit(f"el dossier de {dist} no tiene alturas-mds.json")

    # 3. OSM del cuadrado (con 20 m de margen)
    osm = BASE / "trabajo" / "guadalajara" / f"osm_{dist}.xml"
    if not osm.exists():
        la0, lo0 = ll(x - 20, z - 20)
        la1, lo1 = ll(x + CELL + 20, z + CELL + 20)
        url = f"https://api.openstreetmap.org/api/0.6/map?bbox={lo0:.6f},{min(la0, la1):.6f},{lo1:.6f},{max(la0, la1):.6f}"
        run(["curl", "-sS", "-m", "150", "-o", str(osm), url])

    # 4. scripts del distrito
    env = {**os.environ, "GDL_DIST": dist}
    for script in ("genera.py", "calles.py", "gente.py", "mobiliario.py"):
        run([str(PY), str(HERE / script)], cwd=ROOT, env=env)

    # 5. [[district]] en city.toml
    c, r = (int(v) for v in dist[1:].split("_"))
    city = ROOT / "ciudades" / "guadalajara" / "city.toml"
    s = city.read_text(encoding="utf-8")
    if f"at = [{c}, {r}]" not in s:
        s = s.rstrip("\n") + f'\n\n[[district]]\nat = [{c}, {r}]\nkind = "free"\ncars = 0\n'
        city.write_text(s, encoding="utf-8")
        print("city.toml: distrito añadido", c, r)

    # 6. validate
    run(["cargo", "run", "-q", "-p", "city_tools", "--", "validate", "guadalajara"], cwd=ROOT)


if __name__ == "__main__":
    main()
