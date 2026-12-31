# Open City Marchamalo: el casco en cuadrícula (iglesia de la Santa Cruz)

Casco de **Marchamalo** (comarca de La Campiña, provincia de Guadalajara) en una cuadrícula de
**9 × 8 = 72 cuadrados** de 256 × 256 m, hecha con el mismo método que Guadalajara, Sigüenza, Brihuega,
Pastrana, Molina de Aragón, Cifuentes, Sacedón, Cogolludo, Atienza, Checa, Azuqueca de Henares y Alovera.
Hechos los **14 cuadrados con ≥ 5 edificios** (333 edificios OSM).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

14 distritos: **4.347 bloques** de casas (Catastro + láser), **153 nudos** y **113 calles** con 53 manzanas,
pasos de peatones, **1.430 piezas** de mobiliario del juego, **48 paseos** de gente (308 paseantes) y la
**iglesia de la Santa Cruz** como modelo propio (877 triángulos). `ciudades/marchamalo` 8,1 MB (17 GLB, 7,0 MB).
`validate marchamalo` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossiers `marchamalo_<dist>`, radio 190 m; piloto `d3_3`: 805 partes completas de 1036) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 289×257 de 8 m, `at = [0, 0]`, cota 0 = 671 m s.n.m., σ 4 celdas (32 m) | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil (613 de 805 en el piloto), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier): sirvió para encontrar la iglesia (el POI de OSM está a 59 m) y ver que tiene torre | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia de la Santa Cruz: `iglesia_marchamalo.glb` (877 tri) + `_media` (262) + `_lejos` (52); `.blend` high en `trabajo/marchamalo/iglesia/` | CC0 / propio |

La ciudad se publica como **ODbL-1.0** porque usa OpenStreetMap.

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia de la Santa Cruz | Modelo propio en Baku desde la parte catastral `3024312VL8032S_part3` (558 m², 10 m) + torre de 23 m (MDSnE) con chapitel | Es la iglesia del piloto `d3_3` |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada (buffer 1,4 m) | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado (σ 4 celdas de 8 m = 32 m), cota 0 = 671 m | El término va de 650 a 699 m |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego (árboles, farolas, bancos, papeleras) | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.2180,40.6600,-3.1850,40.6780), `cuadricula.py` con origen UTM 30N
   (482076, 4503029) → 9 × 8 = 72 cuadrados; 29 con edificios (333), 14 con ≥ 5. Piloto: `d3_3`.
2. **Dossier**: `npm run dossier -- data/marchamalo_d3_3.json --fotos 2` (805/1036 partes; `osm.json` timeout) y
   `npm run alturas -- data/dossiers/marchamalo_d3_3 --mds` (805 partes, 197 con percentiles). `fuentes.md`.
3. **Ciudad**: `ciudades/marchamalo/city.toml` + `tools/ciudades/marchamalo/` (`distrito.py` con `MAR_DIST`,
   `relieve_ciudad.py`, `genera.py`, `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`).
   Los 14 cuadrados con `haz_cuadrados.py marchamalo 14`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/marchamalo/iglesia_high_geo.json` → `iglesia_high.js`
   (blend + vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_iglesia_mar`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (grupo «Iglesia de la Santa Cruz» con 1 caja `solid` en d3_3), `gente.py`,
   `mobiliario.py`; `validate marchamalo`; `informe_paso6.md`.
7. **Revisión**: escala (5 pares de POIs), triángulos, materiales, tamaños, sha256 idénticos al repetir los
   programas; `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6
  (`osm_<dist>.xml`).
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- El POI de OSM de la iglesia (896,0 · 896,1): está a 59 m de la iglesia; no se usa para colocarla.

## 5. Errores y solución

- **Start dentro de un edificio**: [896.0, 896.0] caía dentro de una casa → movido al nudo n25 de `d3_3`
  [896.9, 922.7].
- **Iglesia mal localizada por el POI**: el POI de OSM «Iglesia de la Santa Cruz» está a 59 m del templo →
  se buscó en la ortofoto del dossier (plaza al sureste, iglesia al noroeste) y se identificó la parcela
  `3024312VL8032S` (558 m², p50 10 m, máx 15; torre de 23 m en part2).
- **Torre sí, espadaña no**: al contrario que Alovera, aquí la ortofoto muestra torre de planta cuadrada con
  cubierta a cuatro aguas → torre de 4,5 × 4,5 m y 23 m con chapitel de 4 m.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/marchamalo/` a la ciudad nueva y cambia nombre, `MAR_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Antes de fiarte del POI de una iglesia, mira la ortofoto: en Marchamalo el POI estaba 59 m desplazado.
- Comprueba siempre si el start cae dentro de un edificio; si pasa, usa el nudo más cercano de la calle.

## 7. Pendiente

- Gate `revision_visual`: ver Marchamalo en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 58 sin edificios son campo o polígono industrial).
