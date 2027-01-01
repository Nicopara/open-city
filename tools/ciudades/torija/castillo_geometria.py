#!/usr/bin/env python3
"""Castillo de Torija — geometría de la versión high poly (paso 4b).

Lee las partes catastrales del castillo: 7404001VL9170S_part1 (948 m², 83 vértices, MDSnE p50 19 m, máx 21) y
7404001VL9170S_part2 (169 m², 86 vértices, p50 27 m, máx 29), el relieve del juego y escribe un JSON con mallas por
material (piedra, ventana) que luego monta tools/ciudades/torija/castillo_high.js en Baku. Muralla con almenas
siguiendo la planta real, cuatro torres cilíndricas en las esquinas a 21 m y la torre del homenaje (parte 2) a 27 m,
con el patio de armas a cielo abierto.

Uso: venv/bin/python tools/ciudades/torija/castillo_geometria.py
"""
from __future__ import annotations

import json
import math
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

import mapbox_earcut as earcut
import numpy as np
from shapely.geometry import Point, Polygon
from shapely.geometry.polygon import orient

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "torija"
DOSS = ROOT / "reconstructor" / "data" / "dossiers" / "torija_d4_4"
OUT = ROOT.parent / "trabajo" / "torija" / "castillo_high_geo.json"
import tomllib  # noqa: E402

X0, Y_TOP = 496083.0, 4511370.0
PARTS = {"7404001VL9170S_part1": "castillo", "7404001VL9170S_part2": "torre"}
MATS = {k: ([], []) for k in ("piedra", "ventana")}


def make_ground():
    """Sampler bilineal sobre ciudades/guadalajara/relief.toml (el mismo que usa genera.py)."""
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


def local(tag: str) -> str:
    return tag.rsplit("}", 1)[-1]


def rp(text: str):
    v = [float(t) for t in text.split()]
    pts = [(v[i] - X0, Y_TOP - v[i + 1]) for i in range(0, len(v) - 1, 2)]
    if pts and pts[0] == pts[-1]:
        pts = pts[:-1]
    return pts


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


def add_box(mat, x0, z0, x1, z1, y0, y1):
    add_walls(mat, [(x0, z0), (x1, z0), (x1, z1), (x0, z1)], [], y0, y1)
    add_cap(mat, [(x0, z0), (x1, z0), (x1, z1), (x0, z1)], [], y1)


def add_prism(mat, cx, cz, r, y0, y1, n=12):
    ring = [(cx + r * math.cos(2 * math.pi * k / n), cz + r * math.sin(2 * math.pi * k / n)) for k in range(n)]
    add_walls(mat, ring, [], y0, y1)
    add_cap(mat, ring, [], y1)


def rect_frame(ring):
    """Marco local de un polígono: centro, ejes u/v y semilados (u = lado más largo)."""
    p = Polygon(ring).minimum_rotated_rectangle
    c = list(p.exterior.coords)[:4]
    cx, cz = p.centroid.x, p.centroid.y
    a = (c[1][0] - c[0][0], c[1][1] - c[0][1])
    b = (c[2][0] - c[1][0], c[2][1] - c[1][1])
    la, lb = math.hypot(*a), math.hypot(*b)
    if la >= lb:
        u, v, hu, hv = (a[0] / la, a[1] / la), (b[0] / lb, b[1] / lb), la / 2, lb / 2
    else:
        u, v, hu, hv = (b[0] / lb, b[1] / lb), (a[0] / la, a[1] / la), lb / 2, la / 2
    return cx, cz, u, v, hu, hv


def lpt(C, u, v, s, t):
    return (C[0] + u[0] * s + v[0] * t, C[1] + u[1] * s + v[1] * t)


