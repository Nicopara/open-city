"""El Casar — distrito activo (variable de entorno ELC_DIST, por defecto d5_4, el piloto).

La cuadrícula es 10 × 8 de 256 m con origen UTM 30N (462458, 4506899) en la esquina NO.
Las coordenadas del juego son absolutas: x = X - 462458, z = 4506899 - Y.
"""
from __future__ import annotations

import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "el_casar"

DIST = os.environ.get("ELC_DIST", "d5_4")
_col, _row = (int(v) for v in DIST[1:].split("_"))
XOFF, ZOFF = _col * 256.0, _row * 256.0
Z0 = ZOFF
X0, Y_TOP = 462458.0, 4506899.0      # origen de la cuadrícula (esquina NO)
CELL = 256.0

OSM = ROOT.parent / "trabajo" / "el_casar" / f"osm_{DIST}.xml"
DOSS = ROOT / "reconstructor" / "data" / "dossiers" / f"el_casar_{DIST}"
