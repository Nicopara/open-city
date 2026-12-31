#!/usr/bin/env python3
"""Castillo de Atienza — geometría de la versión high poly (paso 4b).

El castillo no está en el Catastro como edificio (es ruina sobre el cerro), así que la planta sale de
OpenStreetMap (way 197749811 «Castillo de Atienza», 37 vértices, 3.986 m², y way 197749810 «Torre del
Homenaje», 5 vértices, 101 m²) y las alturas son estimadas (muralla 6 m, torre 14 m; el MDSnE no mide
el cerro: da 0). Escribe un JSON con mallas por material (piedra, ventana) que luego monta
tools/ciudades/atienza/castillo_high.js en Baku.

Uso: venv/bin/python tools/ciudades/atienza/castillo_geometria.py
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
from pyproj import Transformer

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "atienza"
OSM = ROOT.parent / "trabajo" / "atienza" / "osm_tiles" / "t0.osm"
OUT = ROOT.parent / "trabajo" / "atienza" / "castillo_high_geo.json"
import tomllib  # noqa: E402

X0, Y_TOP = 510082.0, 4561483.0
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


def add_torre(cx, cz, r, y0, y1, n=14):
    """Torre cilíndrica con remate cónico de teja."""
    add_prism("piedra", cx, cz, r, y0, y1, n)
    ring = [(cx + r * math.cos(2 * math.pi * k / n), cz + r * math.sin(2 * math.pi * k / n)) for k in range(n)]
    apex = (cx, cz, y1 + r * 1.15)
    for k in range(n):
        a, b = ring[k], ring[(k + 1) % n]
        vs, fs = MATS["teja"]
        i = len(vs)
        vs.extend([[a[0], y1, a[1]], [b[0], y1, b[1]], [apex[0], apex[2], apex[1]]])
        fs.append([i, i + 1, i + 2])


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


def osm_ring(wid: str):
    """Anillo del way de OSM en coordenadas del juego (x este, z sur)."""
    t = Transformer.from_crs(4326, 25830, always_xy=True)
    root = ET.parse(OSM).getroot()
    nodes = {n.get("id"): (float(n.get("lat")), float(n.get("lon"))) for n in root.findall("node")}
    for w in root.findall("way"):
        if w.get("id") != wid:
            continue
        pts = [nodes[nd.get("ref")] for nd in w.findall("nd")]
        xy = [t.transform(lon, lat) for lat, lon in pts]
        ring = [(round(x - X0, 2), round(Y_TOP - y, 2)) for x, y in xy]
        if ring[0] == ring[-1]:
            ring = ring[:-1]
        return ring
    raise SystemExit(f"no está el way {wid} en {OSM}")


def main() -> None:
    ground = make_ground()
    ring = osm_ring("197749811")          # Castillo de Atienza (recinto amurallado)
    torre = osm_ring("197749810")         # Torre del Homenaje

    # Alturas estimadas: el MDSnE da 0 en todo el cerro.
    h_muralla, h_torre = 6.0, 14.0
    cen = Polygon(ring).centroid
    base = float(ground(cen.x, cen.y))
    gmin = float(np.min(ground(np.array([q[0] for q in ring]), np.array([q[1] for q in ring]))))
    y0 = min(base, gmin) - 0.3

    y_m = y0 + 0.3 + h_muralla
    add_walls("piedra", ring, [], y0, y_m)
    add_cap("piedra", ring, [], y_m)
    add_merlones(ring, y_m)
    add_saeteras(ring, y0 + 0.3, 2.4, 4.0)

    cen_t = Polygon(torre).centroid
    base_t = float(ground(cen_t.x, cen_t.y))
    yt0 = min(base_t, gmin) - 0.3
    y_t = yt0 + 0.3 + h_torre
    add_walls("piedra", torre, [], yt0, y_t)
    add_cap("piedra", torre, [], y_t)
    add_merlones(torre, y_t, paso=2.4)

    parts = [
        {"id": "recinto", "height": h_muralla, "base": round(base, 2), "top": round(y_m, 2),
         "ring": ring, "holes": []},
        {"id": "torre", "height": h_torre, "base": round(base_t, 2), "top": round(y_t, 2),
         "ring": torre, "holes": []},
    ]
    OUT.write_text(json.dumps({"parts": parts, "mats": MATS}, ensure_ascii=False), encoding="utf-8")

    # Cajas solid: una por tramo de muralla (así el patio queda transitable).
    solids = []
    for r, top in ((ring, y_m), (torre, y_t)):
        n = len(r)
        for i in range(n):
            ax, az = r[i]
            bx, bz = r[(i + 1) % n]
            dx, dz = bx - ax, bz - az
            L = math.hypot(dx, dz)
            if L < 0.5:
                continue
            yaw = math.degrees(math.atan2(-dz, dx))
            solids.append({"center": [round((ax + bx) / 2, 2), round((y0 + 0.3 + top) / 2, 2), round((az + bz) / 2, 2)],
                           "size": [round(L, 2), round(top - y0 - 0.3, 2), 1.0], "yaw_deg": round(yaw, 1)})
    (OUT.parent / "castillo_solids.json").write_text(json.dumps(solids, ensure_ascii=False), encoding="utf-8")
    ntri = sum(len(f) - 2 for vs, fs in MATS.values() for f in fs)
    print("castillo: recinto", len(ring), "v · torre", len(torre), "v; base", round(base, 2),
          "y0", round(y0, 2), "; vértices", sum(len(v) for v, _ in MATS.values()), "; triángulos ~", ntri, "→", OUT)


if __name__ == "__main__":
    main()
