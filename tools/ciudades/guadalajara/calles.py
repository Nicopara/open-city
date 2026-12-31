#!/usr/bin/env python3
"""Guadalajara — aceras (manzanas) del distrito d11_7 desde OpenStreetMap (paso 3c).

Lee el OSM del centro (trabajo/guadalajara/osm_centro.xml), pasa las calles a
metros del juego (x = X - X0, z = Y_TOP - Y), las ensancha según su tipo y lo que
queda fuera de las calzadas son las manzanas (aceras) que van a
ciudades/guadalajara/streets/d0_0.toml como [[block]].

Uso: venv/bin/python tools/ciudades/guadalajara/calles.py
"""
from __future__ import annotations

import math
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

from pyproj import Transformer
from shapely.geometry import LineString, MultiLineString, Polygon, box
from shapely.ops import unary_union

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "guadalajara"
from distrito import DIST, XOFF, ZOFF, X0, Y_TOP  # noqa: E402

OSM = ROOT.parent / "trabajo" / "guadalajara" / f"osm_{DIST}.xml"
CELL = 256.0
T = Transformer.from_crs("EPSG:4326", "EPSG:25830", always_xy=True)

# media anchura de la calzada (m) según el tipo de vía de OSM
HALF = {
    "motorway": 8.0, "trunk": 8.0, "primary": 7.0, "secondary": 5.5, "tertiary": 4.5,
    "unclassified": 3.8, "residential": 3.8, "living_street": 3.5, "service": 3.4,
    "pedestrian": 3.4, "track": 3.4,
}
SKIP = {"footway", "steps", "path", "cycleway", "proposed", "construction", "bridleway"}


CAR = {"motorway", "trunk", "primary", "secondary", "tertiary", "unclassified", "residential",
       "motorway_link", "trunk_link", "primary_link", "secondary_link", "tertiary_link"}
SPEED = {"primary": 11.0, "secondary": 10.0, "tertiary": 9.0, "residential": 7.0, "unclassified": 7.0}


