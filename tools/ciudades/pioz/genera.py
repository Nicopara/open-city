#!/usr/bin/env python3
"""Pioz — bloques del distrito d3_3 (paso 3b).

Lee el dossier del reconstructor (catastro.gml + alturas-mds.json), recorta las
plantas al cuadrado d3_3 (0..256 m), las levanta como bloques (GLB con color por
vértice) y escribe ciudades/pioz/scenery/d3_3.toml con el modelo y sus
cajas sólidas.

Uso: venv/bin/python tools/ciudades/pioz/genera.py
"""
from __future__ import annotations

import json
import math
import sys
import tomllib
import xml.etree.ElementTree as ET
from pathlib import Path

import mapbox_earcut as earcut
import numpy as np
from shapely.geometry import Polygon, box
from shapely.geometry.polygon import orient

HERE = Path(__file__).resolve().parent
CITY = HERE.parents[2] / "ciudades" / "pioz"
from distrito import CELL, DIST, DOSS, X0, XOFF, Y_TOP, Z0, ZOFF  # noqa: E402
sys.path.insert(0, str(HERE.parent / "santander"))
import glb  # noqa: E402

FLOOR = 3.0

# Sin monumento propio de momento: el castillo de Don Juan Manuel va en el paso 4.
PALACIO = {"5594801VK8759S_part1"} if DIST == "d2_1" else set()   # castillo de Pioz

MATERIALS = {
    "revoco": {"color": (0.86, 0.82, 0.74), "rough": 0.9, "metal": 0.0, "double": True},
    "teja": {"color": (0.62, 0.36, 0.28), "rough": 0.9, "metal": 0.0, "double": True},
}
COL_WALL = (0.86, 0.82, 0.74)
COL_ROOF = (0.62, 0.36, 0.28)


def load_relief():
    """Devuelve ground(x, z) con la altura del suelo del juego (relief.toml)."""
    t = tomllib.loads((CITY / "relief.toml").read_text(encoding="utf-8"))
    x0, z0 = t["at"]
    cell = float(t["cell"])
    h = np.array(t["heights"], dtype=float)
    rows, cols = h.shape

    def ground(x, z):
        u = np.clip((x - x0) / cell, 0, cols - 1)
        v = np.clip((z - z0) / cell, 0, rows - 1)
        j = np.minimum(u.astype(int), cols - 2)
        i = np.minimum(v.astype(int), rows - 2)
        fu, fv = u - j, v - i
        nw, ne, sw, se = h[i, j], h[i, j + 1], h[i + 1, j], h[i + 1, j + 1]
        return np.where(fu + fv <= 1, nw + (ne - nw) * fu + (sw - nw) * fv,
                        se + (sw - se) * (1 - fu) + (ne - se) * (1 - fv))

    return ground


def local(tag: str) -> str:
    return tag.rsplit("}", 1)[-1]


def ring_points(text: str) -> list[tuple[float, float]]:
    v = [float(t) for t in text.split()]
    pts = [(v[i] - X0, Y_TOP - v[i + 1]) for i in range(0, len(v) - 1, 2)]
    if pts and pts[0] == pts[-1]:
        pts = pts[:-1]
    return pts


def parse_catastro(path: Path):
    root = ET.parse(path).getroot()
    parts = []
    for el in root.iter():
        if local(el.tag) != "BuildingPart":
            continue
        lid = el.get("{http://www.opengis.net/gml/3.2}id", "").split("ES.SDGC.BU.")[-1]
        floors = 0
        for ch in el:
            if local(ch.tag) == "numberOfFloorsAboveGround":
                try:
                    floors = int((ch.text or "0").strip() or 0)
                except ValueError:
                    floors = 0
        polys = []
        for patch in el.iter():
            if local(patch.tag) != "PolygonPatch":
                continue
            ext, holes = [], []
            for side in patch:
                if local(side.tag) == "exterior":
                    for pl in side.iter():
                        if local(pl.tag) == "posList" and (pl.text or "").strip():
                            ext.append(ring_points(pl.text))
                elif local(side.tag) == "interior":
                    for pl in side.iter():
                        if local(pl.tag) == "posList" and (pl.text or "").strip():
                            holes.append(ring_points(pl.text))
            for ring in ext:
                if len(ring) < 3:
                    continue
                p = Polygon(ring, holes)
                if not p.is_valid:
                    p = p.buffer(0)
                    if p.is_empty:
                        continue
                    if p.geom_type == "MultiPolygon":
                        p = max(p.geoms, key=lambda g: g.area)
                polys.append(p)
        if polys:
            parts.append({"id": lid, "floors": floors, "polys": polys})
    return parts


