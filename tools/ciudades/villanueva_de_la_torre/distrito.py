"""Villanueva de la Torre — distrito activo (variable de entorno VLL_DIST, por defecto d4_1, el piloto).

La cuadrícula es 8 × 5 de 256 m con origen UTM 30N (473086, 4493445) en la esquina NO.
Las coordenadas del juego son absolutas: x = X - 473086, z = 4493445 - Y.
"""
from __future__ import annotations

import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "villanueva_de_la_torre"

DIST = os.environ.get("VLL_DIST", "d5_3")
_col, _row = (int(v) for v in DIST[1:].split("_"))
XOFF, ZOFF = _col * 256.0, _row * 256.0
Z0 = ZOFF
X0, Y_TOP = 473086.0, 4493445.0      # origen de la cuadrícula (esquina NO)
CELL = 256.0

OSM = ROOT.parent / "trabajo" / "villanueva_de_la_torre" / f"osm_{DIST}.xml"
DOSS = ROOT / "reconstructor" / "data" / "dossiers" / f"villanueva_de_la_torre_{DIST}"