def add_oriented_box(mat, cx, cz, tx, tz, nx, nz, w, d, y0, y1):
    a = (cx - tx * w / 2 - nx * 0.05, cz - tz * w / 2 - nz * 0.05)
    b = (cx + tx * w / 2 - nx * 0.05, cz + tz * w / 2 - nz * 0.05)
    c = (cx + tx * w / 2 + nx * d, cz + tz * w / 2 + nz * d)
    e = (cx - tx * w / 2 + nx * d, cz - tz * w / 2 + nz * d)
    add_walls(mat, [a, b, c, e], [], y0, y1)
    add_cap(mat, [a, b, c, e], [], y1)


def add_windows(part, rows=(2.1, 8.1), w=1.25, h=1.75):
    """Ventanas a lo largo de cada lado del contorno real (no del rectángulo mínimo)."""
    base = part["base"]
    poly = orient(Polygon(part["ring"]), 1.0)
    ring = list(poly.exterior.coords)[:-1]
    n_edges = len(ring)
    for i in range(n_edges):
        a, b = ring[i], ring[(i + 1) % n_edges]
        dx, dz = b[0] - a[0], b[1] - a[1]
        L = math.hypot(dx, dz)
        if L < 4.0:
            continue
        tx, tz = dx / L, dz / L
        nx, nz = tz, -tx          # normal hacia fuera de un anillo CCW en (x, z)
        n = max(1, int(L / 4.2))
        for k in range(n):
            s = L * (k + 0.5) / n
            px, pz = a[0] + tx * s, a[1] + tz * s
            for r in rows:
                add_oriented_box("ventana", px, pz, tx, tz, nx, nz, w, 0.18, base + r, base + r + h)


def add_cornice(part, out=0.35, y0=None, y1=None):
    ring = part["ring"]
    poly = Polygon(ring).buffer(out, join_style=2)
    ext = list(poly.exterior.coords)[:-1]
    y0 = part["top"] - 0.55 if y0 is None else y0
    y1 = part["top"] + 0.25 if y1 is None else y1
    add_walls("piedra", ext, [], y0, y1)
    add_cap("piedra", ext, [ring], y1)


def add_hip_roof(part, rise=2.2):
    cx, cz, u, v, hu, hv = rect_frame(part["ring"])
    C = (cx, cz)
    y = part["top"] + 0.25
    if hu >= hv:
        rh = max(0.0, hu - hv)
        R1, R2 = lpt(C, u, v, -rh, 0), lpt(C, u, v, rh, 0)
        E = [lpt(C, u, v, -hu, -hv), lpt(C, u, v, hu, -hv), lpt(C, u, v, hu, hv), lpt(C, u, v, -hu, hv)]
    else:
        rh = max(0.0, hv - hu)
        R1, R2 = lpt(C, u, v, 0, -rh), lpt(C, u, v, 0, rh)
        E = [lpt(C, u, v, -hu, -hv), lpt(C, u, v, hu, -hv), lpt(C, u, v, hu, hv), lpt(C, u, v, -hu, hv)]
    yt = y + rise
    for i in range(4):
        a, b = E[i], E[(i + 1) % 4]
        # los dos lados largos van al alero; los cortos a las faldas triangulares
        if hu >= hv:
            if i in (0, 2):
                add_quad("teja", (a[0], y, a[1]), (b[0], y, b[1]), (R2[0], yt, R2[1]), (R1[0], yt, R1[1]))
            else:
                r = R1 if i == 1 else R2
                add_quad("teja", (a[0], y, a[1]), (b[0], y, b[1]), (r[0], yt, r[1]), (r[0], yt, r[1]))
        else:
            if i in (1, 3):
                add_quad("teja", (a[0], y, a[1]), (b[0], y, b[1]), (R2[0], yt, R2[1]), (R1[0], yt, R1[1]))
            else:
                r = R1 if i == 0 else R2
                add_quad("teja", (a[0], y, a[1]), (b[0], y, b[1]), (r[0], yt, r[1]), (r[0], yt, r[1]))


