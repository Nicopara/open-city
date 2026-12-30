# Open City Sigüenza: el piloto del centro (Catedral de Sigüenza)

Piloto de **un cuadrado** (256 × 256 m, distrito `d0_0`) de Sigüenza (comarca de la Sierra Norte,
provincia de Guadalajara), hecho con el mismo método que Guadalajara capital.

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

Un cuadrado con la Catedral de Sigüenza (modelo propio, 6.144 triángulos), 206 bloques de casas
(Catastro + láser), 7 calles con 11 nudos, 4 manzanas, pasos de peatones, 83 piezas de mobiliario del
juego y 4 paseos de gente (28 paseantes). `validate` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `siguenza_d0_0`, radio 190 m: 381 partes completas de 551) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 2 m | Relieve del suelo: `relief.toml`, rejilla 129×129, cota 0 = 996 m s.n.m. | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil (227 de 381), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Solo referencia visual (ortofoto del dossier, 2280×2280) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles con coches, aceras, pasos y paseos | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Wikimedia Commons (2 fotos, claustro de la Catedral) | Solo mirar | CC BY 3.0; no se copian texturas |
| Modelos propios | Catedral: `catedral_siguenza.glb` (6.144 tri) + `_media` (30 %) + `_lejos` (6 %); `.blend` high en `trabajo/siguenza/catedral/` | CC0 / propio |

La ciudad se publica como **ODbL-1.0** porque usa OpenStreetMap.

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del barrio en un paso |
| Catedral de Sigüenza | Modelo propio en Baku desde las 5 partes catastrales (muros, claustro con arcada, tejados, ventanas) | Es lo que hace reconocible el sitio |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada (buffer de la media anchura OSM) | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 2 m suavizado (σ 12 celdas = 24 m), cota 0 = 996 m | Las cuestas se deciden antes de apoyar los edificios |
| Árboles y mobiliario | Piezas del juego (plane_tree, lamp, bench, bin) | No se modelan árboles ni mobiliario |

## 3. Cómo se hizo, paso a paso

1. Cuadrícula 2×3 de 256 m (origen UTM 30N 529952, 4546632); piloto `d0_0` (Catedral, Plaza Mayor, Plaza de las Cruces).
2. Dossier con `reconstructor` (`npm run dossier -- data/siguenza_d0_0.json --fotos 2` + `npm run alturas -- data/dossiers/siguenza_d0_0 --mds`).
3. `tools/ciudades/siguenza/genera.py`, `relieve.py`, `calles.py`, `gente.py`, `mobiliario.py` (copias adaptadas de Guadalajara: origen UTM y nombres).
4. Catedral: `catedral_geometria.py` → `catedral_high.js` / `catedral_lod.js` (Baku) → GLB cerca/media/lejos.
5. Exportación comprobada con `comprueba_glb.js`.
6. Revisión en `trabajo/siguenza/informe_paso7.md`.

## 4. Lo descartado

| Descartado | Motivo | En su lugar |
| --- | --- | --- |
| Empezar por `d0_1` (247 edificios, 7 POIs) | Es el cuadrado más denso | `d0_0` (82 edificios, media dificultad) |
| σ = 8 celdas en el relieve | Daba 24,2 % de pendiente (> 20 %) | σ = 12 celdas (24 m): máx 17,6 % |
| Comienzo en [200, 60] | Caía dentro de un edificio | [219, 231.4], 40 m al sur de la Catedral |
| Recortar la Catedral al cuadrado | Se perdería media catedral (x hasta 280) | Modelo entero en absoluto; al hacer d1_0 no duplicarlo |
| Bake de texturas | Materiales de color plano | Se deja para cuando haya detalle fino |

## 5. Errores y solución

| Síntoma | Causa | Solución |
| --- | --- | --- |
| `npm run dossier` sale con `osm.json: <urlopen error timed out>` | Overpass no responde | Se sigue: las calles ya venían del paso 1 (`osm_centro.xml`) |
| `npm run alturas -- data/siguenza_d0_0.json --mds` → `KeyError: 'projection'` | Con la ficha suelta el `Site` pide el campo `projection` | Pasar la carpeta del dossier: `npm run alturas -- data/dossiers/siguenza_d0_0 --mds` |
| `validate`: «el comienzo está dentro de un edificio» | `[start]` [200, 60] dentro de un bloque | Buscar un punto libre (fuera de las cajas solid) → [219, 231.4] |
| `validate`: pendiente 24,2 % | σ = 8 en el MDT | σ = 12 → 17,6 % |
| El script de la Catedral sobrescribió `trabajo/guadalajara/palacio_high_geo.json` | Al adaptar `palacio_geometria.py` la ruta de salida seguía apuntando a Guadalajara | Re-ejecutar `palacio_geometria.py` (idéntico) y corregir la ruta del script de la Catedral |
| `validate`: carriles que pisan la acera / calles repetidas (en Guadalajara, mismo código) | Ver el cuaderno de Guadalajara | Mismo `calles.py` adaptado |

## 6. Para empezar otra ciudad así

- Copiar `tools/ciudades/siguenza/` (o `guadalajara/`) y cambiar: `X0, Y_TOP`, la carpeta de la ciudad, el dossier y el `OSM`.
- El relieve necesita el MDT05 del IGN: WCS `https://servicios.idee.es/wcs-inspire/mdt`, `COVERAGEID=Elevacion4258_2`, `SUBSETTINGCRS=EPSG:4326`, `SUBSET=Lat(..)&SUBSET=Long(..)` → tif; leer `LON0/LAT0/SX/SY` de las etiquetas del tif y poner la cota 0 = mediana.
- Para el monumento: copiar `palacio_geometria.py` + `palacio_high.js` + `palacio_lod.js` y cambiar la lista de partes catastrales y la ruta de salida (¡comprobar la ruta!).

## 7. Pendiente

- `cargo jugar` y revisión visual (gate del usuario).
- `cargo test --workspace` y `tools/comparar/comparar.py mide` sin ejecutar.
- Torres, fachada principal y pináculos de la Catedral; bake de texturas.
- Resto de cuadrados de Sigüenza (d1_0, d0_1, d1_1, d0_2, d1_2) y las otras 3 comarcas de la provincia.
- Ficha publicada en Discord (#mapas) y fila en `AGENTS.md` — pendientes del usuario.
