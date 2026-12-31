"""Cogolludo — distrito activo (variable de entorno COG_DIST, por defecto d1_1, el piloto).

La cuadrícula es 5 × 6 de 256 m con origen UTM 30N (492155, 4533216) en la esquina NO.
Las coordenadas del juego son absolutas: x = X - 492155, z = 4533216 - Y.
"""
from __future__ import annotations

import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "cogolludo"

DIST = os.environ.get("COG_DIST", "d1_1")
_col, _row = (int(v) for v in DIST[1:].split("_"))
XOFF, ZOFF = _col * 256.0, _row * 256.0
Z0 = ZOFF
X0, Y_TOP = 492155.0, 4533216.0      # origen de la cuadrícula (esquina NO)
CELL = 256.0

OSM = ROOT.parent / "trabajo" / "cogolludo" / f"osm_{DIST}.xml"
DOSS = ROOT / "reconstructor" / "data" / "dossiers" / f"cogolludo_{DIST}"
