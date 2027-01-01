#!/usr/bin/env python3
"""Iglesia de San Andrés (Albalate de Zorita, OSM way 755180349) — geometría high poly (paso 4b).

Lee la parte catastral de la iglesia: 3421001WK1632S_part4 (607 m², 29 vértices, MDSnE p50 14 m), con el
cuerpo alto de 3421001WK1632S_part2 (141 m², p50 20,5 m, máx 23 m en las celdas x 536,8 · z 779,4),

Nave con tejado que sigue el contorno (14 m + 2,2 m de subida) y torre de 5,5 × 5,5 m en x 534,0…539,5 ·
z 776,6…782,1 hasta 23 m, sin chapitel.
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
CITY = ROOT / "ciudades" / "albalate_de_zorita"
DOSS = ROOT / "reconstructor" / "data" / "dossiers" / "albalate_de_zorita_d2_3"
OUT = ROOT.parent / "trabajo" / "albalate_de_zorita" / "iglesia_high_geo.json"
sys.path.insert(0, str(HERE))
import tomllib  # noqa: E402

X0, Y_TOP = 512770.0, 4462677.0
PARTS = {"3421001WK1632S_part4": "nave"}
MATS = {k: ([], []) for k in ("piedra", "teja", "ventana")}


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


def add_windows(part, rows=(1.4, 3.5), w=1.1, h=1.5):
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


def add_gable_roof(part, rise=2.2):
    """Tejado a dos aguas sobre el rectángulo mínimo girado: dos faldones y dos hastiales de piedra."""
    cx, cz, u, v, hu, hv = rect_frame(part["ring"])
    C = (cx, cz)
    y = part["top"] + 0.25
    yt = y + rise
    R1, R2 = lpt(C, u, v, -hu, 0), lpt(C, u, v, hu, 0)
    E = [lpt(C, u, v, -hu, -hv), lpt(C, u, v, hu, -hv), lpt(C, u, v, hu, hv), lpt(C, u, v, -hu, hv)]
    add_quad("teja", (E[0][0], y, E[0][1]), (E[1][0], y, E[1][1]), (R2[0], yt, R2[1]), (R1[0], yt, R1[1]))
    add_quad("teja", (E[2][0], y, E[2][1]), (E[3][0], y, E[3][1]), (R1[0], yt, R1[1]), (R2[0], yt, R2[1]))
    add_quad("piedra", (E[0][0], y, E[0][1]), (E[3][0], y, E[3][1]), (R1[0], yt, R1[1]), (R1[0], yt, R1[1]))
    add_quad("piedra", (E[1][0], y, E[1][1]), (E[2][0], y, E[2][1]), (R2[0], yt, R2[1]), (R2[0], yt, R2[1]))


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


def add_campanario_rect(x0, z0, x1, z1, y0, y1, spire=4.5):
    """Torre campanario de planta rectangular (piedra) con chapitel piramidal de teja y huecos de campana."""
    ring = [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]
    add_walls("piedra", ring, [], y0, y1)
    add_cap("piedra", ring, [], y1)
    vs, fs = MATS["teja"]
    apex = ((x0 + x1) / 2, y1 + spire, (z0 + z1) / 2)
    for i in range(4):
        a, b = ring[i], ring[(i + 1) % 4]
        k = len(vs)
        vs.extend([[a[0], y1, a[1]], [b[0], y1, b[1]], [apex[0], apex[1], apex[2]]])
        fs.append([k, k + 1, k + 2])
    # huecos de campana en las cuatro caras
    cx, cz = (x0 + x1) / 2, (z0 + z1) / 2
    w = x1 - x0
    d = z1 - z0
    add_oriented_box("ventana", cx, z0, 1, 0, 0, -1, w * 0.35, 0.25, y1 - 5.5, y1 - 2.5)
    add_oriented_box("ventana", cx, z1, 1, 0, 0, 1, w * 0.35, 0.25, y1 - 5.5, y1 - 2.5)
    add_oriented_box("ventana", x0, cz, 0, 1, -1, 0, d * 0.25, 0.25, y1 - 5.5, y1 - 2.5)
    add_oriented_box("ventana", x1, cz, 0, 1, 1, 0, d * 0.25, 0.25, y1 - 5.5, y1 - 2.5)

def add_espadana(x0, z0, x1, z1, y0, y1):
    """Espadaña: pared delgada sobre el tejado con un hueco de campana (la ortofoto no muestra torre)."""
    ring = [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]
    add_walls("piedra", ring, [], y0, y1)
    add_cap("piedra", ring, [], y1)
    cx, cz = (x0 + x1) / 2, (z0 + z1) / 2
    w = x1 - x0
    add_oriented_box("ventana", cx, z0, 1, 0, 0, -1, w * 0.45, 0.25, y1 - 2.6, y1 - 0.8)
    add_oriented_box("ventana", cx, z1, 1, 0, 0, 1, w * 0.45, 0.25, y1 - 2.6, y1 - 0.8)



def main() -> None:
    alt = json.loads((DOSS / "alturas-mds.json").read_text(encoding="utf-8"))["parts"]
    ground = make_ground()
    # Un dossier puede traer varios GML (Catastro parte la respuesta): se leen todos.
    elements = []
    for gml in sorted(DOSS.glob("*-catastro.gml")):
        elements += list(ET.parse(gml).getroot().iter())
    parts = []
    for el in elements:
        if local(el.tag) != "BuildingPart":
            continue
        lid = el.get("{http://www.opengis.net/gml/3.2}id", "").split("ES.SDGC.BU.")[-1]
        if lid not in PARTS:
            continue
        floors = 0
        for ch in el:
            if local(ch.tag) == "numberOfFloorsAboveGround":
                floors = int((ch.text or "0").strip() or 0)
        polys = []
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
                polys.append(p)
        if not polys:
            continue
        p = max(polys, key=lambda g: g.area)
        roof = alt.get(lid, {}).get("roof", {})
        if PARTS[lid] == "torre":
            h = roof.get("max") or roof.get("p95") or roof.get("p50")   # la torre llega a su máximo (25 m)
        else:
            h = roof.get("p50")
        h = float(h) if h else max(2.8, floors * 3.0)
        parts.append((lid, PARTS[lid], p, h))

    parts.sort(key=lambda t: t[1])
    out_parts = []
    for lid, idx, p, h in parts:
        ring = [(round(x, 2), round(z, 2)) for x, z in list(p.exterior.coords)[:-1]]
        holes = [[(round(x, 2), round(z, 2)) for x, z in list(r.coords)[:-1]] for r in p.interiors]
        cen = p.centroid
        base = float(ground(cen.x, cen.y))
        gmin = float(np.min(ground(np.array([q[0] for q in ring]), np.array([q[1] for q in ring]))))
        y0 = min(base, gmin) - 0.3
        y1 = base + h
        add_walls("piedra", ring, holes, y0, y1)
        part = {"id": idx, "height": round(h, 1), "base": round(base, 2), "top": round(y1, 2),
                "ring": ring, "holes": holes}
        # Cornisa solo como banda (sin tapa plana: el tejado a dos aguas tapa la nave)
        ext = list(Polygon(ring).buffer(0.35, join_style=2).exterior.coords)[:-1]
        add_walls("piedra", ext, [], part["top"] - 0.55, part["top"] + 0.25)
        if idx in ("torre", "anexo"):
            add_cap("piedra", ring, holes, part["top"])
        else:
            # la nave trae 2 huecos en el Catastro: el tejado va sobre el rectángulo mínimo (tejado a cuatro aguas)
            add_slope_roof(part, inset=1.8, rise=2.2)
            add_windows(part)
        out_parts.append(part)

    # Torre campanario de 5 × 5 m en la esquina NO (MDSnE: 23 m en x 536,8 · z 779,4), sin chapitel
    nave = next(q for q in out_parts if q["id"] == "nave")
    bt = nave["base"]
    tx0, tz0, tx1, tz1 = 534.0, 776.6, 539.5, 782.1
    tring = [(tx0, tz0), (tx1, tz0), (tx1, tz1), (tx0, tz1)]
    add_walls("piedra", tring, [], bt - 0.3, bt + 23.0)
    add_cap("piedra", tring, [], bt + 23.0)
    tcx, tcz = (tx0 + tx1) / 2, (tz0 + tz1) / 2
    add_oriented_box("ventana", tcx, tz0, 1, 0, 0, -1, 1.6, 0.25, bt + 18.6, bt + 21.0)
    add_oriented_box("ventana", tcx, tz1, 1, 0, 0, 1, 1.6, 0.25, bt + 18.6, bt + 21.0)
    add_oriented_box("ventana", tx0, tcz, 0, 1, -1, 0, 1.6, 0.25, bt + 18.6, bt + 21.0)
    add_oriented_box("ventana", tx1, tcz, 0, 1, 1, 0, 1.6, 0.25, bt + 18.6, bt + 21.0)
    nave["torre"] = [tcx, tcz, 23.0]

    OUT.write_text(json.dumps({"parts": out_parts, "mats": MATS}, ensure_ascii=False), encoding="utf-8")
    ntri = sum(len(f) - 2 for vs, fs in MATS.values() for f in fs)
    print("partes:", len(out_parts), "vértices:", sum(len(v) for v, _ in MATS.values()), "triángulos ~", ntri, "→", OUT)


if __name__ == "__main__":
    main()
