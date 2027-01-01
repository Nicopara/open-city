"""Torrejón del Rey — distrito activo (variable de entorno TOR_DIST, por defecto d4_1, el piloto).

La cuadrícula es 5 × 5 de 256 m con origen UTM 30N (471181, 4500261) en la esquina NO.
Las coordenadas del juego son absolutas: x = X - 471181, z = 4500261 - Y.
"""
from __future__ import annotations

import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "torrejon_del_rey"

DIST = os.environ.get("TOR_DIST", "d1_3")
_col, _row = (int(v) for v in DIST[1:].split("_"))
XOFF, ZOFF = _col * 256.0, _row * 256.0
Z0 = ZOFF
X0, Y_TOP = 471181.0, 4500261.0      # origen de la cuadrícula (esquina NO)
CELL = 256.0

OSM = ROOT.parent / "trabajo" / "torrejon_del_rey" / f"osm_{DIST}.xml"
DOSS = ROOT / "reconstructor" / "data" / "dossiers" / f"torrejon_del_rey_{DIST}"
