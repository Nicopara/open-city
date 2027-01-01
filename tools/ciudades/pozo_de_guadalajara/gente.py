#!/usr/bin/env python3
"""Pozo de Guadalajara — paseos de gente del distrito activo (POZ_DIST) (paso 6b).

Lee las manzanas (aceras) de ciudades/pozo_de_guadalajara/streets/d3_3.toml y saca un
recorrido cerrado por el interior de cada acera (a 1,7 m del bordillo), con su
número de paseantes. No cruza calzadas: cada paseo da la vuelta a su manzana.

Uso: venv/bin/python tools/ciudades/pozo_de_guadalajara/gente.py
"""
from __future__ import annotations

import math
import tomllib
from pathlib import Path

from shapely.geometry import Point, Polygon

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "pozo_de_guadalajara"
from distrito import DIST  # noqa: E402
CATEDRAL = (-9999.0, -9999.0)    # sin monumento propio todavía (el castillo de Pozo de Guadalajara va en el paso 4)


def main() -> None:
    st = tomllib.loads((CITY / "streets" / f"{DIST}.toml").read_text(encoding="utf-8"))
    blocks = []
    for b in st["block"]:
        pts = [(c[0], c[1]) for c in b["corners"]]
        p = Polygon(pts)
        if not p.is_valid:
            p = p.buffer(0)
        blocks.append((b["name"], p))

    out = ["# Generado por tools/ciudades/pozo_de_guadalajara/gente.py — no se edita a mano.",
           f"# Paseos de gente del distrito {DIST}: vueltas por el interior de cada acera (sin cruzar calzada).", ""]
    n_routes = 0
    total_walkers = 0
    for name, poly in blocks:
        inner = poly.buffer(-1.7, join_style=2)
        if inner.is_empty:
            continue
        if inner.geom_type == "MultiPolygon":
            inner = max(inner.geoms, key=lambda g: g.area)
        if inner.geom_type != "Polygon" or inner.area < 40:
            continue
        ring = inner.simplify(0.8).exterior
        pts = [(round(x, 1), round(z, 1)) for x, z in list(ring.coords)[:-1]]
        if len(pts) < 4:
            continue
        per = Polygon(pts).length
        walkers = max(2, min(10, round(per / 70)))
        total_walkers += walkers
        n_routes += 1
        out.append("[[route]]")
        out.append(f'name = "Vuelta a la acera de la {name.lower()}"')
        out.append(f"walkers = {walkers}")
        out.append("points = [" + ", ".join(f"[{x}, {z}]" for x, z in pts) + "]")
        out.append("")
        # parada en el punto más cercano al Catedral (si la manzana es la suya)
        d_pal = poly.distance(Point(*CATEDRAL))
        if d_pal < 25:
            i = min(range(len(pts)), key=lambda k: math.hypot(pts[k][0] - CATEDRAL[0], pts[k][1] - CATEDRAL[1]))
            dx, dz = CATEDRAL[0] - pts[i][0], CATEDRAL[1] - pts[i][1]
            facing = math.degrees(math.atan2(dx, -dz)) % 360.0   # 0 sur, 90 este, 180 norte
            out.append("[[route.pause]]")
            out.append(f"point = {i}")
            out.append("seconds = 8.0")
            out.append(f"facing_deg = {facing:.0f}")
            out.append("")

    (CITY / "crowd").mkdir(exist_ok=True)
    (CITY / "crowd" / f"{DIST}.toml").write_text("\n".join(out), encoding="utf-8")
    print(f"paseos {n_routes}, paseantes {total_walkers}")


if __name__ == "__main__":
    main()
