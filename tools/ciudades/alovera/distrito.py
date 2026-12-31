"""Alovera — distrito activo (variable de entorno ALO_DIST, por defecto d4_2, el piloto).

La cuadrícula es 9 × 7 de 256 m con origen UTM 30N (477839, 4494621) en la esquina NO.
Las coordenadas del juego son absolutas: x = X - 477839, z = 4494621 - Y.
"""
from __future__ import annotations

import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "alovera"

DIST = os.environ.get("ALO_DIST", "d4_3")
_col, _row = (int(v) for v in DIST[1:].split("_"))
XOFF, ZOFF = _col * 256.0, _row * 256.0
Z0 = ZOFF
X0, Y_TOP = 477839.0, 4494621.0      # origen de la cuadrícula (esquina NO)
CELL = 256.0

OSM = ROOT.parent / "trabajo" / "alovera" / f"osm_{DIST}.xml"
DOSS = ROOT / "reconstructor" / "data" / "dossiers" / f"alovera_{DIST}"