def wall(mesh, ring_coords, y0: float, y1: float, col):
    pts = list(ring_coords)[:-1]
    for i in range(len(pts)):
        a = pts[i]
        b = pts[(i + 1) % len(pts)]
        mesh.quad((b[0], y0, b[1]), (a[0], y0, a[1]), (a[0], y1, a[1]), (b[0], y1, b[1]), col)


def roof(mesh, poly: Polygon, y: float, col):
    rings = [list(poly.exterior.coords)[:-1]] + [list(r.coords)[:-1] for r in poly.interiors]
    verts = np.array([p for r in rings for p in r], dtype=np.float64)
    ends = np.cumsum([len(r) for r in rings]).astype(np.uint32)
    tri = earcut.triangulate_float64(verts, ends)
    for k in range(0, len(tri), 3):
        i0, i1, i2 = (int(t) for t in tri[k:k + 3])
        p0 = (verts[i0][0], y, verts[i0][1])
        p1 = (verts[i1][0], y, verts[i1][1])
        p2 = (verts[i2][0], y, verts[i2][1])
        # orden invertido: normal hacia arriba (+y)
        mesh.add([p0, p2, p1], [0.0, 1.0, 0.0], [[0.0, 0.0]] * 3, col, [0, 1, 2])


def solid_box(poly: Polygon, bottom: float, top: float) -> dict:
    r = poly.minimum_rotated_rectangle
    c = list(r.exterior.coords)[:4]
    a, b, cc = c[0], c[1], c[2]
    dx1, dz1 = b[0] - a[0], b[1] - a[1]
    dx2, dz2 = cc[0] - b[0], cc[1] - b[1]
    w = math.hypot(dx1, dz1)
    d = math.hypot(dx2, dz2)
    cen = r.centroid
    yaw = -math.degrees(math.atan2(dz1, dx1))
    return {"center": [round(cen.x, 2), round((bottom + top) / 2, 2), round(cen.y, 2)],
            "size": [round(w, 2), round(top - bottom, 2), round(d, 2)],
            "yaw_deg": round(yaw, 1)}


def palace_boxes(parts, alt, ground):
    """Cajas solid del Palacio (6 partes; part8 se parte en 4 alas para dejar el patio libre)."""
    from shapely.geometry import Polygon as _P

    def frame(poly):
        r = poly.minimum_rotated_rectangle
        c = list(r.exterior.coords)[:4]
        cx, cz = r.centroid.x, r.centroid.y
        a = (c[1][0] - c[0][0], c[1][1] - c[0][1])
        b = (c[2][0] - c[1][0], c[2][1] - c[1][1])
        la, lb = math.hypot(*a), math.hypot(*b)
        if la >= lb:
            u, v, hu, hv = (a[0] / la, a[1] / la), (b[0] / lb, b[1] / lb), la / 2, lb / 2
        else:
            u, v, hu, hv = (b[0] / lb, b[1] / lb), (a[0] / la, a[1] / la), lb / 2, la / 2
        yaw = math.degrees(math.atan2(-u[1], u[0]))
        return (cx, cz), u, v, hu, hv, yaw

    out = []
    for part in parts:
        if part["id"] not in PALACIO:
            continue
        m = alt.get(part["id"], {}).get("roof", {}).get("p50")
        h = float(m) if m else max(2.8, part["floors"] * 3.0)
        h = min(max(h, 2.5), 45.0)
        poly = max(part["polys"], key=lambda g: g.area).intersection(box(XOFF, Z0, XOFF + CELL, Z0 + CELL))
        if poly.is_empty:
            continue
        if poly.geom_type == "MultiPolygon":
            poly = max(poly.geoms, key=lambda g: g.area)
        cen = poly.centroid
        base = float(ground(cen.x, cen.y))
        ext = np.asarray(poly.exterior.coords)
        gmin = float(np.min(ground(ext[:, 0], ext[:, 1])))
        bottom = min(base, gmin) - 0.3
        top = base + h
        C, u, v, hu, hv, yaw = frame(poly)
        cy = (bottom + top) / 2
        hh = top - bottom
        if poly.interiors:
            hole = max(poly.interiors, key=lambda r: _P(r).area)
            hpts = list(hole.coords)[:-1]
            ss = [(q[0] - C[0]) * u[0] + (q[1] - C[1]) * u[1] for q in hpts]
            tt = [(q[0] - C[0]) * v[0] + (q[1] - C[1]) * v[1] for q in hpts]
            hu_h, hv_h = max(abs(s) for s in ss), max(abs(t) for t in tt)
            wings = [
                (0, (hv_h + hv) / 2, 2 * hu, hv - hv_h),
                (0, -(hv_h + hv) / 2, 2 * hu, hv - hv_h),
                ((hu_h + hu) / 2, 0, hu - hu_h, 2 * hv_h),
                (-(hu_h + hu) / 2, 0, hu - hu_h, 2 * hv_h),
            ]
            for s, t, w, d in wings:
                cx, cz = C[0] + u[0] * s + v[0] * t, C[1] + u[1] * s + v[1] * t
                out.append({"center": [round(cx, 2), round(cy, 2), round(cz, 2)],
                            "size": [round(w, 2), round(hh, 2), round(d, 2)], "yaw_deg": round(yaw, 1)})
        else:
            out.append({"center": [round(C[0], 2), round(cy, 2), round(C[1], 2)],
                        "size": [round(2 * hu, 2), round(hh, 2), round(2 * hv, 2)], "yaw_deg": round(yaw, 1)})
    return out


