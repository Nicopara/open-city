"""Sigüenza — distrito activo (variable de entorno SIG_DIST, por defecto d0_0).

La cuadrícula es 2 × 3 de 256 m con origen UTM 30N (529952, 4546632) en la esquina NO.
Las coordenadas del juego son absolutas: x = X - 529952, z = 4546632 - Y; cada distrito
ocupa x ∈ [256·col, 256·col+256), z ∈ [256·fila, 256·fila+256).
"""
from __future__ import annotations

import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "siguenza"

DIST = os.environ.get("SIG_DIST", "d0_0")
_col, _row = (int(v) for v in DIST[1:].split("_"))
XOFF, ZOFF = _col * 256.0, _row * 256.0
X0, Y_TOP = 529952.0, 4546632.0      # origen de la cuadrícula (esquina NO)
CELL = 256.0

OSM = ROOT.parent / "trabajo" / "siguenza" / f"osm_{DIST}.xml"
DOSS = ROOT / "reconstructor" / "data" / "dossiers" / f"siguenza_{DIST}"
