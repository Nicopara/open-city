#!/usr/bin/env python3
"""Azuqueca de Henares — relieve de TODA la ciudad (cuadrícula 13×9: 3328 × 2304 m) desde el MDT05 de 5 m.

Lee trabajo/azuqueca_de_henares/mdt05_ciudad.tif (WCS del IGN, Elevacion4258_5), lo muestrea en una
rejilla de **8 m** (417 × 289; a 4 m no cabe en un TOML) y escribe ciudades/azuqueca_de_henares/relief.toml.
La altura 0 son 619 m s.n.m. (mediana del tif; el término va de 604 a 649 m).

Uso: venv/bin/python tools/ciudades/azuqueca_de_henares/relieve_ciudad.py
"""
from __future__ import annotations

import numpy as np
import tifffile
from pathlib import Path
from pyproj import Transformer
from scipy import ndimage

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "azuqueca_de_henares"
TIF = ROOT.parent / "trabajo" / "azuqueca_de_henares" / "mdt05_ciudad.tif"

X0, Y_TOP = 476356.0, 4491576.0      # origen de la cuadrícula (esquina NO)
CELL = 8.0
NX, NY = 417, 289                    # 3328 × 2304 m
ZERO = 619.0                         # m s.n.m. que son la altura 0 del juego
SIGMA = 4.0                          # celdas de 8 m (32 m)

LON0, LAT0 = -3.279348, 40.574717    # esquina NO del tif
SX, SY = 4.50720823798624e-05, 4.502159827214978e-05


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
    head = ("# Altura del suelo de Azuqueca de Henares (docs/CIUDADES.md, apartado 3). Escrito por\n"
            "# tools/ciudades/azuqueca_de_henares/relieve_ciudad.py a partir del MDT05 de 5 m (CC-BY 4.0 scne.es): no se edita a mano.\n"
            f"# La altura 0 son {ZERO:.0f} m sobre el nivel del mar. Rejilla de {CELL:.0f} m, {NY}×{NX} (3328 × 2304 m).\n\n")
    (CITY / "relief.toml").write_text(
        f"{head}at = [0.0, 0.0]\ncell = {CELL:.1f}\nheights = [\n{rows_txt},\n]\n", encoding="utf-8")


if __name__ == "__main__":
    main()
