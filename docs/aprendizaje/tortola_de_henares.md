# Open City Tórtola de Henares: el casco en cuadrícula (sin edificios en OSM)

Casco de **Tórtola de Henares** (comarca de La Alcarria, provincia de Guadalajara) en una cuadrícula de **3 × 3 = 9
cuadrados** de 256 × 256 m. Hechos **los 2 cuadrados del casco** (Catastro: 538 y 433 partes; **OSM no tiene
edificios** en esta localidad). El monumento es la **iglesia de Nuestra Señora de la Asunción** (497 triángulos,
torre de 15 m).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

2 distritos: **635 bloques** de casas (Catastro + láser), **76 nudos**, **45 calles** y 20 manzanas, **306 piezas**
de mobiliario del juego, **20 paseos** de gente (78 paseantes) y la iglesia como modelo propio (497 triángulos).
`ciudades/tortola_de_henares` 992 KB (5 GLB, 853 KB). `validate tortola_de_henares` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | **Todo el casco**: plantas, pisos y partes de los edificios (dossier `tortola_de_henares_d1_1`: 538 partes de 654; `_d0_1`: 433 de 582) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 97×97 de 8 m, `at = [0, 0]`, cota 0 = 733 m s.n.m., σ 4 | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50; para la torre, la celda de 15 m al oeste de la planta); donde no hay percentil (431 de 538), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | **Solo** cuadrícula, calles, aceras, pasos y paseos y los POIs (Ayuntamiento, iglesia) | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia de Nuestra Señora de la Asunción: `iglesia_tortola_de_henares.glb` (497 tri) + `_media` (148) + `_lejos` (28) | CC0 / propio |

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser (OSM no tiene edificios) | Silueta del casco en un paso |
| Iglesia de Nuestra Señora de la Asunción | Modelo propio en Baku desde `9565402VL8096N_part2` (318 m², 11 m) con torre de 4 × 4 m hasta 15 m en el extremo oeste | Es el monumento de d1_1 |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado con σ 4 (32 m), cota 0 = 733 m | La ventana va de 713 a 768 m (55 m de desnivel) |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.1338,40.7008,-3.1130,40.7126, 467 KB; **3 edificios**), `cuadricula.py` con
   origen UTM 30N (489109, 4506598) → 3 × 3 = 9 cuadrados centrados en la iglesia (40,706770 · -3.124383; el
   centro de la relación de Nominatim cae ~1 km al NE). Como OSM no tiene edificios, los cuadrados del casco se
   eligen por Catastro: d1_1 y d0_1.
2. **Dossier**: `npm run dossier -- data/tortola_de_henares_d1_1.json --fotos 2` (538/654 partes; `osm.json`
   timeout) y lo mismo para d0_1 (433/582); `npm run alturas -- ... --mds`.
3. **Ciudad**: `ciudades/tortola_de_henares/city.toml` + `tools/ciudades/tortola_de_henares/` (`TTH_DIST`,
   relieve, `genera.py`, `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`); los cuadrados con
   `nuevo_cuadrado.py dX_Y`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/tortola_de_henares/iglesia_high_geo.json` → `iglesia_high.js`
   y `iglesia_lod.js` en Baku (`ba --session gta_iglesia_tth`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (`PALACIO` + grupo «Iglesia de Nuestra Señora de la Asunción» con 1 caja `solid` en
   d1_1), `gente.py`, `mobiliario.py`; `validate tortola_de_henares`; `informe_paso6.md`.
7. **Revisión**: escala (1 par), triángulos, materiales, tamaños, sha256 idénticos al repetir los programas;
   `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6.
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- Los 7 cuadrados sin Catastro (0 partes): fuera del piloto.

## 5. Errores y solución

- **OSM sin edificios**: en toda la tesela hay 3 `building=yes` → los cuadrados del casco se eligieron por
  Catastro y todos los bloques salen del Catastro.
- **Dossier con 2 GML**: `tortola_de_henares_d1_1` trae dos `*-catastro.gml`; `genera.py` e `iglesia_geometria.py`
  leían solo el primero (`next(...)`) → **d1_1 salió con 0 triángulos** y la iglesia no se encontraba. Corregido:
  se leen **todos** los GML del dossier (745 partes en d1_1).
- **Arranque (`start`)**: [384, 384] caía dentro de un edificio → [291,6, 338,1] (nudo de d1_1).
- **Dossier incompleto**: 431 de 538 partes sin percentil del láser → altura por plantas × 3 m.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/tortola_de_henares/` a la ciudad nueva y cambia nombre, `TTH_DIST`, origen (`X0, Y_TOP`) y
  la rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- **Si un pueblo no tiene edificios en OSM**, no lo descartes: el Catastro basta para el casco; usa los POIs y las
  calles de OSM para elegir los cuadrados.
- Antes de fiarte de un 0 triángulos, mira si el dossier trae más de un `*-catastro.gml`.

## 7. Pendiente

- Gate `revision_visual`: ver Tórtola de Henares en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- **Sin comprobar** la torre de 15 m (una celda del MDSnE al oeste de la planta).
- Completar el resto de cuadrados del término (los 7 sin Catastro no están hechos).
