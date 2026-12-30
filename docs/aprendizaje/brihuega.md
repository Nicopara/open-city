# Open City Brihuega: el piloto del casco histórico (Ayuntamiento y Plaza Mayor)

Piloto de **un cuadrado** (256 × 256 m, distrito `d0_1`) de Brihuega (comarca de la Alcarria Alta,
provincia de Guadalajara), hecho con el mismo método que Guadalajara y Sigüenza.

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

Un cuadrado con el Ayuntamiento de Brihuega (modelo propio, 647 triángulos), 391 bloques de casas
(Catastro + láser), 19 calles con 32 nudos, 8 manzanas, pasos de peatones, 107 piezas de mobiliario del
juego y 8 paseos de gente (31 paseantes). `validate` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `brihuega_d0_1`, radio 190 m: 675 partes completas de 819) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 2 m | Relieve del suelo: `relief.toml`, rejilla 129×129, `at = [0, 256]`, cota 0 = 898 m s.n.m. | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil (531 de 675), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Solo referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles con coches, aceras, pasos y paseos | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Ayuntamiento: `ayuntamiento_brihuega.glb` (647 tri) + `_media` (30 %) + `_lejos` (6 %); `.blend` high en `trabajo/brihuega/ayuntamiento/` | CC0 / propio |

La ciudad se publica como **ODbL-1.0** porque usa OpenStreetMap.

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Ayuntamiento de Brihuega | Modelo propio en Baku desde 3 partes catastrales (dos cuerpos de 3 plantas y un anejo) | Es el edificio más reconocible del cuadrado |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 2 m suavizado (σ 8 celdas = 16 m), cota 0 = 898 m | Las cuestas se deciden antes de apoyar los edificios |
| Árboles y mobiliario | Piezas del juego (plane_tree, lamp, bench, bin) | No se modelan árboles ni mobiliario |

## 3. Cómo se hizo, paso a paso

1. Cuadrícula 2×2 de 256 m (origen UTM 30N 510800, 4512384); piloto `d0_1` (Plaza Mayor, Castillo de Peña Bermeja, Arco-Puerta de la Guía, Ayuntamiento, Plaza del Coso).
2. Dossier con `reconstructor` (`npm run dossier -- data/brihuega_d0_1.json --fotos 2` + `npm run alturas -- data/dossiers/brihuega_d0_1 --mds`).
3. `tools/ciudades/brihuega/{genera,relieve,calles,gente,mobiliario}.py` (copias adaptadas de Sigüenza con **Z0 = 256** para la fila 1 de la cuadrícula).
4. Ayuntamiento: `ayuntamiento_geometria.py` → `ayuntamiento_high.js` / `ayuntamiento_lod.js` (Baku) → GLB cerca/media/lejos.
5. Exportación comprobada con `comprueba_glb.js`.
6. Revisión en `trabajo/brihuega/informe_paso7.md`.

## 4. Lo descartado

| Descartado | Motivo | En su lugar |
| --- | --- | --- |
| Empezar por `d0_0` (258 edificios) | Menos reconocible que el casco con la Plaza Mayor | `d0_1` (228 edificios, 7 POIs) |
| Modelar el Castillo de Peña Bermeja | Sus partes van de z 491 a 545: media fuera del cuadrado (el límite es 512) y sin altura MDS | Bloques de relleno |
| Modelar el Arco-Puerta de la Guía | 7,5 × 7,6 m, pegado a un muro de 76 × 53 m (muralla) que tampoco cabe bien | Bloques de relleno |
| Fotos de Commons | La API respondió `cirrussearch-too-busy-error` | Modelo solo con Catastro + MDSnE (sin detalle de fachada) |
| Un `d0_1.toml` con coordenadas locales | El juego usa coordenadas absolutas de ciudad | x 0…256, z 256…512; `relief.toml` con `at = [0, 256]` |

## 5. Errores y solución

| Síntoma | Causa | Solución |
| --- | --- | --- |
| `validate`: «el comienzo está dentro de un edificio» | `[start]` [128, 380] dentro de un bloque | Punto libre buscado con las cajas solid → [136, 384] |
| `FileNotFoundError: ciudades/brihuega/scenery/d0_1.toml` | El directorio `scenery/` no existía al primer `genera.py` | `mkdir -p ciudades/brihuega/scenery` |
| `FileNotFoundError: relief.toml` al ejecutar `genera.py` | `genera.py` necesita el relieve (se hace en p3d) | Ejecutar `relieve.py` antes que `genera.py` |
| Las cámaras del render de arriba cortaban bloques | A 560 m el encuadre vertical (~254 m) no cubre 256 m | Subir la cámara a 780 m |
| `comprueba_glb.js` apuntaba a `catedral_brihuega.glb` | Reemplazo de texto encadenado (`catedral_siguenza`→`catedral_brihuega`) | Corregido a `ayuntamiento_brihuega.glb` |

## 6. Para empezar otra ciudad así

- Copiar `tools/ciudades/brihuega/` (o `siguenza/`) y cambiar: `X0, Y_TOP`, **`Z0` (256 para la fila 1)**, la carpeta de la ciudad, el dossier, el OSM y el nombre de distrito (`d0_1`).
- En `relieve.py`: `gz = Z0 + np.arange(N)*CELL` y escribir `at = [0.0, Z0]`.
- En `genera.py` y `calles.py`: `box(0, Z0, CELL, Z0 + CELL)` en vez de `box(0, 0, CELL, CELL)`.
- Para el monumento: copiar `ayuntamiento_geometria.py` + `ayuntamiento_high.js` + `ayuntamiento_lod.js` y cambiar la lista de partes catastrales y la ruta de salida.

## 7. Pendiente

- `cargo jugar` y revisión visual (gate del usuario).
- `cargo test --workspace` y `tools/comparar/comparar.py mide` sin ejecutar.
- Fotos de Brihuega (Commons) y detalle del Ayuntamiento (torre del reloj, balcones); Castillo y Arco-Puerta como modelos propios.
- Resto de cuadrados de Brihuega (d0_0, d1_0, d1_1) y las otras 2 comarcas (Alcarria Baja y Molina y Alto Tajo).
- Ficha publicada en Discord (#mapas) y fila en `AGENTS.md` — pendientes del usuario.
