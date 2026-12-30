# Open City Guadalajara: el piloto del centro (Palacio del Infantado)

Piloto de **un cuadrado** (256 × 256 m, distrito `d0_0`) de Guadalajara capital, hecho
desde cero con datos oficiales y modelado con Blender headless (Baku). Es el primero de
la provincia de Guadalajara (5 comarcas: La Campiña, Sierra Norte, Alcarria Alta,
Alcarria Baja, Molina y Alto Tajo).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

Un cuadrado con el Palacio del Infantado (modelo propio, 7.395 triángulos), 220 bloques
de casas (Catastro + láser), 13 calles con 20 nudos, 32 pasos de peatones, 5 manzanas,
114 piezas de mobiliario del juego y 5 paseos de gente (31 paseantes). `validate` pasa sin
errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `guadalajara_d0_0`, radio 190 m) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 2 m | Relieve del suelo: `relief.toml`, rejilla 129×129, cota 0 = 680 m s.n.m. | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil, plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Solo referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles con coches, aceras, pasos y paseos | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Wikimedia Commons (2 fotos del patio, José Luis Filpo Cabana) | Solo mirar el patio y la fachada | CC BY 3.0; no se copian texturas |
| Modelos propios | Palacio del Infantado: `palacio_infantado.glb` (7.395 tri) + `_media` (30 %) + `_lejos` (6 %); `.blend` high en `trabajo/guadalajara/palacio/` | CC0 / propio |

La ciudad se publica como **ODbL-1.0** porque usa OpenStreetMap.

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Es rápido y da la silueta del barrio |
| Palacio del Infantado | Modelo propio en Baku a partir de las 6 partes catastrales (muros, patio, arcada, garitas, tejados) | Es lo que hace reconocible el sitio |
| Calles y aceras | Red desde OSM; las aceras son el complemento de la calzada (buffer de la media anchura OSM) | El motor necesita nudos, calles y manzanas |
| Relieve | MDT 2 m suavizado (σ 16 m), calles llanas de acera a acera | Las cuestas se deciden antes de apoyar los edificios |
| Árboles y mobiliario | Piezas del juego (plane_tree, lamp, bench, bin) | No se modelan árboles ni mobiliario |

## 3. Cómo se hizo, paso a paso

1. Cuadrícula 4×3 de 256 m (origen UTM 30N 485600, 4498448); piloto `d0_0`.
2. Dossier con `reconstructor` (`npm run dossier` + `npm run alturas -- --mds`).
3. Bloques: `tools/ciudades/guadalajara/genera.py` (GLB con color por vértice + `scenery/d0_0.toml` con cajas `solid`); relieve con `relieve.py`.
4. Palacio: `palacio_geometria.py` (malla por material desde el Catastro) → `palacio_high.js` y `palacio_lod.js` en Baku → GLB cerca/media/lejos.
5. Exportación comprobada con `comprueba_glb.js` (reimporta en Baku y mide).
6. Calles: `calles.py` (nudos, calles, pasos y manzanas); gente: `gente.py`; mobiliario: `mobiliario.py`.
7. Revisión en `trabajo/guadalajara/informe_paso7.md`.

## 4. Lo descartado

| Descartado | Motivo | En su lugar |
| --- | --- | --- |
| Calles de OSM sin simplificar | Los quiebros a <8 m no pasan el comprobador y los arcos de giro pisan la acera | Simplificar 1,5 m, nudos en cruces y quiebros, quitar pinchos y adelgazar a 8 m |
| Calles `pedestrian`, `service` y `track` para coches | Son peatonales o demasiado estrechas | Quedan como acera; la red de coches solo usa primary/secondary/tertiary/residential/unclassified |
| `one_way` de OSM | Un fondo de saco de un sentido deja carriles sin salida | Todas las calles de dos sentidos |
| Bake de texturas del Palacio | Los 4 materiales son de color plano: no hay detalle que hornear | Se deja para cuando el modelo tenga detalle fino (`gdl.p4c-bake`) |
| Tejados a dos aguas por rectángulo mínimo | En plantas irregulares el rectángulo sobresalía y el tejado flotaba | Tejado de anillo en el patio y faldones con buffer −2 m en el resto |
| Ventanas en el rectángulo mínimo | Flotaban (hasta 3.172 vértices lejos del muro) | Ventanas sobre las aristas reales del contorno |

## 5. Errores y solución

| Síntoma | Causa | Solución |
| --- | --- | --- |
| `Falta Catastro` al hacer el dossier | El WFS del Catastro estaba en mantenimiento (15:15–19:00) | Reintentar más tarde; mientras, `fuentes.md` a mano |
| `validate`: `missing field 'block'` | `streets/d0_0.toml` sin las claves `node`, `street`, `block` | Escribir el fichero completo desde el generador |
| `validate`: «la calle X está repetida» | Cada tramo entre nudos iba como una calle con el mismo nombre | Encadenar los tramos por nombre en una sola `[[street]]`; los ramales sueltos, «(tramo N)» |
| `validate`: «un carril se sube a la acera» | Las polilíneas de las calles no coincidían con las de las aceras | Calcular las aceras con las MISMAS polilíneas de la red (buffer + extremos redondos) |
| `validate`: «un giro se sube a la acera» en un quiebro | La calle subía y volvía (pincho de OSM) | Quitar quiebros de más de ~110° que no son cruce |
| `validate`: «entre nudo y nudo solo quedan 2 m» | Quiebros de OSM demasiado juntos | Adelgazar a ≥8 m dejando siempre los cruces |
| El Palacio salía tumbado en el juego | `ba.export.glb` pasa Blender (Z arriba) a glTF (Y arriba): montábamos (x, altura, z) | Montar en Blender **(x, −z, altura)**; comprobar reimportando los bounds |
| El Palacio no se veía en el render con los bloques | Las cámaras se pusieron en coordenadas del juego y no de Blender | Cámara en coords de Blender (x, −z, altura) |
| Piezas de mobiliario «caen en la calzada» | El offset desde el borde recto no respeta las esquinas redondeadas del juego | Offset con 1,2 m extra de margen y descartar puntos dentro de las cajas `solid` |
| `plane_tree` sin `height` | El campo es obligatorio para ese tipo | Añadir `height = 9.0` |

## 6. Para empezar otra ciudad así

- Reutiliza los programas de `tools/ciudades/guadalajara/`: `genera.py` (bloques + solid), `relieve.py`, `calles.py` (red + aceras + pasos), `gente.py`, `mobiliario.py`.
- Antes de modelar, mide: la planta del Catastro y el láser deciden; la ortofoto solo confirma.
- Un monumento propio se hace con dos programas: uno de geometría (Python, mallas por material) y otro de montaje/exportación en Baku (Psychoscript).
- El comprobador es la verdad: si un carril pisa la acera, casi siempre es que las dos geometrías (calle y acera) no salen de la misma línea.

## 7. Pendiente

- `cargo jugar` y revisión visual del cuadrado (gate del usuario).
- `cargo test --workspace` y `tools/comparar/comparar.py mide` sin ejecutar.
- Bake de texturas del Palacio (`gdl.p4c-bake`).
- Resto de cuadrados de Guadalajara capital y las otras 4 comarcas de la provincia.
- Ficha del mapa publicada en Discord (#mapas) — pendiente del usuario.
