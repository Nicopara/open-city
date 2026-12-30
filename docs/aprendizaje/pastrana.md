# Open City Pastrana: el piloto de la villa ducal (Palacio Ducal y Plaza de la Hora)

Piloto de **un cuadrado** (256 × 256 m, distrito `d1_0`) de Pastrana (comarca de la Alcarria Baja,
provincia de Guadalajara), hecho con el mismo método que Guadalajara, Sigüenza y Brihuega.

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

Un cuadrado con el Palacio Ducal de Pastrana (modelo propio en anillo, 138 triángulos), 248 bloques de casas
(Catastro + láser), calles con 32 nudos, 3 manzanas, pasos de peatones, 135 piezas de mobiliario del
juego y 3 paseos de gente (20 paseantes). `validate` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `pastrana_d1_0`, radio 190 m: 505 partes completas de 699) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 2 m | Relieve del suelo: `relief.toml`, rejilla 129×129, `at = [256, 0]`, cota 0 = 754 m s.n.m. | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil (408 de 505), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Solo referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles con coches, aceras, pasos y paseos | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Wikimedia Commons (2 fotos del dossier) | Solo mirar | Autor y licencia en `fotos.json`; no se copian texturas |
| Modelos propios | Palacio Ducal: `palacio_ducal_pastrana.glb` (138 tri) + `_media` (30 %) + `_lejos` (6 %); `.blend` high en `trabajo/pastrana/palacio/` | CC0 / propio |

La ciudad se publica como **ODbL-1.0** porque usa OpenStreetMap.

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Palacio Ducal | Modelo propio en Baku desde su única parte catastral (anillo de 61,1 × 56,8 m con patio de 33,6 × 33,5 m) | Es el edificio más reconocible del cuadrado |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 2 m suavizado (σ 24 celdas = 48 m), cota 0 = 754 m | Con σ 12 la pendiente daba 30,4 % (> 20 %) |
| Árboles y mobiliario | Piezas del juego (plane_tree, lamp, bench, bin) | No se modelan árboles ni mobiliario |

## 3. Cómo se hizo, paso a paso

1. Cuadrícula 2×2 de 256 m (origen UTM 30N 506256, 4474304); piloto `d1_0` (Palacio Ducal, Plaza de la Hora, Palacio Viejo, Plaza de Toros).
2. Dossier con `reconstructor` (`npm run dossier -- data/pastrana_d1_0.json --fotos 2` + `npm run alturas -- data/dossiers/pastrana_d1_0 --mds`).
3. `tools/ciudades/pastrana/{genera,relieve,calles,gente,mobiliario}.py` (copias adaptadas con **XOFF = 256** para la columna 1: X0 = 506256 y `box(256, 0, 512, 256)`).
4. Palacio Ducal: `palacio_geometria.py` → `palacio_high.js` / `palacio_lod.js` (Baku) → GLB cerca/media/lejos.
5. Exportación comprobada con `comprueba_glb.js`.
6. Revisión en `trabajo/pastrana/informe_paso7.md`.

## 4. Lo descartado

| Descartado | Motivo | En su lugar |
| --- | --- | --- |
| Empezar por `d0_1` (84 edificios, 5 POIs) | El paso 1 recomendó `d1_0` (71 edificios, 4 POIs) por ser el más reconocible y menos denso | `d1_0` |
| X0 desplazado a la columna (X0 = 506512) | Las coordenadas del TOML son absolutas de ciudad: los bloques caían en x 0…256 (fuera del distrito) | X0 = 506256 y `box(256, 0, 512, 256)` |
| σ = 12 en el relieve | 30,4 % de pendiente | σ = 24 → 19,3 % |
| Modelar también Palacio Viejo y Plaza de Toros | Sin fotos propias; el encargo de un cuadrado es un monumento | Bloques de relleno |
| Bake de texturas | Materiales de color plano | Se deja para cuando haya detalle fino |

## 5. Errores y solución

| Síntoma | Causa | Solución |
| --- | --- | --- |
| `validate`: «el comienzo (`start`) está en (128, 128), fuera de todos los distritos» | El distrito es `d1_0` (x 256…512) | `[start]` [384, 128] |
| `validate`: «relief.toml: no llega a cubrir el distrito d1_0» | `relief.toml` llevaba `at = [0, 0]` | `at = [256, 0]` (XOFF) |
| `NameError: Z0` en `relieve.py` | El reemplazo del bloque `Z0 = 256` no encontró el texto | Añadir `Z0 = 0.0` y `XOFF = 256.0` a mano |
| Los bloques salían en x 0…256 (fuera del distrito) | `X0 = 506512` desplazaba el origen en vez de desplazar la caja | `X0 = 506256` + `box(XOFF, 0, XOFF + 256, 256)` |
| `palacio_pastrana*.glb` en vez de `palacio_ducal_pastrana*.glb` | Reemplazo de texto encadenado (`catedral_siguenza` → `palacio_pastrana`) | Renombrar en `palacio_lod.js` y borrar los antiguos |
| La cámara de arriba a 560 m cortaba bloques | El encuadre vertical (~254 m) no cubre 256 m | Cámara a 780 m |

## 6. Para empezar otra ciudad así

- Copiar `tools/ciudades/pastrana/` (o `brihuega/`) y cambiar: `X0, Y_TOP`, **`XOFF`/`Z0` según la columna o fila**, la carpeta de la ciudad, el dossier, el OSM y el nombre de distrito.
- `X0` y `Y_TOP` son siempre el origen de la **cuadrícula**; el desplazamiento del distrito va en la caja (`box(XOFF, Z0, XOFF + CELL, Z0 + CELL)`) y en el `at` del `relief.toml`.
- Para el monumento: copiar `palacio_geometria.py` + `palacio_high.js` + `palacio_lod.js` y cambiar la lista de partes catastrales y la ruta de salida.

## 7. Pendiente

- `cargo jugar` y revisión visual (gate del usuario).
- `cargo test --workspace` y `tools/comparar/comparar.py mide` sin ejecutar.
- Palacio Ducal: ventanas, torre de esquina y arcada del patio (v1 es un blockout).
- Resto de cuadrados de Pastrana (d0_0, d0_1, d1_1) y la comarca de Molina y Alto Tajo.
- Ficha publicada en Discord (#mapas) y fila en `AGENTS.md` — pendientes del usuario.
