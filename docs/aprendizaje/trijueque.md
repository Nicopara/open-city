# Open City Trijueque: el casco en cuadrícula (iglesia sin nombre de OSM, way 875568209)

Casco de **Trijueque** (comarca de La Alcarria, provincia de Guadalajara) en una cuadrícula de **4 × 3 = 12
cuadrados** de 256 × 256 m. Hechos **los 2 cuadrados con ≥ 5 edificios OSM** (99 edificios OSM). El monumento es la
**iglesia de Trijueque** (493 triángulos, torre de 13 m; en OSM no tiene nombre).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

2 distritos: **444 bloques** de casas (Catastro + láser), **54 nudos**, **29 calles** y 12 manzanas, **279 piezas**
de mobiliario del juego, **11 paseos** de gente (66 paseantes) y la iglesia como modelo propio (493 triángulos).
`ciudades/trijueque` 851 KB (5 GLB, 710 KB). `validate trijueque` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `trijueque_d1_1`: 434 partes de 563; iglesia del dossier `trijueque_d2_1`) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 129×97 de 8 m, `at = [0, 0]`, cota 0 = 992 m s.n.m., **σ 24 celdas (192 m)** | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50; para la torre, el máximo 13 m); donde no hay percentil (332 de 434), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; POIs (la iglesia es un `place_of_worship` sin nombre, way 875568209) | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia de Trijueque: `iglesia_trijueque.glb` (493 tri) + `_media` (147) + `_lejos` (28) | CC0 / propio |

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia de Trijueque | Modelo propio en Baku desde `0541102WL0104S_part2` (375 m², 5 m) con torre de 5 × 5 m hasta 13 m en el extremo este | Es el único monumento del casco |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado con **σ 24** (192 m), cota 0 = 992 m | La ventana va de 881 a 1000 m (119 m de desnivel; el valle al sur baja a −74 m sobre la cota 0) |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.0110,40.7680,-2.9800,40.7860, 1,43 MB; 99 edificios), `cuadricula.py`
   con origen UTM 30N (499903, 4514270) → **4 × 3 = 12** cuadrados (ampliada de 3 × 2); 4 con edificios, 2 con ≥ 5.
   Piloto: `d1_1`.
2. **Dossier**: `npm run dossier -- data/trijueque_d1_1.json --fotos 2` (434/563 partes; `osm.json` timeout,
   Commons «cirrussearch-too-busy») y `npm run alturas -- ... --mds` (434 partes, 105 con percentiles).
3. **Ciudad**: `ciudades/trijueque/city.toml` + `tools/ciudades/trijueque/` (`TRI_DIST`, relieve, `genera.py`,
   `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`); los cuadrados con `nuevo_cuadrado.py dX_Y`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/trijueque/iglesia_high_geo.json` → `iglesia_high.js` (blend +
   vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_iglesia_tri`), con el dossier
   `trijueque_d2_1`.
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (`PALACIO` + grupo «Iglesia de Trijueque» con 1 caja `solid` en d2_1), `gente.py`,
   `mobiliario.py`; `validate trijueque`; `informe_paso6.md`.
7. **Revisión**: escala (2 pares), triángulos, materiales, tamaños, sha256 idénticos al repetir los programas;
   `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6.
- Fotos de Wikimedia Commons: «cirrussearch-too-busy», 0 cámaras válidas en el piloto.
- 2 cuadrados con ≤ 4 edificios sueltos (d3_1, d1_2): fuera del piloto.
- La Ermita de la Soledad: sin modelo propio.

## 5. Errores y solución

- **Rejilla**: con 3 × 2 el mapa cortaba casco por el oeste y el norte → **4 × 3** (revisión a ojo OK).
- **Relieve**: σ 4 daba 53,5 % / 46,9 % de pendiente → **σ 24** (192 m), 13,5 % / 8,2 %.
- **Arranque (`start`)**: [384, 384] caía dentro de un edificio → [281,4, 450,7] (nudo de d1_1).
- **Dossier del monumento**: el piloto d1_1 no contiene la iglesia (está en d2_1) → se usó el dossier
  `trijueque_d2_1` que crea `nuevo_cuadrado.py`.
- **Dossier incompleto**: 332 de 434 partes sin percentil del láser → altura por plantas × 3 m.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/trijueque/` a la ciudad nueva y cambia nombre, `TRI_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Si el monumento cae en otro cuadrado, usa el dossier de ese cuadrado (`<ciudad>_<distrito>`).
- Antes de aceptar la rejilla, mírala a ojo: si el casco toca el borde, amplía una columna o fila.

## 7. Pendiente

- Gate `revision_visual`: ver Trijueque en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- **Sin comprobar** el nombre real de la iglesia (OSM no lo trae).
- Completar el resto de cuadrados del término (los 2 con ≤ 4 edificios sueltos no están hechos).
