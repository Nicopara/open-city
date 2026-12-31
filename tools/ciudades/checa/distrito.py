"""Checa — distrito activo (variable de entorno CHE_DIST, por defecto d2_2, el piloto).

La cuadrícula es 5 × 6 de 256 m con origen UTM 30N (601607, 4494238) en la esquina NO.
Las coordenadas del juego son absolutas: x = X - 601607, z = 4494238 - Y.
"""
from __future__ import annotations

import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "checa"

DIST = os.environ.get("CHE_DIST", "d2_2")
_col, _row = (int(v) for v in DIST[1:].split("_"))
XOFF, ZOFF = _col * 256.0, _row * 256.0
Z0 = ZOFF
X0, Y_TOP = 601607.0, 4494238.0      # origen de la cuadrícula (esquina NO)
CELL = 256.0

OSM = ROOT.parent / "trabajo" / "checa" / f"osm_{DIST}.xml"
DOSS = ROOT / "reconstructor" / "data" / "dossiers" / f"checa_{DIST}"
