#!/usr/bin/env python3
"""Molina de Aragón — relieve del distrito d0_0 desde el MDT05 (paso 3d).

Baja el MDT de 2 m del IGN (WCS, cobertura Elevacion4258_2) ya descargado en
trabajo/molina_de_aragon/mdt05_d1_0.tif, lo muestrea en la rejilla de 2 m del juego
(0..256 m), quita el ruido de cuantización con un suavizado gaussiano (σ = 8
celdas = 16 m) y escribe ciudades/molina_de_aragon/relief.toml.
La altura 0 del juego son 1091 m sobre el nivel del mar (mediana del cuadrado).

Uso: venv/bin/python tools/ciudades/molina_de_aragon/relieve.py
"""
from __future__ import annotations

import sys
from pathlib import Path

import numpy as np
import tifffile
from pyproj import Transformer
from scipy import ndimage

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "molina_de_aragon"
TIF = ROOT.parent / "trabajo" / "molina_de_aragon" / "mdt05_d1_0.tif"

X0, Y_TOP = 593656.0, 4522272.0  # d1_0: la columna 1 (x 256..512) -> X0 = 593400 + 256
Z0 = 0.0                         # el distrito empieza en z 0 (fila 0)
XOFF = 256.0                     # y en x 256 (columna 1): at del relief.toml
CELL = 2.0
N = int(256 / CELL) + 1          # 129
ZERO = 1091.0                     # m s.n.m. que son la altura 0 del juego
SIGMA = 48.0                    # celdas de 2 m (96 m): con 12 daba 40,9 % de pendiente
LON0, LAT0 = -1.889142, 40.846238   # esquina NO de la cobertura del tif
SX, SY = 1.8016304347826412e-05, 1.7985714285772157e-05


def load_relief() -> np.ndarray:
    """Heights (m sobre la cota 0 del juego), 129×129, de norte a sur y de oeste a este."""
    a = tifffile.imread(TIF).astype(float)
    rows, cols = a.shape
    gx = np.arange(N) * CELL
    gz = Z0 + np.arange(N) * CELL
    GX, GZ = np.meshgrid(gx, gz)
    to_ll = Transformer.from_crs(25830, 4326, always_xy=True)
    lon, lat = to_ll.transform(X0 + GX, Y_TOP - GZ)
    col = (lon - LON0) / SX - 0.5
    row = (LAT0 - lat) / SY - 0.5
    r0 = np.clip(np.floor(row).astype(int), 0, rows - 2)
    c0 = np.clip(np.floor(col).astype(int), 0, cols - 2)
    fr = np.clip(row - r0, 0, 1)
    fc = np.clip(col - c0, 0, 1)
    h = (a[r0, c0] * (1 - fr) * (1 - fc) + a[r0, c0 + 1] * (1 - fr) * fc
         + a[r0 + 1, c0] * fr * (1 - fc) + a[r0 + 1, c0 + 1] * fr * fc)
    h = ndimage.gaussian_filter(h, sigma=SIGMA)
    return h - ZERO


def main() -> None:
    h = load_relief()
    dx = np.abs(np.diff(h, axis=1)) / CELL
    dz = np.abs(np.diff(h, axis=0)) / CELL
    print(f"rejilla {h.shape}, altura {h.min():.1f}..{h.max():.1f} m sobre cota 0; "
          f"pendiente máx {dx.max() * 100:.1f} % / {dz.max() * 100:.1f} %")
    rows = ",\n".join("    [" + ", ".join(f"{v:.2f}" for v in r) + "]" for r in h)
    head = ("# Altura del suelo de Molina de Aragón d1_0 (docs/CIUDADES.md, apartado 3). Escrito por\n"
            "# tools/ciudades/molina_de_aragon/relieve.py a partir del MDT05 (CC-BY 4.0 scne.es): no se edita a mano.\n"
            "# La altura 0 son 1091 m sobre el nivel del mar. Rejilla de 2 m, 129×129.\n\n")
    (CITY / "relief.toml").write_text(
        f"{head}at = [{XOFF:.1f}, {Z0:.1f}]\ncell = {CELL:.1f}\nheights = [\n{rows},\n]\n", encoding="utf-8")


if __name__ == "__main__":
    main()