def red_vial(root):
    """Red de calles con coches: nudos (cruces y finales) y calles (tramos entre nudos) desde OSM."""
    nodes = {n.get("id"): (float(n.get("lat")), float(n.get("lon"))) for n in root.findall("node")}
    district = box(XOFF, ZOFF, XOFF + CELL, ZOFF + CELL)
    ways = []
    for w in root.findall("way"):
        tags = {t.get("k"): t.get("v") for t in w.findall("tag")}
        hw = tags.get("highway")
        if hw not in CAR or tags.get("area") == "yes":
            continue
        pts = []
        for nd in w.findall("nd"):
            ref = nd.get("ref")
            p = nodes.get(ref)
            if p is None:
                continue
            x, y = T.transform(p[1], p[0])
            pts.append((ref, x - X0, Y_TOP - y))
        if len(pts) < 2:
            continue
        line = LineString([(p[1], p[2]) for p in pts])
        inter = line.intersection(district)
        if inter.is_empty:
            continue
        parts = [inter] if inter.geom_type == "LineString" else [g for g in inter.geoms if g.geom_type == "LineString"]
        for part in parts:
            if part.length < 1.0:
                continue
            part = part.simplify(1.5, preserve_topology=False)
            keyed = []
            for c in part.coords:
                key = None
                for ref, x, z in pts:
                    if abs(x - c[0]) < 0.05 and abs(z - c[1]) < 0.05:
                        key = ref
                        break
                if key is None:
                    key = f"corte-{round(c[0], 2)}-{round(c[1], 2)}"
                keyed.append((key, c[0], c[1]))
            # quitar puntos repetidos seguidos
            clean = [keyed[0]]
            for q in keyed[1:]:
                if q[0] != clean[-1][0]:
                    clean.append(q)
            if len(clean) < 2:
                continue
            ways.append({"name": tags.get("name") or tags.get("ref") or "Calle", "pts": clean, "hw": hw})

    uses = {}
    for wi, w in enumerate(ways):
        for k, _, _ in w["pts"]:
            uses.setdefault(k, set()).add(wi)

    def junc(wi, i, w):
        k = w["pts"][i][0]
        return i == 0 or i == len(w["pts"]) - 1 or len(uses.get(k, ())) >= 2

    runs = []
    for wi, w in enumerate(ways):
        pts = w["pts"]
        idx = [i for i in range(len(pts)) if junc(wi, i, w)]
        for a, b in zip(idx, idx[1:]):
            seg = pts[a:b + 1]
            length = sum(math.hypot(seg[i + 1][1] - seg[i][1], seg[i + 1][2] - seg[i][2]) for i in range(len(seg) - 1))
            runs.append({"name": w["name"], "a": seg[0], "b": seg[-1], "pts": [q[0] for q in seg],
                         "len": length, "hw": w["hw"]})

    # posición de cada clave (nudo o punto intermedio)
    pos = {}
    for r in runs:
        for q in r["pts"]:
            pos.setdefault(q, None)
    for w in ways:
        for k, x, z in w["pts"]:
            pos[k] = (x, z)
    # solo el componente mayor (usando los extremos de cada tramo)
    adj = {}
    for r in runs:
        if r["len"] >= 8.0 and r["a"][0] != r["b"][0]:
            adj.setdefault(r["a"][0], set()).add(r["b"][0])
            adj.setdefault(r["b"][0], set()).add(r["a"][0])
    seen, comps = set(), []
    for k in adj:
        if k in seen:
            continue
        comp, stack = set(), [k]
        while stack:
            c = stack.pop()
            if c in comp:
                continue
            comp.add(c)
            stack.extend(adj.get(c, ()))
        seen |= comp
        comps.append(comp)
    big = max(comps, key=len) if comps else set()

    # agrupar los tramos por nombre de calle y encadenarlos en una sola [[street]]
    por_nombre = {}
    for r in runs:
        ka, kb = r["a"][0], r["b"][0]
        if r["len"] < 8.0 or ka not in big or kb not in big or ka == kb:
            continue
        por_nombre.setdefault(r["name"], []).append((ka, kb, r["pts"], r["hw"]))

    cadenas = []
    for nombre, tramos in sorted(por_nombre.items()):
        unicos, pares = [], set()
        for a, b, pts, h2 in tramos:
            par = (min(a, b), max(a, b))
            if par in pares:
                continue
            pares.add(par)
            unicos.append((a, b, pts, h2))
        tramos = unicos
        usados = [False] * len(tramos)
        n_tramo = 0
        for i0 in range(len(tramos)):
            if usados[i0]:
                continue
            usados[i0] = True
            a, b, pts, hw = tramos[i0]
            cadena = list(pts)
            cambio = True
            while cambio:
                cambio = False
                for j, (a2, b2, pts2, h2) in enumerate(tramos):
                    if usados[j]:
                        continue
                    if a2 == cadena[-1] and not (set(pts2) & set(cadena)):
                        cadena += pts2[1:]; usados[j] = True; cambio = True
                    elif b2 == cadena[-1] and not (set(pts2) & set(cadena)):
                        cadena += pts2[::-1][1:]; usados[j] = True; cambio = True
                    elif b2 == cadena[0] and not (set(pts2) & set(cadena)):
                        cadena = pts2[::-1][:-1] + cadena; usados[j] = True; cambio = True
                    elif a2 == cadena[0] and not (set(pts2) & set(cadena)):
                        cadena = pts2[:-1] + cadena; usados[j] = True; cambio = True
            n_tramo += 1
            etiqueta = nombre if n_tramo == 1 else f"{nombre} (tramo {n_tramo})"
            cadenas.append((etiqueta, hw, cadena))

    # adelgazar: entre nudo y nudo hacen falta 8 m de carril → quitar quiebros demasiado juntos
    # (los cruces de verdad no se quitan nunca)
    cruces = {r["a"][0] for r in runs} | {r["b"][0] for r in runs}

    def adelgazar(keys):
        out = [keys[0]]
        for k in keys[1:-1]:
            if k in cruces or math.hypot(pos[k][0] - pos[out[-1]][0], pos[k][1] - pos[out[-1]][1]) >= 8.0:
                out.append(k)
        if len(out) > 1 and out[-1] not in cruces and \
                math.hypot(pos[keys[-1]][0] - pos[out[-1]][0], pos[keys[-1]][1] - pos[out[-1]][1]) < 8.0:
            out.pop()
        out.append(keys[-1])
        limpio = []
        for k in out:
            if not limpio or limpio[-1] != k:
                limpio.append(k)
        # quitar pinchos: quiebros de más de ~110° que no son cruce (la calle sube y vuelve)
        cambio = True
        while cambio and len(limpio) > 2:
            cambio = False
            for i in range(1, len(limpio) - 1):
                k = limpio[i]
                if k in cruces:
                    continue
                ax, az = pos[k][0] - pos[limpio[i - 1]][0], pos[k][1] - pos[limpio[i - 1]][1]
                bx, bz = pos[limpio[i + 1]][0] - pos[k][0], pos[limpio[i + 1]][1] - pos[k][1]
                la, lb = math.hypot(ax, az), math.hypot(bx, bz)
                if la < 1e-6 or lb < 1e-6:
                    continue
                if (ax * bx + az * bz) / (la * lb) < -0.34:
                    limpio.pop(i)
                    cambio = True
                    break
        return limpio

    finales = [(nombre, hw, adelgazar(keys)) for nombre, hw, keys in cadenas]
    usadas = sorted({k for _, _, keys in finales for k in keys})
    nid = {k: f"n{i}" for i, k in enumerate(usadas)}
    nodos = [{"id": nid[k], "at": [round(pos[k][0], 1), round(pos[k][1], 1)]} for k in usadas]
    calles = [{"name": nombre, "through": [nid[k] for k in keys], "lanes": [1.5], "speed": SPEED.get(hw, 8.0)}
              for nombre, hw, keys in finales]
    trazos = [([pos[k] for k in keys], HALF.get(hw, 3.0)) for _, hw, keys in finales]
    return nodos, calles, trazos


