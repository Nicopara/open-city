"""Marchamalo — distrito activo (variable de entorno MAR_DIST, por defecto d4_1, el piloto).

La cuadrícula es 9 × 8 de 256 m con origen UTM 30N (482076, 4503029) en la esquina NO.
Las coordenadas del juego son absolutas: x = X - 482076, z = 4503029 - Y.
"""
from __future__ import annotations

import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "marchamalo"

DIST = os.environ.get("MAR_DIST", "d3_3")
_col, _row = (int(v) for v in DIST[1:].split("_"))
XOFF, ZOFF = _col * 256.0, _row * 256.0
Z0 = ZOFF
X0, Y_TOP = 482076.0, 4503029.0      # origen de la cuadrícula (esquina NO)
CELL = 256.0

OSM = ROOT.parent / "trabajo" / "marchamalo" / f"osm_{DIST}.xml"
DOSS = ROOT / "reconstructor" / "data" / "dossiers" / f"marchamalo_{DIST}"
