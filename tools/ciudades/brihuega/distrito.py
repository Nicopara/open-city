"""Brihuega — distrito activo (variable de entorno BRI_DIST, por defecto d0_1, el piloto).

La cuadrícula es 2 × 2 de 256 m con origen UTM 30N (510800, 4512384) en la esquina NO.
Las coordenadas del juego son absolutas: x = X - 510800, z = 4512384 - Y.
"""
from __future__ import annotations

import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "brihuega"

DIST = os.environ.get("BRI_DIST", "d0_1")
_col, _row = (int(v) for v in DIST[1:].split("_"))
XOFF, ZOFF = _col * 256.0, _row * 256.0
Z0 = ZOFF
X0, Y_TOP = 510800.0, 4512384.0      # origen de la cuadrícula (esquina NO)
CELL = 256.0

OSM = ROOT.parent / "trabajo" / "brihuega" / f"osm_{DIST}.xml"
DOSS = ROOT / "reconstructor" / "data" / "dossiers" / f"brihuega_{DIST}"
