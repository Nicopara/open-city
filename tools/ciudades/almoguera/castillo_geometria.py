#!/usr/bin/env python3
"""Castillo de Almoguera — geometría de la versión high poly (paso 4b).

En Almoguera el castillo no tiene partes catastrales: en OSM es un nodo (`historic=castle`) rodeado de
murallas (`barrier=city_wall` y `barrier=wall`) con torres pequeñas en los cubos. Este programa lee las murallas
de `trabajo/almoguera/osm_d3_1.xml`, las convierte en muros de 2,2 m de grosor y 7 m de alto (el láser da 6-7 m)
con almenas, y levanta las torres (recintos de menos de 12 m²) a 10 m (el máximo del MDSnE en el cerro).

Uso: venv/bin/python tools/ciudades/almoguera/castillo_geometria.py
"""
from __future__ import annotations

import json
import math
import xml.etree.ElementTree as ET
from pathlib import Path

import mapbox_earcut as earcut
import numpy as np
from shapely.geometry import LineString, Polygon
from shapely.geometry.polygon import orient

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "almoguera"
OUT = ROOT.parent / "trabajo" / "almoguera" / "castillo_high_geo.json"
OSM = ROOT.parent / "trabajo" / "almoguera" / "osm_d3_1.xml"
import tomllib  # noqa: E402

X0, Y_TOP = 500797.0, 4461083.0
MATS = {k: ([], []) for k in ("piedra",)}
H_MURO = 7.0
H_TORRE = 10.0
GROSOR = 2.2


def make_ground():
    t = tomllib.loads((CITY / "relief.toml").read_text(encoding="utf-8"))
    rx0, rz0 = t["at"]
    cell = float(t["cell"])
    h = np.array(t["heights"], dtype=float)
    rows, cols = h.shape

    def ground(x, z):
        u = np.clip((x - rx0) / cell, 0, cols - 1)
        v = np.clip((z - rz0) / cell, 0, rows - 1)
        j = np.minimum(u.astype(int), cols - 2)
        i = np.minimum(v.astype(int), rows - 2)
        fu, fv = u - j, v - i
        nw, ne, sw, se = h[i, j], h[i, j + 1], h[i + 1, j], h[i + 1, j + 1]
        return np.where(fu + fv <= 1, nw + (ne - nw) * fu + (sw - nw) * fv,
                        se + (sw - se) * (1 - fu) + (ne - se) * (1 - fv))

    return ground


def add_quad(mat, a, b, c, d):
    vs, fs = MATS[mat]
    i = len(vs)
    vs.extend([list(a), list(b), list(c), list(d)])
    fs.append([i, i + 1, i + 2, i + 3])


def add_walls(mat, ring, holes, y0, y1):
    for r in [ring] + holes:
        n = len(r)
        for i in range(n):
            a, b = r[i], r[(i + 1) % n]
            add_quad(mat, (a[0], y0, a[1]), (b[0], y0, b[1]), (b[0], y1, b[1]), (a[0], y1, a[1]))


def add_cap(mat, ring, holes, y):
    rings = [ring] + holes
    verts = np.array([p for r in rings for p in r], dtype=np.float64)
    ends = np.cumsum([len(r) for r in rings]).astype(np.uint32)
    tri = earcut.triangulate_float64(verts, ends)
    vs, fs = MATS[mat]
    for k in range(0, len(tri), 3):
        i0, i1, i2 = (int(t) for t in tri[k:k + 3])
        i = len(vs)
        vs.extend([[verts[i0][0], y, verts[i0][1]], [verts[i1][0], y, verts[i1][1]], [verts[i2][0], y, verts[i2][1]]])
        fs.append([i, i + 1, i + 2])


def add_oriented_box(mat, cx, cz, tx, tz, nx, nz, w, d, y0, y1):
    a = (cx - tx * w / 2 - nx * 0.05, cz - tz * w / 2 - nz * 0.05)
    b = (cx + tx * w / 2 - nx * 0.05, cz + tz * w / 2 - nz * 0.05)
    c = (cx + tx * w / 2 + nx * d, cz + tz * w / 2 + nz * d)
    e = (cx - tx * w / 2 + nx * d, cz - tz * w / 2 + nz * d)
    add_walls(mat, [a, b, c, e], [], y0, y1)
    add_cap(mat, [a, b, c, e], [], y1)


