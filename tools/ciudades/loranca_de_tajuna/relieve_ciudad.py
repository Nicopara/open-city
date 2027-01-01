#!/usr/bin/env python3
"""Loranca de Tajuña — relieve de TODA la ciudad (cuadrícula 4×4: 768 × 768 m) desde el MDT05 de 5 m.

Lee trabajo/loranca_de_tajuna/mdt05_ciudad.tif (WCS del IGN, Elevacion4258_5), lo muestrea en una
rejilla de **8 m** (129 × 129; a 4 m no cabe en un TOML) y escribe ciudades/loranca_de_tajuna/relief.toml.
La altura 0 son 906 m s.n.m. (mediana del tif; el término va de 848 a 920 m).

Uso: venv/bin/python tools/ciudades/loranca_de_tajuna/relieve_ciudad.py
"""
from __future__ import annotations

import numpy as np
import tifffile
from pathlib import Path
from pyproj import Transformer
from scipy import ndimage

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "loranca_de_tajuna"
TIF = ROOT.parent / "trabajo" / "loranca_de_tajuna" / "mdt05_ciudad.tif"

X0, Y_TOP = 489957.0, 4477754.0      # origen de la cuadrícula (esquina NO)
CELL = 8.0
NX, NY = 97, 97                    # 768 × 768 m
ZERO = 675.0                         # m s.n.m. que son la altura 0 del juego
SIGMA = 20.0

LON0, LAT0 = -3.118425, 40.450392    # esquina NO del tif
SX, SY = 4.5000e-05, 4.4987e-05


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
    head = ("# Altura del suelo de Loranca de Tajuña (docs/CIUDADES.md, apartado 3). Escrito por\n"
            "# tools/ciudades/loranca_de_tajuna/relieve_ciudad.py a partir del MDT05 de 5 m (CC-BY 4.0 scne.es): no se edita a mano.\n"
            f"# La altura 0 son {ZERO:.0f} m sobre el nivel del mar. Rejilla de {CELL:.0f} m, {NY}×{NX} (768 × 768 m).\n\n")
    (CITY / "relief.toml").write_text(
        f"{head}at = [0.0, 0.0]\ncell = {CELL:.1f}\nheights = [\n{rows_txt},\n]\n", encoding="utf-8")


if __name__ == "__main__":
    main()
