#!/usr/bin/env python3
"""Molina de Aragón — relieve de TODA la ciudad (cuadrícula 3×2: 768 × 512 m) desde el MDT05 de 2 m.

Sustituye a `relieve.py` (que solo cubría d1_0). Lee trabajo/molina_de_aragon/mdt05_ciudad.tif
(WCS del IGN, Elevacion4258_2), lo muestrea en la rejilla de 2 m (385 × 257) y escribe
ciudades/molina_de_aragon/relief.toml. La altura 0 son 1091 m s.n.m. (la cota del piloto d1_0).
Suavizado gaussiano σ = 48 celdas (96 m), el del piloto (con 12 daba 40,9 % de cuesta).

El cuadrado d1_0 se corrige para quedar idéntico al piloto (que usó otro recorte del MDT).

Uso: venv/bin/python tools/ciudades/molina_de_aragon/relieve_ciudad.py
"""
from __future__ import annotations

import numpy as np
import tifffile
from pathlib import Path
from pyproj import Transformer
from scipy import ndimage

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CITY = ROOT / "ciudades" / "molina_de_aragon"
TIF = ROOT.parent / "trabajo" / "molina_de_aragon" / "mdt05_ciudad.tif"

X0, Y_TOP = 593400.0, 4522272.0      # origen de la cuadrícula (esquina NO)
CELL = 2.0
NX, NY = 385, 257                    # 768 × 512 m
ZERO = 1091.0                        # m s.n.m. que son la altura 0 del juego
SIGMA = 48.0                         # celdas de 2 m (96 m)

LON0, LAT0 = -1.892096, 40.846176    # esquina NO del tif
SX, SY = 1.800980392156871e-05, 1.8007662835263824e-05

# d1_0 del piloto: recorte mdt05_d1_0.tif con otra georreferencia y rejilla 129×129 en x 256..512, z 0..256
TIF_VIEJO = ROOT.parent / "trabajo" / "molina_de_aragon" / "mdt05_d1_0.tif"
LON0V, LAT0V = -1.889142, 40.846238
SXV, SYV = 1.8016304347826412e-05, 1.7985714285772157e-05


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
        GXv, GZv = np.meshgrid(256.0 + np.arange(129) * CELL, np.arange(129) * CELL)
        lonv, latv = to_ll.transform(X0 + GXv, Y_TOP - GZv)
        colv = (lonv - LON0V) / SXV - 0.5
        rowv = (LAT0V - latv) / SYV - 0.5
        r0v = np.clip(np.floor(rowv).astype(int), 0, rv - 2)
        c0v = np.clip(np.floor(colv).astype(int), 0, cv - 2)
        frv = np.clip(rowv - r0v, 0, 1)
        fcv = np.clip(colv - c0v, 0, 1)
        hv = (av[r0v, c0v] * (1 - frv) * (1 - fcv) + av[r0v, c0v + 1] * (1 - frv) * fcv
              + av[r0v + 1, c0v] * frv * (1 - fcv) + av[r0v + 1, c0v + 1] * frv * fcv)
        hv = ndimage.gaussian_filter(hv, sigma=SIGMA) - ZERO
        dif = hv - h[0:129, 128:257]
        # corrección: dentro de d1_0 = dif; fuera, se apaga linealmente en 128 m desde el borde
        rr = np.clip(np.arange(NY), 0, 128)
        cc = np.clip(np.arange(NX) - 128, 0, 128)
        corr = dif[np.ix_(rr, cc)]
        dz_out = np.maximum(0, np.maximum(-np.arange(NY), np.arange(NY) - 128))[:, None] * CELL
        dx_out = np.maximum(0, np.maximum(128 - np.arange(NX), np.arange(NX) - 256))[None, :] * CELL
        fuera = np.hypot(dz_out, dx_out)
        h = h + corr * np.clip(1 - fuera / 128.0, 0, 1)

    dx = np.abs(np.diff(h, axis=1)) / CELL
    dz = np.abs(np.diff(h, axis=0)) / CELL
    print(f"rejilla {h.shape}, altura {h.min():.1f}..{h.max():.1f} m sobre cota 0; "
          f"pendiente máx {dx.max() * 100:.1f} % / {dz.max() * 100:.1f} %")
    rows_txt = ",\n".join("    [" + ", ".join(f"{v:.2f}" for v in r) + "]" for r in h)
    head = ("# Altura del suelo de Molina de Aragón (docs/CIUDADES.md, apartado 3). Escrito por\n"
            "# tools/ciudades/molina_de_aragon/relieve_ciudad.py a partir del MDT05 de 2 m (CC-BY 4.0 scne.es): no se edita a mano.\n"
            f"# La altura 0 son {ZERO:.0f} m sobre el nivel del mar. Rejilla de {CELL:.0f} m, {NY}×{NX} (768 × 512 m).\n\n")
    (CITY / "relief.toml").write_text(
        f"{head}at = [0.0, 0.0]\ncell = {CELL:.1f}\nheights = [\n{rows_txt},\n]\n", encoding="utf-8")


if __name__ == "__main__":
    main()
