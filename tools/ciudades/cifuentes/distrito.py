"""Cifuentes — distrito activo (variable de entorno CIF_DIST, por defecto d3_3, el piloto).

La cuadrícula es 5 × 6 de 256 m con origen UTM 30N (531162, 4515718) en la esquina NO.
Las coordenadas del juego son absolutas: x = X - 531162, z = 4515718 - Y.
"""
from __future__ import annotations

import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "cifuentes"

DIST = os.environ.get("CIF_DIST", "d3_3")
_col, _row = (int(v) for v in DIST[1:].split("_"))
XOFF, ZOFF = _col * 256.0, _row * 256.0
Z0 = ZOFF
X0, Y_TOP = 531162.0, 4515718.0      # origen de la cuadrícula (esquina NO)
CELL = 256.0

OSM = ROOT.parent / "trabajo" / "cifuentes" / f"osm_{DIST}.xml"
DOSS = ROOT / "reconstructor" / "data" / "dossiers" / f"cifuentes_{DIST}"
