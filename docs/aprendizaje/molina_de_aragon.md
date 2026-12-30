# Open City Molina de Aragón: el piloto de la villa (Convento de Santa Clara y Plaza de España)

Piloto de **un cuadrado** (256 × 256 m, distrito `d1_0`) de Molina de Aragón (comarca de Molina y Alto Tajo,
provincia de Guadalajara), hecho con el mismo método que las otras cuatro cabeceras de la provincia.

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

Un cuadrado con el Convento de Santa Clara (modelo propio con claustro, 652 triángulos), 152 bloques de casas
(Catastro + láser), calles con 32 nudos, 4 manzanas, pasos de peatones, 86 piezas de mobiliario del juego y
2 paseos de gente (13 paseantes). `validate` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `molina_de_aragon_d1_0`, radio 190 m: 368 partes completas de 452) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 2 m | Relieve del suelo: `relief.toml`, rejilla 129×129, `at = [256, 0]`, cota 0 = 1.091 m s.n.m. | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil (303 de 368), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Solo referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles con coches, aceras, pasos y paseos | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Wikimedia Commons (1 foto del dossier) | Solo mirar | Autor y licencia en `fotos.json`; no se copian texturas |
| Modelos propios | Convento de Santa Clara: `convento_santa_clara.glb` (652 tri) + `_media` (30 %) + `_lejos` (6 %); `.blend` high en `trabajo/molina_de_aragon/convento/` | CC0 / propio |

La ciudad se publica como **ODbL-1.0** porque usa OpenStreetMap.

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Convento de Santa Clara | Modelo propio en Baku desde 3 partes catastrales (claustro de 38,7 × 38,5 m con patio de 11,2 × 12,9 m + dos anexos) | Es el monumento con huella catastral del cuadrado |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 2 m suavizado (σ 48 celdas = 96 m), cota 0 = 1.091 m | Con σ 12 la pendiente daba 40,9 % (> 20 %) |
| Árboles y mobiliario | Piezas del juego (plane_tree, lamp, bench, bin) | No se modelan árboles ni mobiliario |

## 3. Cómo se hizo, paso a paso

1. Cuadrícula 3×2 de 256 m (origen UTM 30N 593400, 4522272); piloto `d1_0` (Plaza de España, Castillo, San Pedro, Santa Clara, Palacio de los Marqueses de Embid).
2. Dossier con `reconstructor` (`npm run dossier -- data/molina_de_aragon_d1_0.json --fotos 2` + `npm run alturas -- data/dossiers/molina_de_aragon_d1_0 --mds`).
3. `tools/ciudades/molina_de_aragon/{genera,relieve,calles,gente,mobiliario}.py` (copias adaptadas con **XOFF = 256** para la columna 1: X0 = 593400 y `box(256, 0, 512, 256)`).
4. Convento: `convento_geometria.py` → `convento_high.js` / `convento_lod.js` (Baku) → GLB cerca/media/lejos.
5. Exportación comprobada con `comprueba_glb.js`.
6. Revisión en `trabajo/molina_de_aragon/informe_paso7.md`.

## 4. Lo descartado

| Descartado | Motivo | En su lugar |
| --- | --- | --- |
| Empezar por `d1_1` (191 edificios) | Es el cuadrado más denso | `d1_0` (88 edificios, 5 POIs) |
| Modelar el Castillo de Molina de Aragón | **No está en el Catastro**: 0 partes a menos de 40 m de su punto | El Convento de Santa Clara |
| σ = 12 en el relieve | 40,9 % de pendiente | σ = 48 → 19,5 % |
| Bake de texturas | Materiales de color plano | Se deja para cuando haya detalle fino |

## 5. Errores y solución

| Síntoma | Causa | Solución |
| --- | --- | --- |
| Relieve todo a −34,0 m (plano) | `X0` de `relieve.py` seguía en 506512 (Pastrana): el tif se muestreaba fuera | `X0 = 593656` (593400 + 256) |
| `gente.py` de Pastrana sin parada | Copia de Brihuega: `CATEDRAL` seguía en (159.3, 382.3) | Corregido a (272.6, 123.2) en Pastrana; Molina (428.7, 204.6) |
| El Castillo no aparecía en Catastro | No es parte catastral (monumento sin edificio) | Se modeló el Convento de Santa Clara |

## 6. Para empezar otra ciudad así

- Copiar `tools/ciudades/molina_de_aragon/` (o `pastrana/`) y cambiar: `X0, Y_TOP`, **`XOFF`/`Z0`**, la carpeta de la ciudad, el dossier, el OSM y el nombre de distrito.
- `X0` y `Y_TOP` son el origen de la **cuadrícula**; el desplazamiento del distrito va en la caja (`box(XOFF, Z0, XOFF + CELL, Z0 + CELL)`), en el `at` del `relief.toml` y en `[start]` (coordenadas absolutas).
- Para el monumento: copiar `convento_geometria.py` + `convento_high.js` + `convento_lod.js` y cambiar la lista de partes catastrales y la ruta de salida.

## 7. Pendiente

- `cargo jugar` y revisión visual (gate del usuario).
- `cargo test --workspace` y `tools/comparar/comparar.py mide` sin ejecutar.
- Castillo de Molina de Aragón modelado a mano (fuera de Catastro); Convento con arcos de claustro y espadaña.
- Resto de cuadrados de Molina de Aragón (d0_0, d2_0, d0_1, d1_1, d2_1) y de las otras cuatro cabeceras.
- Ficha publicada en Discord (#mapas) y fila en `AGENTS.md` — pendientes del usuario.
