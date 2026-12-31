#!/usr/bin/env python3
"""Villanueva de la Torre — relieve de TODA la ciudad (cuadrícula 8×5: 2048 × 1280 m) desde el MDT05 de 5 m.

Lee trabajo/villanueva_de_la_torre/mdt05_ciudad.tif (WCS del IGN, Elevacion4258_5), lo muestrea en una
rejilla de **8 m** (257 × 161; a 4 m no cabe en un TOML) y escribe ciudades/villanueva_de_la_torre/relief.toml.
La altura 0 son 706 m s.n.m. (mediana del tif; el término va de 678 a 733 m).

Uso: venv/bin/python tools/ciudades/villanueva_de_la_torre/relieve_ciudad.py
"""
from __future__ import annotations

import numpy as np
import tifffile
from pathlib import Path
from pyproj import Transformer
from scipy import ndimage

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "villanueva_de_la_torre"
TIF = ROOT.parent / "trabajo" / "villanueva_de_la_torre" / "mdt05_ciudad.tif"

X0, Y_TOP = 473086.0, 4493445.0      # origen de la cuadrícula (esquina NO)
CELL = 8.0
NX, NY = 257, 161                    # 2048 × 1280 m
ZERO = 706.0                         # m s.n.m. que son la altura 0 del juego
SIGMA = 4.0                          # celdas de 8 m (32 m)

LON0, LAT0 = -3.318061, 40.591430    # esquina NO del tif
SX, SY = 4.5078066914497914e-05, 4.511673151752493e-05


def main() -> None:
    a = tifffile.imread(TIF).astype(float)
    rows, cols = a.shape
    gx = np.arange(NX) * CELL
    gz = np.arange(NY) * CELL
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
    h = h - ZERO
    dx = np.abs(np.diff(h, axis=1)) / CELL
    dz = np.abs(np.diff(h, axis=0)) / CELL
    print(f"rejilla {h.shape}, altura {h.min():.1f}..{h.max():.1f} m sobre cota 0; "
          f"pendiente máx {dx.max() * 100:.1f} % / {dz.max() * 100:.1f} %")
    rows_txt = ",\n".join("    [" + ", ".join(f"{v:.2f}" for v in r) + "]" for r in h)
    head = ("# Altura del suelo de Villanueva de la Torre (docs/CIUDADES.md, apartado 3). Escrito por\n"
            "# tools/ciudades/villanueva_de_la_torre/relieve_ciudad.py a partir del MDT05 de 5 m (CC-BY 4.0 scne.es): no se edita a mano.\n"
            f"# La altura 0 son {ZERO:.0f} m sobre el nivel del mar. Rejilla de {CELL:.0f} m, {NY}×{NX} (2048 × 1280 m).\n\n")
    (CITY / "relief.toml").write_text(
        f"{head}at = [0.0, 0.0]\ncell = {CELL:.1f}\nheights = [\n{rows_txt},\n]\n", encoding="utf-8")


if __name__ == "__main__":
    main()
