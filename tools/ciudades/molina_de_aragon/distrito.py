"""Molina de Aragón — distrito activo (variable de entorno MOL_DIST, por defecto d1_0, el piloto).

La cuadrícula es 3 × 2 de 256 m con origen UTM 30N (593400, 4522272) en la esquina NO.
Las coordenadas del juego son absolutas: x = X - 593400, z = 4522272 - Y.
"""
from __future__ import annotations

import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "molina_de_aragon"

DIST = os.environ.get("MOL_DIST", "d1_0")
_col, _row = (int(v) for v in DIST[1:].split("_"))
XOFF, ZOFF = _col * 256.0, _row * 256.0
Z0 = ZOFF
X0, Y_TOP = 593400.0, 4522272.0      # origen de la cuadrícula (esquina NO)
CELL = 256.0

OSM = ROOT.parent / "trabajo" / "molina_de_aragon" / f"osm_{DIST}.xml"
DOSS = ROOT / "reconstructor" / "data" / "dossiers" / f"molina_de_aragon_{DIST}"