def add_ring_roof(part, rise=1.6):
    """Tejado de la parte con patio: del alero exterior a la cumbrera y de esta al patio."""
    cx, cz, u, v, hu, hv = rect_frame(part["ring"])
    C = (cx, cz)
    hole = part["holes"][0]
    ss = [(q[0] - cx) * u[0] + (q[1] - cz) * u[1] for q in hole]
    tt = [(q[0] - cx) * v[0] + (q[1] - cz) * v[1] for q in hole]
    hu_h, hv_h = max(abs(s) for s in ss), max(abs(t) for t in tt)
    y = part["top"] + 0.25
    yt = y + rise
    mu, mv = (hu + hu_h) / 2, (hv + hv_h) / 2
    O = [(-hu, -hv), (hu, -hv), (hu, hv), (-hu, hv)]
    M = [(-mu, -mv), (mu, -mv), (mu, mv), (-mu, mv)]
    I = [(-hu_h, -hv_h), (hu_h, -hv_h), (hu_h, hv_h), (-hu_h, hv_h)]
    for i in range(4):
        j = (i + 1) % 4
        a, b = lpt(C, u, v, *O[i]), lpt(C, u, v, *O[j])
        c, d = lpt(C, u, v, *M[j]), lpt(C, u, v, *M[i])
        add_quad("teja", (a[0], y, a[1]), (b[0], y, b[1]), (c[0], yt, c[1]), (d[0], yt, d[1]))
        a, b = lpt(C, u, v, *M[i]), lpt(C, u, v, *M[j])
        c, d = lpt(C, u, v, *I[j]), lpt(C, u, v, *I[i])
        add_quad("teja", (a[0], yt, a[1]), (b[0], yt, b[1]), (c[0], y, c[1]), (d[0], y, d[1]))


def add_slope_roof(part, inset=2.0, rise=1.6):
    """Tejado inclinado de una parte sin patio: del alero al plano de cumbrera (buffer -inset)."""
    poly = orient(Polygon(part["ring"]), 1.0)
    inner = poly.buffer(-inset)
    if inner.is_empty or inner.geom_type != "Polygon":
        add_cap("teja", part["ring"], part["holes"], part["top"] + 0.30)
        return
    ext = list(poly.exterior.coords)[:-1]
    ins = orient(inner, 1.0)
    iext = list(ins.exterior.coords)[:-1]
    ob, ib = poly.exterior, ins.exterior
    y, yt = part["top"] + 0.30, part["top"] + 0.30 + rise
    ridge = []
    for q in ext:
        fr = ob.project(Point(q)) / ob.length
        p = ib.interpolate(fr * ib.length)
        ridge.append((p.x, p.y))
    n = len(ext)
    for i in range(n):
        a, b = ext[i], ext[(i + 1) % n]
        c, d = ridge[(i + 1) % n], ridge[i]
        add_quad("teja", (a[0], y, a[1]), (b[0], y, b[1]), (c[0], yt, c[1]), (d[0], yt, d[1]))
    add_cap("teja", iext, [], yt)



def add_merlones(ring, y, paso=2.6, ancho=1.0, alto=0.85, fondo=0.45):
    """Almenas a lo largo del contorno (hacia dentro y hacia fuera del muro)."""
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
        nx, nz = tz, -tx          # normal hacia fuera de un anillo CCW en (x, z)
        k = max(1, int(round(L / paso)))
        for j in range(k):
            s = L * (j + 0.5) / k
            px, pz = a[0] + tx * s, a[1] + tz * s
            # caja alineada con el lado: ancho en t, fondo en n (de -fondo a +0.1 hacia fuera)
            add_oriented_box("piedra", px, pz, tx, tz, nx, nz, ancho, fondo + 0.1, y, y + alto)


