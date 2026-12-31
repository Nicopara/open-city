#!/usr/bin/env python3
"""Villanueva de la Torre — árboles y mobiliario del distrito d0_0 (paso 6c).

Coloca piezas del juego (plane_tree, lamp, bench, bin) a lo largo del borde de
las aceras, lejos de las cajas sólidas de los edificios. Añade un grupo al final
de ciudades/villanueva_de_la_torre/scenery/d3_3.toml entre las marcas «# >>> mobiliario»
y «# <<< mobiliario» (se puede volver a ejecutar: sustituye el grupo anterior).

Uso: venv/bin/python tools/ciudades/villanueva_de_la_torre/mobiliario.py
"""
from __future__ import annotations

import math
import tomllib
from pathlib import Path

from shapely.geometry import Point, Polygon
from shapely.ops import unary_union

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "villanueva_de_la_torre"
from distrito import DIST  # noqa: E402
INI, FIN = "# >>> mobiliario", "# <<< mobiliario"


def caja(s) -> Polygon:
    cx, _, cz = s["center"]
    w, _, d = s["size"]
    a = math.radians(-s.get("yaw_deg", 0.0))
    ca, sa = math.cos(a), math.sin(a)
    pts = []
    for sx, sz in ((-w / 2, -d / 2), (w / 2, -d / 2), (w / 2, d / 2), (-w / 2, d / 2)):
        pts.append((cx + sx * ca - sz * sa, cz + sx * sa + sz * ca))
    return Polygon(pts)


def pasos(ring, cada):
    """Puntos a lo largo de un anillo, cada `cada` metros."""
    n = max(1, int(ring.length / cada))
    return [(round(ring.interpolate(i * ring.length / n).x, 1), round(ring.interpolate(i * ring.length / n).y, 1))
            for i in range(n)]


def main() -> None:
    st = tomllib.loads((CITY / "streets" / f"{DIST}.toml").read_text(encoding="utf-8"))
    sc = tomllib.loads((CITY / "scenery" / f"{DIST}.toml").read_text(encoding="utf-8"))
    solids = []
    for g in sc.get("group", []):
        for p in g.get("pieces", []):
            solids += [caja(s) for s in p.get("solid", [])]
    prohibido = unary_union(solids).buffer(0.8) if solids else None

    def libre(x, z):
        return prohibido is None or not prohibido.contains(Point(x, z))

    piezas = []
    for b in st["block"]:
        poly = Polygon([(c[0], c[1]) for c in b["corners"]])
        if not poly.is_valid:
            poly = poly.buffer(0)
        for d, kind, cada in ((2.6, "plane_tree", 34.0),
                              (1.0, "lamp", 26.0),
                              (1.1, "bench", 62.0),
                              (1.1, "bin", 70.0)):
            inner = poly.buffer(-(d + 1.2), join_style=2)
            if inner.is_empty or inner.geom_type != "Polygon":
                continue
            for x, z in pasos(inner.exterior, cada):
                if libre(x, z):
                    piezas.append({"kind": kind, "at": [x, z]})

    piezas.sort(key=lambda p: (p["kind"], p["at"][0], p["at"][1]))
    lines = [INI, "[[group]]", 'name = "Árboles y mobiliario"', "pieces = ["]
    for p in piezas:
        extra = ", height = 9.0" if p["kind"] == "plane_tree" else ""
        lines.append(f'    {{ kind = "{p["kind"]}", at = [{p["at"][0]}, {p["at"][1]}]{extra} }},')
    lines += ["]", FIN]

    path = CITY / "scenery" / f"{DIST}.toml"
    txt = path.read_text(encoding="utf-8")
    if INI in txt and FIN in txt:
        a, b = txt.index(INI), txt.index(FIN) + len(FIN)
        txt = txt[:a].rstrip() + "\n" + txt[b:].lstrip("\n")
        txt = txt.rstrip() + "\n"
    txt = txt.rstrip() + "\n\n" + "\n".join(lines) + "\n"
    path.write_text(txt, encoding="utf-8")
    cuenta = {}
    for p in piezas:
        cuenta[p["kind"]] = cuenta.get(p["kind"], 0) + 1
    print("piezas", len(piezas), cuenta)


if __name__ == "__main__":
    main()