def palace_boxes(parts, alt, ground):
    """Cajas solid del Palacio (6 partes; part8 se parte en 4 alas para dejar el patio libre)."""
    from shapely.geometry import Polygon as _P

    def frame(poly):
        r = poly.minimum_rotated_rectangle
        c = list(r.exterior.coords)[:4]
        cx, cz = r.centroid.x, r.centroid.y
        a = (c[1][0] - c[0][0], c[1][1] - c[0][1])
        b = (c[2][0] - c[1][0], c[2][1] - c[1][1])
        la, lb = math.hypot(*a), math.hypot(*b)
        if la >= lb:
            u, v, hu, hv = (a[0] / la, a[1] / la), (b[0] / lb, b[1] / lb), la / 2, lb / 2
        else:
            u, v, hu, hv = (b[0] / lb, b[1] / lb), (a[0] / la, a[1] / la), lb / 2, la / 2
        yaw = math.degrees(math.atan2(-u[1], u[0]))
        return (cx, cz), u, v, hu, hv, yaw

    out = []
    for part in parts:
        if part["id"] not in PALACIO:
            continue
        m = alt.get(part["id"], {}).get("roof", {}).get("p50")
        h = float(m) if m else max(2.8, part["floors"] * 3.0)
        h = min(max(h, 2.5), 45.0)
        poly = max(part["polys"], key=lambda g: g.area).intersection(box(XOFF, Z0, XOFF + CELL, Z0 + CELL))
        if poly.is_empty:
            continue
        if poly.geom_type == "MultiPolygon":
            poly = max(poly.geoms, key=lambda g: g.area)
        cen = poly.centroid
        base = float(ground(cen.x, cen.y))
        ext = np.asarray(poly.exterior.coords)
        gmin = float(np.min(ground(ext[:, 0], ext[:, 1])))
        bottom = min(base, gmin) - 0.3
        top = base + h
        C, u, v, hu, hv, yaw = frame(poly)
        cy = (bottom + top) / 2
        hh = top - bottom
        if poly.interiors:
            hole = max(poly.interiors, key=lambda r: _P(r).area)
            hpts = list(hole.coords)[:-1]
            ss = [(q[0] - C[0]) * u[0] + (q[1] - C[1]) * u[1] for q in hpts]
            tt = [(q[0] - C[0]) * v[0] + (q[1] - C[1]) * v[1] for q in hpts]
            hu_h, hv_h = max(abs(s) for s in ss), max(abs(t) for t in tt)
            wings = [
                (0, (hv_h + hv) / 2, 2 * hu, hv - hv_h),
                (0, -(hv_h + hv) / 2, 2 * hu, hv - hv_h),
                ((hu_h + hu) / 2, 0, hu - hu_h, 2 * hv_h),
                (-(hu_h + hu) / 2, 0, hu - hu_h, 2 * hv_h),
            ]
            for s, t, w, d in wings:
                cx, cz = C[0] + u[0] * s + v[0] * t, C[1] + u[1] * s + v[1] * t
                out.append({"center": [round(cx, 2), round(cy, 2), round(cz, 2)],
                            "size": [round(w, 2), round(hh, 2), round(d, 2)], "yaw_deg": round(yaw, 1)})
        else:
            out.append({"center": [round(C[0], 2), round(cy, 2), round(C[1], 2)],
                        "size": [round(2 * hu, 2), round(hh, 2), round(2 * hv, 2)], "yaw_deg": round(yaw, 1)})
    return out



