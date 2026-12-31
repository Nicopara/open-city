#!/usr/bin/env python3
"""Sigüenza — relieve de TODA la ciudad (cuadrícula 2×3: 512 × 768 m) desde el MDT05 de 2 m.

Sustituye a `relieve.py` (que solo cubría d0_0). Lee trabajo/siguenza/mdt05_ciudad.tif
(WCS del IGN, Elevacion4258_2), lo muestrea en la rejilla de 2 m (257 × 385) y escribe
ciudades/siguenza/relief.toml. La altura 0 son 996 m s.n.m. (la misma cota que el piloto d0_0).
Suavizado gaussiano σ = 12 celdas (24 m), igual que el piloto.

Uso: venv/bin/python tools/ciudades/siguenza/relieve_ciudad.py
"""
from __future__ import annotations

import numpy as np
import tifffile
from pathlib import Path
from pyproj import Transformer
from scipy import ndimage

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "siguenza"
TIF = ROOT.parent / "trabajo" / "siguenza" / "mdt05_ciudad.tif"

X0, Y_TOP = 529952.0, 4546632.0      # origen de la cuadrícula (esquina NO)
CELL = 2.0
NX, NY = 257, 385                    # 512 × 768 m
ZERO = 996.0                         # m s.n.m. que son la altura 0 del juego
SIGMA = 20.0                         # celdas de 2 m (40 m): con 12 daba 26 % en d1_0

LON0, LAT0 = -2.643517, 41.070387    # esquina NO del tif
SX, SY = 1.803235294117646e-05, 1.8018181818161654e-05

# El piloto d0_0 se construyó con otro recorte del MDT (mdt05_d0_0.tif): su relieve difiere del
# nuevo en ±0,4 m dentro del cuadrado y hasta 1,4 m en el borde. Para no mover las casas ya
# colocadas, se calcula la diferencia en d0_0 y se aplica una corrección que se apaga en 128 m.
TIF_VIEJO = ROOT.parent / "trabajo" / "siguenza" / "mdt05_d0_0.tif"
LON0V, LAT0V = -2.643612, 41.070298
SXV, SYV = 1.8021857923498355e-05, 1.7961240310115922e-05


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

    if TIF_VIEJO.exists():
        av = tifffile.imread(TIF_VIEJO).astype(float)
        rv, cv = av.shape
        GXv, GZv = np.meshgrid(np.arange(129) * CELL, np.arange(129) * CELL)
        lonv, latv = to_ll.transform(X0 + GXv, Y_TOP - GZv)
        colv = (lonv - LON0V) / SXV - 0.5
        rowv = (LAT0V - latv) / SYV - 0.5
        r0v = np.clip(np.floor(rowv).astype(int), 0, rv - 2)
        c0v = np.clip(np.floor(colv).astype(int), 0, cv - 2)
        frv = np.clip(rowv - r0v, 0, 1)
        fcv = np.clip(colv - c0v, 0, 1)
        hv = (av[r0v, c0v] * (1 - frv) * (1 - fcv) + av[r0v, c0v + 1] * (1 - frv) * fcv
              + av[r0v + 1, c0v] * frv * (1 - fcv) + av[r0v + 1, c0v + 1] * frv * fcv)
        hv = ndimage.gaussian_filter(hv, sigma=12.0) - ZERO   # el piloto d0_0 usó σ = 12
        dif = hv - h[:129, :129]
        # corrección: dentro de d0_0 = dif; fuera, se apaga linealmente en 128 m desde el borde
        ny, nx = h.shape
        iy = np.clip(np.arange(ny), 0, 128)
        ix = np.clip(np.arange(nx), 0, 128)
        corr = dif[np.ix_(iy, ix)]
        dz_out = np.maximum(0, np.maximum(-np.arange(ny), np.arange(ny) - 128))[:, None] * CELL
        dx_out = np.maximum(0, np.maximum(-np.arange(nx), np.arange(nx) - 128))[None, :] * CELL
        fuera = np.hypot(dz_out, dx_out)
        corr = corr * np.clip(1 - fuera / 128.0, 0, 1)
        h = h + corr
    dx = np.abs(np.diff(h, axis=1)) / CELL
    dz = np.abs(np.diff(h, axis=0)) / CELL
    print(f"rejilla {h.shape}, altura {h.min():.1f}..{h.max():.1f} m sobre cota 0; "
          f"pendiente máx {dx.max() * 100:.1f} % / {dz.max() * 100:.1f} %")
    rows_txt = ",\n".join("    [" + ", ".join(f"{v:.2f}" for v in r) + "]" for r in h)
    head = ("# Altura del suelo de Sigüenza (docs/CIUDADES.md, apartado 3). Escrito por\n"
            "# tools/ciudades/siguenza/relieve_ciudad.py a partir del MDT05 de 2 m (CC-BY 4.0 scne.es): no se edita a mano.\n"
            f"# La altura 0 son {ZERO:.0f} m sobre el nivel del mar. Rejilla de {CELL:.0f} m, {NY}×{NX} (512 × 768 m).\n\n")
    (CITY / "relief.toml").write_text(
        f"{head}at = [0.0, 0.0]\ncell = {CELL:.1f}\nheights = [\n{rows_txt},\n]\n", encoding="utf-8")


if __name__ == "__main__":
    main()
