# Open City Pozo de Guadalajara: el casco en cuadrícula (iglesia de San Mateo Apóstol)

Casco de **Pozo de Guadalajara** (comarca de La Campiña, provincia de Guadalajara) en una cuadrícula de **6 × 5 = 30
cuadrados** de 256 × 256 m. Hechos **los 4 cuadrados con ≥ 5 edificios OSM** (157 edificios OSM). El monumento es la
**Iglesia de San Mateo Apóstol** (431 triángulos, torre de 11 m).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

4 distritos: **752 bloques** de casas (Catastro + láser), **45 nudos**, **24 calles** y 11 manzanas, **338 piezas**
de mobiliario del juego, **11 paseos** de gente (73 paseantes) y la iglesia como modelo propio (431 triángulos).
`ciudades/pozo_de_guadalajara` 1,40 MB (7 GLB, 1,16 MB). `validate pozo_de_guadalajara` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `pozo_de_guadalajara_d4_0`: 317 partes de 410) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 193×161 de 8 m, `at = [0, 0]`, cota 0 = 887 m s.n.m., **σ 4 celdas (32 m)** | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50; para la torre, el máximo 11 m); donde no hay percentil (218 de 317), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; POIs | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia de San Mateo Apóstol: `iglesia_pozo_de_guadalajara.glb` (431 tri) + `_media` (128) + `_lejos` (24) | CC0 / propio |

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia de San Mateo Apóstol | Modelo propio en Baku desde `4830101VK8843S_part1` (347 m², 6 m) con torre de 5 × 5 m hasta 11 m en el extremo oeste | Es el monumento de d4_0 |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado con **σ 4** (32 m), cota 0 = 887 m | La ventana va de 878 a 892 m (14 m de desnivel) |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.1960,40.4860,-3.1660,40.5040, 698 KB; 157 edificios), `cuadricula.py`
   con origen UTM 30N (483624, 4482874) → **6 × 5 = 30** cuadrados (ampliada de 5 a 6 columnas); 11 con edificios,
   4 con ≥ 5. Piloto: `d4_0`.
2. **Dossier**: `npm run dossier -- data/pozo_de_guadalajara_d4_0.json --fotos 2` (317/410 partes; `osm.json`
   timeout) y `npm run alturas -- ... --mds` (317 partes, 98 con percentiles).
3. **Ciudad**: `ciudades/pozo_de_guadalajara/city.toml` + `tools/ciudades/pozo_de_guadalajara/` (`POZ_DIST`,
   relieve, `genera.py`, `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`); los cuadrados con
   `nuevo_cuadrado.py dX_Y`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/pozo_de_guadalajara/iglesia_high_geo.json` → `iglesia_high.js`
   (blend + vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_iglesia_poz`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (`PALACIO` + grupo «Iglesia de San Mateo Apóstol» con 1 caja `solid` en d4_0),
   `gente.py`, `mobiliario.py`; `validate pozo_de_guadalajara`; `informe_paso6.md`.
7. **Revisión**: escala (3 pares), triángulos, materiales, tamaños, sha256 idénticos al repetir los programas;
   `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6.
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- 7 cuadrados con ≤ 4 edificios sueltos: fuera del piloto.
- El CEIP Santa Brígida: sin modelo propio.

## 5. Errores y solución

- **Rejilla**: con 5 columnas el mapa cortaba calles del casco por el este → **6 columnas**. La revisión a ojo de
  la rejilla ampliada dio timeout (sin comprobar); comprobado por números.
- **Ventanas de la iglesia**: con las filas por defecto (2,1 y 8,1 m) salían bloques flotando sobre el tejado (la
  nave mide 6 m) → filas a 1,4 y 3,5 m (1,1 × 1,5 m).
- **Arranque (`start`)**: [1152, 128] caía dentro de un edificio → [1133,9, 198,6] (nudo de d4_0).
- **Dossier incompleto**: 218 de 317 partes sin percentil del láser → altura por plantas × 3 m.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/pozo_de_guadalajara/` a la ciudad nueva y cambia nombre, `POZ_DIST`, origen (`X0, Y_TOP`) y
  la rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Con iglesias bajas (< 8 m), baja las filas de ventanas de `add_windows` o quedarán por encima del tejado.

## 7. Pendiente

- Gate `revision_visual`: ver Pozo de Guadalajara en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 7 con ≤ 4 edificios sueltos no están hechos).
