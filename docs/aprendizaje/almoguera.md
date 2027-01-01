# Open City Almoguera: el casco en cuadrícula (Castillo de Almoguera)

Casco de **Almoguera** (comarca de La Alcarria, provincia de Guadalajara) en una cuadrícula de **5 × 4 = 20
cuadrados** de 256 × 256 m. Hechos **los 10 cuadrados con ≥ 5 edificios OSM** (159 edificios OSM). El monumento es
el **Castillo de Almoguera** (3.488 triángulos: 13 muros y 6 torreones con almenas).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

10 distritos: **1.779 bloques** de casas (Catastro + láser), **125 nudos**, **62 calles** y 37 manzanas, **1.128
piezas** de mobiliario del juego, **37 paseos** de gente (221 paseantes) y el castillo como modelo propio (3.488
triángulos). `ciudades/almoguera` 3,16 MB (13 GLB, 2,90 MB). `validate almoguera` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de las casas (dossier `almoguera_d2_1`: 615 partes de 725). **El castillo no tiene partes catastrales** | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 161×129 de 8 m, `at = [0, 0]`, cota 0 = 687 m s.n.m., **σ 24 celdas (192 m)** | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); en el cerro del castillo máx 10 m (torreón oeste) → muros 7 m, torres 10 m; donde no hay percentil (528 de 615), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, calles, aceras, pasos y paseos; POIs; **y las murallas del castillo** (`barrier=city_wall`/`wall`) | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Castillo de Almoguera: `castillo_almoguera.glb` (3.488 tri) + `_media` (1.046) + `_lejos` (209) | CC0 / propio |

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Castillo de Almoguera | Modelo propio en Baku desde las **murallas de OSM**: 13 tramos engordados a 2,2 m y 7 m de alto + 6 torreones a 10 m, todos con almenas | No hay Catastro del castillo; en OSM es un nodo con murallas |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado con **σ 24** (192 m), cota 0 = 687 m | La ventana va de 634 a 754 m (120 m de desnivel) |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -2.9927,40.2905,-2.9762,40.3032, 660 KB; 157 edificios), `cuadricula.py` con
   origen UTM 30N (500797, 4461083) → 5 × 4 = 20 cuadrados; 15 con edificios, 10 con ≥ 5. Piloto: `d2_1`.
2. **Dossier**: `npm run dossier -- data/almoguera_d2_1.json --fotos 2` (615/725 partes; `osm.json` timeout) y
   `npm run alturas -- ... --mds` (615 partes, 99 con percentiles).
3. **Ciudad**: `ciudades/almoguera/city.toml` + `tools/ciudades/almoguera/` (`ALM_DIST`, relieve, `genera.py`,
   `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`); los cuadrados con `nuevo_cuadrado.py dX_Y`.
4. **Monumento**: `castillo_geometria.py` (lee `trabajo/almoguera/osm_d3_1.xml`) → `trabajo/almoguera/castillo_high_geo.json`
   → `castillo_high.js` y `castillo_lod.js` en Baku (`ba --session gta_castillo_alm`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (grupo «Castillo de Almoguera» con 19 cajas `solid` en d3_1), `gente.py`,
   `mobiliario.py`; `validate almoguera`; `informe_paso6.md`.
7. **Revisión**: escala (2 pares), triángulos, materiales, tamaños, sha256 idénticos al repetir los programas;
   `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6.
- Fotos de Wikimedia Commons: 0 cámaras válidas.
- 5 cuadrados con ≤ 4 edificios sueltos: fuera del piloto.
- **Santa Cecilia** (d3_0): sin modelo propio (es un edificio más del casco).

## 5. Errores y solución

- **El castillo no tiene partes catastrales**: en OSM es un nodo `historic=castle` con murallas
  `barrier=city_wall`/`wall` → se escribió `castillo_geometria.py` para leer las murallas de OSM (13 muros + 6
  torreones, 2,2 m de grosor, almenas cada 2,6 m).
- **`ROOT` no existía en `genera.py`** (la primera pasada del grupo del castillo falló con `NameError`) →
  `HERE.parents[2].parent / "trabajo"`.
- **Relieve**: σ 4 daba 31,8 % / 53,0 %; σ 16 daba 15,8 % pero 21,2 % en el otro eje → **σ 24** (192 m),
  9,0 % / 13,6 %.
- **Dossier incompleto**: 528 de 615 partes sin percentil del láser → altura por plantas × 3 m.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/almoguera/` a la ciudad nueva y cambia nombre, `ALM_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- **Si un castillo no tiene Catastro** (solo murallas de OSM), `castillo_geometria.py` de Almoguera sirve: engorda
  los `barrier=city_wall` a 2,2 m, los levanta a 7 m y los torreones (< 12 m² y < 5 m de lado) a 10 m.
- Un `NameError` de `ROOT` en `genera.py` se arregla con `HERE.parents[2].parent`.

## 7. Pendiente

- Gate `revision_visual`: ver Almoguera en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- **Sin comprobar** las alturas del castillo (7 m muros, 10 m torres) con otra fuente.
- Santa Cecilia (d3_0) sin modelo propio.
- Completar el resto de cuadrados del término (los 5 con ≤ 4 edificios sueltos no están hechos).
