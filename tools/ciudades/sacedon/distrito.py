"""Sacedón — distrito activo (variable de entorno SAC_DIST, por defecto d1_1, el piloto).

La cuadrícula es 5 × 6 de 256 m con origen UTM 30N (522193, 4481717) en la esquina NO.
Las coordenadas del juego son absolutas: x = X - 522193, z = 4481717 - Y.
"""
from __future__ import annotations

import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "sacedon"

DIST = os.environ.get("SAC_DIST", "d1_1")
_col, _row = (int(v) for v in DIST[1:].split("_"))
XOFF, ZOFF = _col * 256.0, _row * 256.0
Z0 = ZOFF
X0, Y_TOP = 522193.0, 4481717.0      # origen de la cuadrícula (esquina NO)
CELL = 256.0

OSM = ROOT.parent / "trabajo" / "sacedon" / f"osm_{DIST}.xml"
DOSS = ROOT / "reconstructor" / "data" / "dossiers" / f"sacedon_{DIST}"
