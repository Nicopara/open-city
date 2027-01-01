# Open City Humanes: el casco en cuadrícula (iglesia de San Esteban)

Casco de **Humanes** (comarca de La Alcarria, provincia de Guadalajara) en una cuadrícula de **11 × 6 = 66
cuadrados** de 256 × 256 m. Hechos **los 15 cuadrados con ≥ 5 edificios OSM** (581 edificios OSM). El monumento es
la **Iglesia de San Esteban** (832 triángulos, torre de 22 m).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

15 distritos: **1.896 bloques** de casas (Catastro + láser), **170 nudos**, **118 calles** y 59 manzanas, **1.698
piezas** de mobiliario del juego, **48 paseos** de gente (292 paseantes) y la iglesia como modelo propio (832
triángulos). `ciudades/humanes` 3,36 MB (18 GLB, 2,73 MB). `validate humanes` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `humanes_d5_3`: 367 partes de 543) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 353×193 de 8 m, `at = [0, 0]`, cota 0 = 741 m s.n.m., **σ 4 celdas (32 m)** | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50; para la torre, el máximo 22 m); donde no hay percentil (246 de 367), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; POIs | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia de San Esteban: `iglesia_humanes.glb` (832 tri) + `_media` (249) + `_lejos` (48) | CC0 / propio |

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia de San Esteban | Modelo propio en Baku desde `7298701VL8179N_part3` (665 m², 13 m) con torre de 5 × 5 m hasta 22 m en la esquina SO | Es el monumento de d5_3 |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada, **retranqueo 1,55 m** | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado con **σ 4** (32 m), cota 0 = 741 m | La ventana va de 713 a 780 m (67 m de desnivel) |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.1700,40.8190,-3.1380,40.8370, 1,51 MB; 581 edificios), `cuadricula.py`
   con origen UTM 30N (485655, 4520615) → 11 × 6 = 66 cuadrados; 28 con edificios, 15 con ≥ 5. Piloto: `d5_3`.
2. **Dossier**: `npm run dossier -- data/humanes_d5_3.json --fotos 2` (367/543 partes; `osm.json` timeout) y
   `npm run alturas -- ... --mds` (367 partes, 121 con percentiles).
3. **Ciudad**: `ciudades/humanes/city.toml` + `tools/ciudades/humanes/` (`HUM_DIST`, relieve, `genera.py`,
   `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`); los cuadrados con `nuevo_cuadrado.py dX_Y`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/humanes/iglesia_high_geo.json` → `iglesia_high.js` (blend +
   vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_iglesia_hum`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (`PALACIO` + grupo «Iglesia de San Esteban» con 1 caja `solid` en d5_3), `gente.py`,
   `mobiliario.py`; `validate humanes`; `informe_paso6.md`.
7. **Revisión**: escala (6 pares), triángulos, materiales, tamaños, sha256 idénticos al repetir los programas;
   `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6.
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- 13 cuadrados con ≤ 4 edificios sueltos: fuera del piloto.
- Biblioteca, teatro, colegio, piscina y polígonos industriales: sin modelo propio.

## 5. Errores y solución

- **Acera**: con 1,4 m `validate` daba «un giro pasa a 0,70 m del bordillo (mínimo 0.7)» en (1482,9, 1204,7) →
  **1,55 m** en `calles.py` y regenerados los cuadrados afectados (también gente y mobiliario de d4_3, d5_4, d9_2).
- **Tejado de la iglesia**: ábside curvo de 55 vértices; a cuatro aguas y con tejado que sigue el contorno (inset
  1,2) salían picos y solapes → **inset 2,5**; mejora pero quedan sombras y bordes irregulares de cerca.
- **Dossier incompleto**: 246 de 367 partes sin percentil del láser → altura por plantas × 3 m.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/humanes/` a la ciudad nueva y cambia nombre, `HUM_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Si `validate` se queja de un giro a 0,70 m del bordillo, sube el buffer de acera 0,15 m y regenera calles,
  gente y mobiliario de los cuadrados ya hechos.

## 7. Pendiente

- Gate `revision_visual`: ver Humanes en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 13 con ≤ 4 edificios sueltos no están hechos).