def add_torre(cx, cz, r, y0, y1, n=16):
    """Torre cilíndrica sin tejado: remate plano con almenas alrededor."""
    add_prism("piedra", cx, cz, r, y0, y1, n)
    ring = [(cx + r * math.cos(2 * math.pi * k / n), cz + r * math.sin(2 * math.pi * k / n)) for k in range(n)]
    for k in range(0, n, 2):
        a, b = ring[k], ring[(k + 1) % n]
        mx, mz = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2
        nx, nz = (mx - cx) / r, (mz - cz) / r
        tx, tz = -(nz), nx
        w = math.hypot(b[0] - a[0], b[1] - a[1]) * 0.62
        add_oriented_box("piedra", mx, mz, tx, tz, nx, nz, w, 0.45, y1, y1 + 0.9)


def add_saeteras(ring, base, y_lo, y_hi):
    """Saeteras (huecos estrechos) repartidos por el muro."""
    poly = orient(Polygon(ring), 1.0)
    r = list(poly.exterior.coords)[:-1]
    n = len(r)
    for i in range(n):
        a, b = r[i], r[(i + 1) % n]
        dx, dz = b[0] - a[0], b[1] - a[1]
        L = math.hypot(dx, dz)
        if L < 5.0:
            continue
        tx, tz = dx / L, dz / L
        nx, nz = tz, -tx
        k = max(1, int(L / 7.0))
        for j in range(k):
            s = L * (j + 0.5) / k
            px, pz = a[0] + tx * s, a[1] + tz * s
            add_oriented_box("ventana", px, pz, tx, tz, nx, nz, 0.55, 0.22, base + y_lo, base + y_hi)