def add_merlones(ring, y, paso=2.6, ancho=1.0, alto=0.85, fondo=0.45):
    poly = orient(Polygon(ring), 1.0)
    r = list(poly.exterior.coords)[:-1]
    n = len(r)
    for i in range(n):
        a, b = r[i], r[(i + 1) % n]
        dx, dz = b[0] - a[0], b[1] - a[1]
        L = math.hypot(dx, dz)
        if L < 2.0:
            continue
        tx, tz = dx / L, dz / L
        nx, nz = tz, -tx
        k = max(1, int(round(L / paso)))
        for j in range(k):
            s = L * (j + 0.5) / k
            px, pz = a[0] + tx * s, a[1] + tz * s
            add_oriented_box("piedra", px, pz, tx, tz, nx, nz, ancho, fondo + 0.1, y, y + alto)


def main() -> None:
    ground = make_ground()
    root = ET.parse(OSM).getroot()
    nodes = {n.get("id"): (float(n.get("lat")), float(n.get("lon"))) for n in root.findall("node")}
    from pyproj import Transformer

    T = Transformer.from_crs(4326, 25830, always_xy=True)
    muros, torres = [], []
    for w in root.findall("way"):
        t = {x.get("k"): x.get("v") for x in w.findall("tag")}
        if t.get("barrier") not in ("city_wall", "wall"):
            continue
        pts = []
        for nd in w.findall("nd"):
            ll = nodes.get(nd.get("ref"))
            if ll is None:
                continue
            x, y = T.transform(ll[1], ll[0])
            pts.append((x - X0, Y_TOP - y))
        if len(pts) < 2:
            continue
        gx = [p[0] for p in pts]
        gz = [p[1] for p in pts]
        area = 0.5 * abs(sum(gx[i] * gz[(i + 1) % len(gx)] - gx[(i + 1) % len(gx)] * gz[i] for i in range(len(gx)))) \
            if len(gx) > 2 else 0.0
        diam = max(max(gx) - min(gx), max(gz) - min(gz))
        if area < 12.0 and diam < 5.0:
            torres.append(pts)
        else:
            muros.append(pts)

    info = []
    for pts, alto, kind in [(m, H_MURO, "muro") for m in muros] + [(t, H_TORRE, "torre") for t in torres]:
        line = LineString(pts) if pts[0] != pts[-1] else LineString(pts + [pts[0]])
        poly = line.buffer(GROSOR / 2, cap_style=2, join_style=2)
        if poly.geom_type == "MultiPolygon":
            poly = max(poly.geoms, key=lambda g: g.area)
        if poly.is_empty or poly.area < 4.0:
            continue
        poly = orient(poly, 1.0)
        ring = [(round(x, 2), round(z, 2)) for x, z in list(poly.exterior.coords)[:-1]]
        if len(ring) < 3:
            continue
        cen = poly.centroid
        base = float(ground(cen.x, cen.y)) - 0.3
        top = base + alto
        add_walls("piedra", ring, [], base, top)
        add_cap("piedra", ring, [], top)
        add_merlones(ring, top)
        info.append({"kind": kind, "n": len(ring), "base": round(base, 2), "top": round(top, 2),
                     "area": round(poly.area, 1), "centro": [round(cen.x, 1), round(cen.y, 1)], "ring": ring})

    OUT.write_text(json.dumps({"parts": info, "mats": MATS}, ensure_ascii=False), encoding="utf-8")
    ntri = sum(len(f) - 2 for vs, fs in MATS.values() for f in fs)
    print("muros", len([i for i in info if i["kind"] == "muro"]), "torres", len([i for i in info if i["kind"] == "torre"]),
          "; vértices", sum(len(v) for v, _ in MATS.values()), "; triángulos ~", ntri, "→", OUT)


if __name__ == "__main__":
    main()
