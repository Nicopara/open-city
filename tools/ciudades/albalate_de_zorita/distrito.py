"""Albalate de Zorita — distrito activo (variable de entorno ALB_DIST, por defecto d4_1, el piloto).

La cuadrícula es 4 × 4 de 256 m con origen UTM 30N (490440, 4487612) en la esquina NO.
Las coordenadas del juego son absolutas: x = X - 490440, z = 4487612 - Y.
"""
from __future__ import annotations

import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "albalate_de_zorita"

DIST = os.environ.get("ALB_DIST", "d2_3")
_col, _row = (int(v) for v in DIST[1:].split("_"))
XOFF, ZOFF = _col * 256.0, _row * 256.0
Z0 = ZOFF
X0, Y_TOP = 512770.0, 4462677.0      # origen de la cuadrícula (esquina NO)
CELL = 256.0

OSM = ROOT.parent / "trabajo" / "albalate_de_zorita" / f"osm_{DIST}.xml"
DOSS = ROOT / "reconstructor" / "data" / "dossiers" / f"albalate_de_zorita_{DIST}"
