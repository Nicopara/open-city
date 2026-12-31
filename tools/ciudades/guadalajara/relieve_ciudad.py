#!/usr/bin/env python3
"""Guadalajara — relieve de TODA la ciudad (todos los distritos) desde el MDT05 de 5 m.

La rejilla del juego tiene que cubrir todos los distritos declarados en city.toml. Con 26 × 20
cuadrados (6.656 × 5.120 m) una rejilla de 2 m no cabe en un TOML, así que va a **8 m**
(el piloto d11_7 tenía 2 m; el resto de ciudades también).

Lee trabajo/guadalajara/mdt05_ciudad.tif (WCS del IGN, Elevacion4258_5), lo muestrea y escribe
ciudades/guadalajara/relief.toml.

Uso: venv/bin/python tools/ciudades/guadalajara/relieve_ciudad.py
"""
from __future__ import annotations

import numpy as np
import tifffile
from pathlib import Path
from pyproj import Transformer
from scipy import ndimage

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "guadalajara"
TIF = ROOT.parent / "trabajo" / "guadalajara" / "mdt05_ciudad.tif"

X0, Y_TOP = 482784.0, 4500240.0     # origen de la cuadrícula (esquina NO)
AT_X, AT_Z = 240.0, -16.0           # esquina NO de la rejilla del relieve
CELL = 8.0
NX, NY = 808, 486                   # puntos: cubre 6.456 × 3.880 m (x 240..6.696, z -16..3.864)
ZERO = 701.0                        # m s.n.m. que son la altura 0 del juego (mediana del tif)
SIGMA = 3.0                         # celdas de 8 m (24 m): con 2 daba 20 % justo en d10_5

LON0, LAT0 = -3.200802, 40.653096
SX, SY = 4.505079740106308e-05, 4.5043589743579955e-05


def main() -> None:
    a = tifffile.imread(TIF).astype(float)
    rows, cols = a.shape
    gx = AT_X + np.arange(NX) * CELL
    gz = AT_Z + np.arange(NY) * CELL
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
    head = ("# Altura del suelo de Guadalajara (docs/CIUDADES.md, apartado 3). Escrito por\n"
            "# tools/ciudades/guadalajara/relieve_ciudad.py a partir del MDT05 de 5 m (CC-BY 4.0 scne.es): no se edita a mano.\n"
            f"# La altura 0 son {ZERO:.0f} m sobre el nivel del mar. Rejilla de {CELL:.0f} m, {NY}×{NX}.\n\n")
    (CITY / "relief.toml").write_text(
        f"{head}at = [{AT_X:.1f}, {AT_Z:.1f}]\ncell = {CELL:.1f}\nheights = [\n{rows_txt},\n]\n", encoding="utf-8")


if __name__ == "__main__":
    main()
