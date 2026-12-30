"""Parámetros del distrito de Guadalajara que se está haciendo.

La cuadrícula de Guadalajara tiene origen UTM 30N (482784, 4500240) y celdas de 256 m.
El distrito se elige con la variable de entorno GDL_DIST (por defecto d11_7, el piloto).

    GDL_DIST=d15_12 venv/bin/python tools/ciudades/guadalajara/genera.py
"""
from __future__ import annotations

import os

DIST = os.environ.get("GDL_DIST", "d11_7")
_col, _row = (int(v) for v in DIST[1:].split("_"))
XOFF = _col * 256.0
ZOFF = _row * 256.0
X0, Y_TOP = 482784.0, 4500240.0      # origen de la cuadrícula (esquina NO)
CELL = 256.0
