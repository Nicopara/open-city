# Open City Torija: el casco en cuadrícula (castillo de Torija)

Casco de **Torija** (comarca de La Alcarria, provincia de Guadalajara) en una cuadrícula de **9 × 7 = 63
cuadrados** de 256 × 256 m. Hechos **los 9 cuadrados con ≥ 5 edificios OSM** (440 edificios OSM). El monumento es el
**castillo de Torija** (1.615 triángulos: recinto con patio, 4 torres y torre del homenaje).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

9 distritos: **2.032 bloques** de casas (Catastro + láser), **103 nudos**, **64 calles** y 35 manzanas, **1.182
piezas** de mobiliario del juego, **30 paseos** de gente (203 paseantes) y el castillo como modelo propio (1.615
triángulos). `ciudades/torija` 3,14 MB (12 GLB, 2,56 MB). `validate torija` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `torija_d4_4`: 381 partes de 487) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 289×225 de 8 m, `at = [0, 0]`, cota 0 = 973 m s.n.m., **σ 24 celdas (192 m)** | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50; para el castillo, torres al máximo 21 m y torre del homenaje 27 m); donde no hay percentil (308 de 381), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; POIs | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Castillo de Torija: `castillo_torija.glb` (1.615 tri) + `_media` (484) + `_lejos` (96) | CC0 / propio |

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Castillo de Torija | Modelo propio en Baku desde las dos partes del Catastro: recinto `_part1` (948 m², 19 m) con patio a cielo abierto, almenas, saeteras y 4 torres cilíndricas a 21 m; torre del homenaje `_part2` (169 m²) a 27 m | Es el monumento de d4_4 |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado con **σ 24** (192 m), cota 0 = 973 m | La ventana va de 890 a 990 m (100 m de desnivel) |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.0450,40.7360,-3.0170,40.7530, 2,96 MB; 440 edificios), `cuadricula.py`
   con origen UTM 30N (496083, 4511370) → 9 × 7 = 63 cuadrados; 20 con edificios, 9 con ≥ 5. Piloto: `d4_4`.
2. **Dossier**: `npm run dossier -- data/torija_d4_4.json --fotos 2` (381/487 partes; `osm.json` y commons
   timeout) y `npm run alturas -- ... --mds` (381 partes, 75 con percentiles).
3. **Ciudad**: `ciudades/torija/city.toml` + `tools/ciudades/torija/` (`TOR_DIST`, relieve, `genera.py`,
   `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`); los cuadrados con `nuevo_cuadrado.py dX_Y`.
4. **Monumento**: `castillo_geometria.py` → `trabajo/torija/castillo_high_geo.json` → `castillo_high.js` (blend +
   vista) y `castillo_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_castillo_toj`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (`PALACIO` con las dos partes + grupo «Castillo de Torija» con 5 cajas `solid` en
   d4_4), `gente.py`, `mobiliario.py`; `validate torija`; `informe_paso6.md`.
7. **Revisión**: escala (8 pares), triángulos, materiales, tamaños, sha256 idénticos al repetir los programas;
   `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6.
- Fotos de Wikimedia Commons: timeout, 0 cámaras válidas en el piloto.
- 11 cuadrados con ≤ 4 edificios sueltos: fuera del piloto.
- Iglesia de la Asunción (d4_3), polideportivo, colegios y plaza de toros: sin modelo propio.

## 5. Errores y solución

- **Relieve**: σ 4 daba 40,0 % / 39,3 % de pendiente → **σ 24** (192 m), 11,9 % / 9,4 %.
- **Castillo, parte leída**: al añadir la torre del homenaje a `PARTS`, el bucle del GML se quedaba con la última
  parte (la torre) como recinto (bounds de 22 m) → se filtra `_part1` para el recinto y `_part2` se lee aparte.
- **Arranque (`start`)**: [1152, 1152] caía fuera de los distritos ya hechos → [1477, 1134] (nudo de d5_4).
- **Dossier incompleto**: 308 de 381 partes sin percentil del láser → altura por plantas × 3 m.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/torija/` a la ciudad nueva y cambia nombre, `TOR_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Con castillos de varias partes del Catastro, filtra explícitamente la parte del recinto: el bucle del GML se
  queda con la última que coincida.

## 7. Pendiente

- Gate `revision_visual`: ver Torija en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 11 con ≤ 4 edificios sueltos no están hechos).
