# Open City Jadraque: el casco en cuadrícula (iglesia de San Juan Bautista)

Casco de **Jadraque** (comarca de La Alcarria, provincia de Guadalajara) en una cuadrícula de **8 × 7 = 56 cuadrados**
de 256 × 256 m. Hechos **los 13 cuadrados con ≥ 5 edificios OSM** (568 edificios OSM). El monumento es la **iglesia
de San Juan Bautista** (626 triángulos, torre de 35 m).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

13 distritos: **1.893 bloques** de casas (Catastro + láser), **214 nudos**, **99 calles** y 58 manzanas, **1.601
piezas** de mobiliario del juego, **55 paseos** de gente (311 paseantes) y la iglesia como modelo propio (626
triángulos). `ciudades/jadraque` 3,21 MB (16 GLB, 2,62 MB). `validate jadraque` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `jadraque_d4_2`: 657 partes de 829; iglesia del dossier `jadraque_d5_2`) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 257×225 de 8 m, `at = [0, 0]`, cota 0 = 853 m s.n.m., **σ 32 celdas (256 m)** | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50; para la torre, la celda de 35 m en el hueco oeste); donde no hay percentil (508 de 657), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; POIs | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia de San Juan Bautista: `iglesia_jadraque.glb` (626 tri) + `_media` (187) + `_lejos` (36) | CC0 / propio |

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia de San Juan Bautista | Modelo propio en Baku desde `6707701WL0360N_part1` (1.184 m², 12 m) con torre de 5 × 5 m hasta 35 m en el hueco oeste de la planta | Es el monumento de d5_2 |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado con **σ 32** (256 m), cota 0 = 853 m | La ventana va de 781 a 1003 m (222 m de desnivel) |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -2.9390,40.9170,-2.9060,40.9360, 2,05 MB; 565 edificios), `cuadricula.py` con
   origen UTM 30N (505237, 4531223) → **8 × 7 = 56** cuadrados (ampliada de 6 a 7 filas para que entre el castillo);
   29 con edificios, 13 con ≥ 5. Piloto: `d4_2`.
2. **Dossier**: `npm run dossier -- data/jadraque_d4_2.json --fotos 2` (657/829 partes; `osm.json` timeout) y
   `npm run alturas -- ... --mds` (657 partes, 155 con percentiles).
3. **Ciudad**: `ciudades/jadraque/city.toml` + `tools/ciudades/jadraque/` (`JAD_DIST`, relieve, `genera.py`,
   `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`); los cuadrados con `nuevo_cuadrado.py dX_Y`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/jadraque/iglesia_high_geo.json` → `iglesia_high.js` (blend +
   vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_iglesia_jad`), con el dossier
   `jadraque_d5_2`.
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (`PALACIO` + grupo «Iglesia de San Juan Bautista» con 1 caja `solid` en d5_2), `gente.py`,
   `mobiliario.py`; `validate jadraque`; `informe_paso6.md`.
7. **Revisión**: escala (5 pares), triángulos, materiales, tamaños, sha256 idénticos al repetir los programas;
   `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6.
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- 16 cuadrados con ≤ 4 edificios sueltos: fuera del piloto.
- **El Castillo de Jadraque** (d1_6): ese cuadrado tiene 0 edificios OSM (solo 1 calle); queda fuera del casco y
  pendiente de un paso propio.

## 5. Errores y solución

- **Rejilla**: con 6 filas el castillo (z 1.546,7) quedaba 10 m fuera → **8 × 7**.
- **Relieve**: σ 4 daba 61,9 % → σ 20 27,5 % → **σ 32** (256 m), 16,3 % / 13,0 %.
- **Arranque (`start`)**: [1152, 640] caía dentro de un edificio → [1128,2, 601,4] (nudo de d4_2).
- **Tejado de la iglesia**: con tejado que sigue el contorno (inset 1,2) salían bordes dentados y un hueco
  triangular oscuro → **a cuatro aguas** (queda una cuña estrecha junto al vértice).
- **Torre de 35 m**: sale de una sola celda del MDSnE en el hueco oeste de la planta (con la vecina a 22 m); el
  Catastro no tiene polígono propio. Se modela como torre; **sin comprobar** que no sea una grúa.
- **Dossier incompleto**: 508 de 657 partes sin percentil del láser → altura por plantas × 3 m.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/jadraque/` a la ciudad nueva y cambia nombre, `JAD_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Con desniveles de más de 200 m en la ventana, σ 32 o más; con σ 4 salen cuestas del 60 %.
- Si un POI cae en un cuadrado con 0 edificios (castillo, ermita), no entra en el casco: anótalo como pendiente.

## 7. Pendiente

- Gate `revision_visual`: ver Jadraque en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- **Castillo de Jadraque** (d1_6): paso propio pendiente.
- **Sin comprobar** la torre de 35 m (una celda del MDSnE).
- Completar el resto de cuadrados del término (los 16 con ≤ 4 edificios sueltos no están hechos).
