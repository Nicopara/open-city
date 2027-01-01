"""Yunquera de Henares — distrito activo (variable de entorno YUN_DIST, por defecto d4_1, el piloto).

La cuadrícula es 4 × 4 de 256 m con origen UTM 30N (490440, 4487612) en la esquina NO.
Las coordenadas del juego son absolutas: x = X - 490440, z = 4487612 - Y.
"""
from __future__ import annotations

import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "yunquera_de_henares"

DIST = os.environ.get("YUN_DIST", "d2_4")
_col, _row = (int(v) for v in DIST[1:].split("_"))
XOFF, ZOFF = _col * 256.0, _row * 256.0
Z0 = ZOFF
X0, Y_TOP = 485169.0, 4512749.0      # origen de la cuadrícula (esquina NO)
CELL = 256.0

OSM = ROOT.parent / "trabajo" / "yunquera_de_henares" / f"osm_{DIST}.xml"
DOSS = ROOT / "reconstructor" / "data" / "dossiers" / f"yunquera_de_henares_{DIST}"
