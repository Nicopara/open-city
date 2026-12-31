"""Cabanillas del Campo — distrito activo (variable de entorno CAB_DIST, por defecto d4_1, el piloto).

La cuadrícula es 8 × 4 de 256 m con origen UTM 30N (478780, 4498843) en la esquina NO.
Las coordenadas del juego son absolutas: x = X - 478780, z = 4498843 - Y.
"""
from __future__ import annotations

import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "cabanillas_del_campo"

DIST = os.environ.get("CAB_DIST", "d4_3")
_col, _row = (int(v) for v in DIST[1:].split("_"))
XOFF, ZOFF = _col * 256.0, _row * 256.0
Z0 = ZOFF
X0, Y_TOP = 478780.0, 4498843.0      # origen de la cuadrícula (esquina NO)
CELL = 256.0

OSM = ROOT.parent / "trabajo" / "cabanillas_del_campo" / f"osm_{DIST}.xml"
DOSS = ROOT / "reconstructor" / "data" / "dossiers" / f"cabanillas_del_campo_{DIST}"
