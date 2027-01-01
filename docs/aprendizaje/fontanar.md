# Open City Fontanar: el casco en cuadrícula (Parroquia de Santa María la Mayor)

Casco de **Fontanar** (comarca de La Campiña, provincia de Guadalajara) en una cuadrícula de **7 × 7 = 49
cuadrados** de 256 × 256 m. Hechos **los 4 cuadrados con ≥ 5 edificios OSM** (204 edificios OSM). El monumento es la
**Parroquia de Santa María la Mayor** (587 triángulos, torre de 18 m).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

4 distritos: **622 bloques** de casas (Catastro + láser), **64 nudos**, **36 calles** y 20 manzanas, **339 piezas**
de mobiliario del juego, **17 paseos** de gente (90 paseantes) y la parroquia como modelo propio (587 triángulos).
`ciudades/fontanar` 1,41 MB (7 GLB, 1,03 MB). `validate fontanar` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `fontanar_d4_3`: 525 partes de 655) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 225×225 de 8 m, `at = [0, 0]`, cota 0 = 686 m s.n.m., **σ 4 celdas (32 m)** | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50; para la torre, el máximo 18 m); donde no hay percentil (368 de 525), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; POIs | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Parroquia de Santa María la Mayor: `iglesia_fontanar.glb` (587 tri) + `_media` (175) + `_lejos` (33) | CC0 / propio |

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Parroquia de Santa María la Mayor | Modelo propio en Baku desde `5385001VL8058N_part1` (580 m², 7,5 m) con torre de 5 × 5 m hasta 18 m en la esquina NO | Es el monumento de d4_3 |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado con **σ 4** (32 m), cota 0 = 686 m | La ventana va de 660 a 709 m (49 m de desnivel) |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.1900,40.7180,-3.1620,40.7350, 1,31 MB; 204 edificios), `cuadricula.py`
   con origen UTM 30N (484006, 4509291) → 7 × 7 = 49 cuadrados; 17 con edificios, 4 con ≥ 5. Piloto: `d4_3`.
2. **Dossier**: `npm run dossier -- data/fontanar_d4_3.json --fotos 2` (525/655 partes; `osm.json` timeout) y
   `npm run alturas -- ... --mds` (525 partes, 161 con percentiles).
3. **Ciudad**: `ciudades/fontanar/city.toml` + `tools/ciudades/fontanar/` (`FON_DIST`, relieve, `genera.py`,
   `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`); los cuadrados con `nuevo_cuadrado.py dX_Y`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/fontanar/iglesia_high_geo.json` → `iglesia_high.js` (blend +
   vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_iglesia_fon`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (`PALACIO` + grupo «Parroquia de Santa María la Mayor» con 1 caja `solid` en d4_3),
   `gente.py`, `mobiliario.py`; `validate fontanar`; `informe_paso6.md`.
7. **Revisión**: escala (2 pares), triángulos, materiales, tamaños, sha256 idénticos al repetir los programas;
   `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6.
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- 13 cuadrados con ≤ 4 edificios sueltos: fuera del piloto.
- El CEIP Virgen de la Soledad y las naves de d0_2: sin modelar.

## 5. Errores y solución

- **Arranque (`start`)**: [1152, 896] caía dentro de un edificio → [1213,4, 974,4] (nudo de calle de d4_3).
- **Tejado de la parroquia**: a cuatro aguas sobre el rectángulo mínimo salían bloques sueltos y un plano
  descolgado (planta en L: 580 m² en caja de 1.122 m²) → **tejado que sigue el contorno** (inset 1,2 m, subida
  2,2 m).
- **Dossier incompleto**: 368 de 525 partes sin percentil del láser → altura por plantas × 3 m.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/fontanar/` a la ciudad nueva y cambia nombre, `FON_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Antes de aceptar el `start` del plan, comprueba que el punto no cae dentro de un edificio (o usa un nudo de
  `streets/dX_Y.toml`).

## 7. Pendiente

- Gate `revision_visual`: ver Fontanar en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 13 con ≤ 4 edificios sueltos no están hechos).
