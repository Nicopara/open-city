"""Atienza — distrito activo (variable de entorno ATZ_DIST, por defecto d2_2, el piloto).

La cuadrícula es 5 × 6 de 256 m con origen UTM 30N (510082, 4561483) en la esquina NO.
Las coordenadas del juego son absolutas: x = X - 510082, z = 4561483 - Y.
"""
from __future__ import annotations

import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "atienza"

DIST = os.environ.get("ATZ_DIST", "d2_2")
_col, _row = (int(v) for v in DIST[1:].split("_"))
XOFF, ZOFF = _col * 256.0, _row * 256.0
Z0 = ZOFF
X0, Y_TOP = 510082.0, 4561483.0      # origen de la cuadrícula (esquina NO)
CELL = 256.0

OSM = ROOT.parent / "trabajo" / "atienza" / f"osm_{DIST}.xml"
DOSS = ROOT / "reconstructor" / "data" / "dossiers" / f"atienza_{DIST}"
