# Open City Pioz: el casco en cuadrícula (castillo de Pioz)

Casco de **Pioz** (comarca de La Alcarria, provincia de Guadalajara) en una cuadrícula de **7 × 4 = 28
cuadrados** de 256 × 256 m, hecha con el mismo método que las demás ciudades de la provincia. Hechos los **3
cuadrados con ≥ 5 edificios OSM** (102 edificios OSM): d1_1 (Ayuntamiento), d0_1 y d2_1 (castillo de Pioz y CEIP).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

3 distritos: **530 bloques** de casas (Catastro + láser), **33 nudos**, **19 calles** y 7 manzanas, **250 piezas**
de mobiliario del juego, **7 paseos** de gente (54 paseantes) y el **castillo de Pioz** como modelo propio
(1.782 triángulos). `ciudades/pioz` 1,28 MB (6 GLB, 1,02 MB). `validate pioz` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `pioz_d1_1`: 475 partes de 579) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 225×129 de 8 m, `at = [0, 0]`, cota 0 = 872 m s.n.m., σ 4 celdas (32 m) | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil (336 de 475), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; nodo `historic=castle` del castillo | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Castillo de Pioz: `castillo_pioz.glb` (1.782 tri) + `_media` (534) + `_lejos` (106) | CC0 / propio |

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Castillo de Pioz | Modelo propio en Baku desde la parte `5594801VK8759S_part1` (2.158 m²): muralla de 7 m con la planta real, patio a cielo abierto, 4 torres cilíndricas (la del NO a 23,6 m) | Es el monumento de d2_1 |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado (σ 4 celdas de 8 m = 32 m), cota 0 = 872 m | El término va de 858 a 888 m, suave |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.1900,40.4550,-3.1600,40.4720, 809 KB; 102 edificios), `cuadricula.py`
   con origen UTM 30N (484716, 4479600) → 7 × 4 = 28 cuadrados; 12 con edificios, 3 con ≥ 5. Piloto: `d1_1`.
2. **Dossier**: `npm run dossier -- data/pioz_d1_1.json --fotos 2` (475/579 partes; `osm.json` timeout) y
   `npm run alturas -- ... --mds` (475 partes, 140 con percentiles).
3. **Ciudad**: `ciudades/pioz/city.toml` + `tools/ciudades/pioz/` (`PIOZ_DIST`, relieve, `genera.py`, `calles.py`,
   `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`); los 3 cuadrados con `nuevo_cuadrado.py dX_Y`.
4. **Monumento**: `castillo_geometria.py` → `trabajo/pioz/castillo_high_geo.json` → `castillo_high.js` (blend +
   vista) y `castillo_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_castillo_pioz`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (`PALACIO` + grupo «Castillo de Pioz» con 1 caja `solid` en d2_1), `gente.py`,
   `mobiliario.py`; `validate pioz`; `informe_paso6.md`.
7. **Revisión**: escala (3 pares), triángulos, materiales, tamaños, sha256 idénticos al repetir los programas;
   `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6.
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- Tejados en el castillo: la ortofoto no muestra cubiertas; el patio está a cielo abierto.

## 5. Errores y solución

- **El patio salía tapado**: la planta del Catastro del castillo es un polígono lleno (sin hueco) → se añadió una
  erosión de 4,5 m para el patio, con muros interiores y suelo.
- **Las torres quedaban metidas en el muro**: con la cota del MDSnE → se movieron a las esquinas del rectángulo
  mínimo girado (4 torres adosadas a las esquinas).
- **Dossier incompleto**: 336 de 475 partes sin percentil del láser → altura por plantas × 3 m.
- **Pocos POIs**: d1_1 solo tiene el Ayuntamiento; la escala se comprobó también con el centroide catastral
  del castillo.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/pioz/` a la ciudad nueva y cambia nombre, `PIOZ_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Mira la vista en Baku antes de exportar: el patio y las torres son lo que más se corrige.

## 7. Pendiente

- Gate `revision_visual`: ver Pioz en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 9 con edificios sueltos ≤ 3 no están hechos).