def main() -> None:
    alt = json.loads((DOSS / "alturas-mds.json").read_text(encoding="utf-8"))["parts"]
    ground = make_ground()
    root = ET.parse(next(DOSS.glob("*-catastro.gml"))).getroot()
    poly = None
    floors = 0
    for el in root.iter():
        if local(el.tag) != "BuildingPart":
            continue
        lid = el.get("{http://www.opengis.net/gml/3.2}id", "").split("ES.SDGC.BU.")[-1]
        if lid != "7404001VL9170S_part1":   # la parte 2 (torre del homenaje) se lee aparte
            continue
        for ch in el:
            if local(ch.tag) == "numberOfFloorsAboveGround":
                floors = int((ch.text or "0").strip() or 0)
        best = None
        for patch in el.iter():
            if local(patch.tag) != "PolygonPatch":
                continue
            ext, holes = [], []
            for side in patch:
                if local(side.tag) == "exterior":
                    for pl in side.iter():
                        if local(pl.tag) == "posList" and (pl.text or "").strip():
                            ext.append(rp(pl.text))
                elif local(side.tag) == "interior":
                    for pl in side.iter():
                        if local(pl.tag) == "posList" and (pl.text or "").strip():
                            holes.append(rp(pl.text))
            for r in ext:
                p = Polygon(r, holes)
                if not p.is_valid:
                    p = p.buffer(0)
                if p.geom_type == "MultiPolygon":
                    p = max(p.geoms, key=lambda g: g.area)
                if best is None or p.area > best.area:
                    best = p
        poly = best
    if poly is None:
        raise SystemExit("no está la parte del castillo en el GML")
    lid = "7404001VL9170S_part1"
    h = alt.get(lid, {}).get("roof", {}).get("p50")
    h = float(h) if h else max(2.8, floors * 3.0)
    ring = [(round(x, 2), round(z, 2)) for x, z in list(poly.exterior.coords)[:-1]]
    holes = [[(round(x, 2), round(z, 2)) for x, z in list(r.coords)[:-1]] for r in poly.interiors]
    cen = poly.centroid
    base = float(ground(cen.x, cen.y))
    gmin = float(np.min(ground(np.array([q[0] for q in ring]), np.array([q[1] for q in ring]))))
    y0 = min(base, gmin) - 0.3
    y1 = base + h
    # patio de armas a cielo abierto: hueco en la terraza y muros interiores
    patio = poly.buffer(-4.5)
    patio_ring = []
    if patio.geom_type == "Polygon" and not patio.is_empty:
        patio_ring = [(round(x, 2), round(z, 2)) for x, z in list(patio.exterior.coords)[:-1]]
    add_walls("piedra", ring, holes, y0, y1)
    add_cap("piedra", ring, holes + ([patio_ring] if patio_ring else []), y1)   # terraza de armas
    if patio_ring:
        add_walls("piedra", patio_ring, [], y0, y1)
        add_cap("piedra", patio_ring, [], base + 0.05)                            # suelo del patio
    add_merlones(ring, y1)
    add_saeteras(ring, base, 3.2, 5.2)
    # cuatro torres cilíndricas en las esquinas del contorno real (la del NO, torre del homenaje, a 23 m)
    mrr = poly.minimum_rotated_rectangle
    corners = [(round(x, 2), round(z, 2)) for x, z in list(mrr.exterior.coords)[:4]]
    corners.sort(key=lambda q: (q[1], q[0]))          # por z (norte primero)
    nw = min(corners[:2], key=lambda q: q[0])          # de los dos del norte, el del oeste
    ne = max(corners[:2], key=lambda q: q[0])
    sw = min(corners[2:], key=lambda q: q[0])
    se = max(corners[2:], key=lambda q: q[0])
    towers = [(ne[0], ne[1], 3.3, base + 21.0), (se[0], se[1], 3.3, base + 21.0),
              (sw[0], sw[1], 3.3, base + 21.0), (nw[0], nw[1], 3.3, base + 21.0)]
    for tx_, tz_, tr, ty in towers:
        add_torre(tx_, tz_, tr, y0, ty)
    # torre del homenaje: la parte 2 del Catastro (169 m², MDSnE p50 27 m)
    l2 = "7404001VL9170S_part2"
    h2 = float((alt.get(l2, {}).get("roof", {}) or {}).get("p50") or 27.0)
    poly2 = None
    for el in root.iter():
        if local(el.tag) != "BuildingPart":
            continue
        if el.get("{http://www.opengis.net/gml/3.2}id", "").split("ES.SDGC.BU.")[-1] != l2:
            continue
        best2 = None
        for patch in el.iter():
            if local(patch.tag) != "PolygonPatch":
                continue
            ext, holes2 = [], []
            for side in patch:
                if local(side.tag) == "exterior":
                    for pl in side.iter():
                        if local(pl.tag) == "posList" and (pl.text or "").strip():
                            ext.append(rp(pl.text))
            for r in ext:
                q = Polygon(r)
                if not q.is_valid:
                    q = q.buffer(0)
                if q.geom_type == "MultiPolygon":
                    q = max(q.geoms, key=lambda g: g.area)
                if best2 is None or q.area > best2.area:
                    best2 = q
        poly2 = best2
    torre2 = None
    if poly2 is not None:
        r2 = [(round(x, 2), round(z, 2)) for x, z in list(poly2.exterior.coords)[:-1]]
        c2 = poly2.centroid
        b2 = float(ground(c2.x, c2.y))
        y2 = b2 + h2
        add_walls("piedra", r2, [], y0, y2)
        add_cap("piedra", r2, [], y2)
        add_merlones(r2, y2)
        torre2 = [round(c2.x, 2), round(c2.y, 2), round(y2, 2)]
    part = {"id": "castillo", "height": round(h, 1), "base": round(base, 2), "top": round(y1, 2),
            "torre_homenaje": torre2,
            "ring": ring, "holes": holes, "towers": [[t[0], t[1], t[2], round(t[3], 1)] for t in towers]}
    OUT.write_text(json.dumps({"parts": [part], "mats": MATS}, ensure_ascii=False), encoding="utf-8")
    ntri = sum(len(f) - 2 for vs, fs in MATS.values() for f in fs)
    print("castillo: h", round(h, 1), "m; base", round(base, 2), "top", round(y1, 2),
          "; vértices", sum(len(v) for v, _ in MATS.values()), "; triángulos ~", ntri, "→", OUT)


if __name__ == "__main__":
    main()
