# Open City Torrejón del Rey: el casco en cuadrícula (iglesia de San Julián y Santa Basilisa)

Casco de **Torrejón del Rey** (comarca de La Campiña, provincia de Guadalajara) en una cuadrícula de
**5 × 5 = 25 cuadrados** de 256 × 256 m, hecha con el mismo método que Guadalajara, Sigüenza, Brihuega,
Pastrana, Molina de Aragón, Cifuentes, Sacedón, Cogolludo, Atienza, Checa, Azuqueca de Henares, Alovera,
Marchamalo, Cabanillas del Campo, Villanueva de la Torre y El Casar. Hechos los **9 cuadrados con ≥ 5
edificios OSM** (177 edificios OSM).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

9 distritos: **1.866 bloques** de casas (Catastro + láser), **147 nudos** y **106 calles** con 40 manzanas,
pasos de peatones, **1.063 piezas** de mobiliario del juego, **39 paseos** de gente (192 paseantes) y la
**iglesia de San Julián y Santa Basilisa** como modelo propio (613 triángulos). `ciudades/torrejon_del_rey`
3,4 MB (12 GLB, 2,9 MB). `validate torrejon_del_rey` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossiers `torrejon_del_rey_<dist>`, radio 190 m; piloto `d1_3`: 602 partes completas de 803) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 161×161 de 8 m, `at = [0, 0]`, cota 0 = 730 m s.n.m., σ 4 celdas (32 m) | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil (438 de 602 en el piloto), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia de San Julián y Santa Basilisa: `iglesia_torrejon.glb` (613 tri) + `_media` (183) + `_lejos` (35); `.blend` high en `trabajo/torrejon_del_rey/iglesia/` | CC0 / propio |

La ciudad se publica como **ODbL-1.0** porque usa OpenStreetMap.

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia de San Julián y Santa Basilisa | Modelo propio en Baku desde la parte `1796701VK7919N_part1` (423 m², 10 m) + torre de 19 m (MDSnE) con chapitel | Es la iglesia del piloto `d1_3` |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada (buffer 1,4 m) | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado (σ 4 celdas de 8 m = 32 m), cota 0 = 730 m | El término va de 709 a 764 m |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego (árboles, farolas, bancos, papeleras) | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: **ojo** con el centro que da Nominatim (es el del polígono administrativo, 40,667864 ·
   -3,342378, a 2,5 km del pueblo); el pueblo está en 40,644446 · -3,337086 (Ayuntamiento) → tesela OSM
   bbox -3.3500,40.6360,-3.3240,40.6540 (177 edificios); `cuadricula.py` con origen UTM 30N (471181, 4500261) →
   5 × 5 = 25 cuadrados; 12 con edificios, 9 con ≥ 5. Piloto: `d1_3`.
2. **Dossier**: `npm run dossier -- data/torrejon_del_rey_d1_3.json --fotos 2` (602/803 partes;
   `osm.json` timeout) y `npm run alturas -- ... --mds` (602 partes, 166 con percentiles). `fuentes.md`.
3. **Ciudad**: `ciudades/torrejon_del_rey/city.toml` + `tools/ciudades/torrejon_del_rey/` (`distrito.py` con
   `TOR_DIST`, `relieve_ciudad.py`, `genera.py`, `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`).
   Los 9 cuadrados con `haz_cuadrados.py torrejon_del_rey 9`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/torrejon_del_rey/iglesia_high_geo.json` → `iglesia_high.js`
   (blend + vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_iglesia_tor`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (grupo «Iglesia de San Julián y Santa Basilisa» con 1 caja `solid` en d1_3),
   `gente.py`, `mobiliario.py`; `validate torrejon_del_rey`; `informe_paso6.md`.
7. **Revisión**: escala (5 pares de POIs), triángulos, materiales, tamaños, sha256 idénticos al repetir los
   programas; `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6
  (`osm_<dist>.xml`).
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- El centro del polígono que da Nominatim para la cuadrícula: está a 2,5 km del pueblo.

## 5. Errores y solución

- **Nominatim da el centro del polígono administrativo** (40,667864 · -3,342378), no el del pueblo: la primera
  tesela OSM (bbox -3.36..-3.33, 40.66..40.678) solo tenía 12 edificios y Catastro daba 40 partes en 1,5 km. Se
  buscó el Ayuntamiento en Nominatim (40,644446 · -3,337086) y se rehízo la tesela (177 edificios).
- **Catastro WFS rechaza bbox grandes**: «Area of extension out of limits» con 1.536 × 1.536 m → se troceó en
  teselas de 512 m (9 peticiones).
- **Start dentro de un edificio**: [384.0, 896.0] caía dentro de una casa → movido al nudo n16 de `d1_3`
  [377.9, 892.8].
- **Base negativa**: la iglesia tiene base −11,46 m (el casco está en ladera).

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/torrejon_del_rey/` a la ciudad nueva y cambia nombre, `TOR_DIST`, origen (`X0, Y_TOP`)
  y la rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- **Comprueba que el centro de Nominatim es el del pueblo**: busca el Ayuntamiento si el `place` devuelve
  `boundary`; si no, la tesela sale en mitad del campo.
- Si necesitas Catastro de un área grande, pide teselas de ≤ 512 m.

## 7. Pendiente

- Gate `revision_visual`: ver Torrejón del Rey en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 13 sin edificios son campo).