def main() -> None:
    alt = json.loads((DOSS / "alturas-mds.json").read_text(encoding="utf-8"))["parts"]
    gml = next(DOSS.glob("*-catastro.gml"))
    parts = parse_catastro(gml)
    district = box(XOFF, Z0, XOFF + CELL, Z0 + CELL)

    scene = glb.Scene(MATERIALS)
    muro = scene.mesh(DIST, "revoco")
    teja = scene.mesh(DIST, "teja")
    ground = load_relief()
    solids = []
    n_parts = 0
    n_skipped = 0
    for part in parts:
        if part["id"] in PALACIO:
            continue
        m = alt.get(part["id"], {}).get("roof", {}).get("p50")
        if m is None and part["floors"] == 0:
            n_skipped += 1
            continue
        h = float(m) if m is not None else max(2.8, part["floors"] * FLOOR)
        h = min(max(h, 2.5), 45.0)
        for poly in part["polys"]:
            q = poly.intersection(district)
            if q.is_empty:
                continue
            if q.geom_type == "MultiPolygon":
                geoms = list(q.geoms)
            elif q.geom_type == "Polygon":
                geoms = [q]
            else:
                continue
            for g in geoms:
                if g.area < 4.0:
                    continue
                g = orient(g, 1.0)
                cen = g.centroid
                base = float(ground(cen.x, cen.y))
                ext = np.asarray(g.exterior.coords)
                gmin = float(np.min(ground(ext[:, 0], ext[:, 1])))
                bottom = min(base, gmin) - 0.3
                top = base + h
                wall(muro, g.exterior.coords, bottom, top, COL_WALL)
                for hole in g.interiors:
                    wall(muro, hole.coords, bottom, top, COL_WALL)
                roof(teja, g, top, COL_ROOF)
                solids.append(solid_box(g, bottom, top))
                n_parts += 1

    (CITY / "models").mkdir(parents=True, exist_ok=True)
    out = CITY / "models" / f"casas_{DIST}.glb"
    scene.write(out)

    lines = ["# Generado por tools/ciudades/pioz/genera.py — no se edita a mano.",
             f"# Bloques del distrito {DIST}: Catastro (plantas) + MDSnE (alturas).", "",
             "[[group]]", 'name = "Casas"', "",
             "[[group.pieces]]", 'kind = "model"', f'file = "casas_{DIST}.glb"',
             "at = [0.00, 0.00]", "absolute = true", "solid = ["]
    for s in solids:
        lines.append(f"    {{ center = {s['center']}, size = {s['size']}, yaw_deg = {s['yaw_deg']} }},")
    lines.append("]")
    lines.append("")
    # El castillo de Pioz como modelo propio (solo en su cuadrado, d2_1), con sus cajas solid.
    pboxes = palace_boxes(parts, alt, ground) if DIST == "d2_1" else []
    if DIST == "d2_1":
        lines += ["[[group]]", 'name = "Castillo de Pioz"', "",
                  "[[group.pieces]]", 'kind = "model"', 'file = "castillo_pioz.glb"',
                  "at = [0.00, 0.00]", "absolute = true", "solid = ["]
        for s in pboxes:
            lines.append(f"    {{ center = {s['center']}, size = {s['size']}, yaw_deg = {s['yaw_deg']} }},")
        lines.append("]")
        lines.append("")
    (CITY / "scenery" / f"{DIST}.toml").write_text("\n".join(lines), encoding="utf-8")
    print(f"partes leídas {len(parts)}, bloques escritos {n_parts}, omitidas {n_skipped}, cajas sólidas {len(solids)} + ayuntamiento {len(pboxes)}")


if __name__ == "__main__":
    main()