def main() -> None:
    root = ET.parse(OSM).getroot()
    nodes = {n.get("id"): (float(n.get("lat")), float(n.get("lon"))) for n in root.findall("node")}
    lines = []
    for w in root.findall("way"):
        tags = {t.get("k"): t.get("v") for t in w.findall("tag")}
        hw = tags.get("highway")
        if not hw or hw in SKIP:
            continue
        pts = []
        for nd in w.findall("nd"):
            p = nodes.get(nd.get("ref"))
            if p:
                x, y = T.transform(p[1], p[0])
                pts.append((x - X0, Y_TOP - y))
        if len(pts) >= 2:
            lines.append((LineString(pts).simplify(1.5), HALF.get(hw, 3.0)))
    district = box(XOFF, ZOFF, XOFF + CELL, ZOFF + CELL)
    nodos, calles, trazos = red_vial(root)
    road = []
    for pts_trazo, half in trazos:
        road.append(LineString(pts_trazo).buffer(half, cap_style="round"))
    calzada = unary_union(road)
    manzanas = district.difference(calzada.buffer(1.1))  # 0,6 m más de acera: los giros quedan a >= 0,7 m del bordillo
    polys = list(manzanas.geoms) if manzanas.geom_type == "MultiPolygon" else [manzanas]

    blocks = []
    holes = 0
    # Una manzana con hueco (isla de calzada dentro de la acera) no cabe en `corners` (solo
    # admite un contorno simple): se parte en dos por una recta que cruza el hueco.
    from shapely.ops import split as _split
    partidas = []
    for p in polys:
        if p.interiors:
            holes += 1
            h = min(p.interiors, key=lambda r: Polygon(r).area)
            zc = (min(y for _, y in h.coords) + max(y for _, y in h.coords)) / 2
            xs = [x for x, _ in p.exterior.coords]
            corte = LineString([(min(xs) - 5, zc), (max(xs) + 5, zc)])
            for g in _split(p, corte).geoms:
                if g.geom_type == "Polygon" and g.area >= 25.0 and not g.interiors:
                    partidas.append(g)
                elif g.geom_type == "Polygon" and g.interiors:
                    partidas.append(g)   # si sigue con hueco, se deja tal cual (raro)
        else:
            partidas.append(p)
    polys = partidas

    for p in polys:
        if p.area < 25.0:
            continue
        q = p.simplify(0.35)
        if q.geom_type != "Polygon" or q.is_empty:
            q = p
        blocks.append(q)
    blocks.sort(key=lambda p: -p.area)

    pos_id = {n["id"]: n["at"] for n in nodos}
    cruces = []
    for s in calles:
        th = s["through"]
        for i, k in enumerate(th):
            nb = th[1] if i == 0 else (th[-2] if i == len(th) - 1 else th[i + 1])
            px, pz = pos_id[k]
            qx, qz = pos_id[nb]
            dx, dz = qx - px, qz - pz
            L = math.hypot(dx, dz)
            if L < 1e-6:
                continue
            ux, uz = dx / L, dz / L
            cx, cz = px + ux * 4.0, pz + uz * 4.0
            ha, hp = 1.6, 3.8
            xs = [cx + ux * sa + (-uz) * sp for sa in (-ha, ha) for sp in (-hp, hp)]
            zs = [cz + uz * sa + ux * sp for sa in (-ha, ha) for sp in (-hp, hp)]
            cruces.append((min(xs), min(zs), max(xs), max(zs)))

    out = ["# Generado por tools/ciudades/guadalajara/calles.py — no se edita a mano.",
           f"# Red de calles (nudos y calles) y aceras (manzanas) del distrito {DIST} según OpenStreetMap (ODbL-1.0).", ""]
    out.append("# Pasos de peatones (rectángulos [x0, z0, x1, z1]) a 4 m de cada nudo, cruzando la calzada.")
    out.append("crossings = [")
    for x0, z0, x1, z1 in cruces:
        out.append(f"    [{x0:.1f}, {z0:.1f}, {x1:.1f}, {z1:.1f}],")
    out.append("]")
    out.append("")
    if not nodos:
        out.append("node = []")
        out.append("")
    if not calles:
        out.append("street = []")
        out.append("")
    if not blocks:
        out.append("block = []")
        out.append("")
    for n in nodos:
        out.append("[[node]]")
        out.append(f'id = "{n["id"]}"')
        out.append(f"at = [{n['at'][0]:.1f}, {n['at'][1]:.1f}]")
        out.append("")
    for c in calles:
        out.append("[[street]]")
        out.append('name = "' + c['name'].replace('\\', '\\\\').replace('"', '\\"') + '"')
        out.append("through = [" + ", ".join(f'"{k}"' for k in c["through"]) + "]")
        out.append("stop_before = [" + ", ".join("0.0" for _ in c["through"]) + "]")
        out.append(f"lanes = [{c['lanes'][0]}]")
        out.append(f"speed = {c['speed']}")
        out.append("")
    for i, b in enumerate(blocks, 1):
        cs = list(b.exterior.coords)[:-1]
        n = len(cs)
        parts = []
        for j, (x, z) in enumerate(cs):
            px, pz = cs[j - 1]
            nx, nz = cs[(j + 1) % n]
            lp = math.hypot(x - px, z - pz)
            ln = math.hypot(nx - x, nz - z)
            r = round(min(5.0, 0.45 * lp, 0.45 * ln) * 2) / 2
            parts.append(f"[{x:.1f}, {z:.1f}, {r:.1f}, {r:.1f}]")
        corners = ", ".join(parts)
        out.append("[[block]]")
        out.append(f'name = "Manzana {i}"')
        out.append(f"corners = [{corners}]")
        out.append("")
    (CITY / "streets" / f"{DIST}.toml").write_text("\n".join(out), encoding="utf-8")
    print(f"calles OSM {len(lines)}, manzanas {len(blocks)} (con hueco {holes}), área manzanas {sum(b.area for b in blocks):.0f} m² de {CELL*CELL:.0f}")


if __name__ == "__main__":
    main()
