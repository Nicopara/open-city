"""Azuqueca de Henares — distrito activo (variable de entorno AZQ_DIST, por defecto d4_3, el piloto).

La cuadrícula es 13 × 9 de 256 m con origen UTM 30N (476356, 4491576) en la esquina NO.
Las coordenadas del juego son absolutas: x = X - 476356, z = 4491576 - Y.
"""
from __future__ import annotations

import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "azuqueca_de_henares"

DIST = os.environ.get("AZQ_DIST", "d4_3")
_col, _row = (int(v) for v in DIST[1:].split("_"))
XOFF, ZOFF = _col * 256.0, _row * 256.0
Z0 = ZOFF
X0, Y_TOP = 476356.0, 4491576.0      # origen de la cuadrícula (esquina NO)
CELL = 256.0

OSM = ROOT.parent / "trabajo" / "azuqueca_de_henares" / f"osm_{DIST}.xml"
DOSS = ROOT / "reconstructor" / "data" / "dossiers" / f"azuqueca_de_henares_{DIST}"
