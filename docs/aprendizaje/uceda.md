# Open City Uceda: el casco en cuadrícula (iglesia de Nuestra Señora de la Varga)

Casco de **Uceda** (comarca de La Campiña, provincia de Guadalajara) en una cuadrícula de **6 × 6 = 36 cuadrados**
de 256 × 256 m, hecha con el mismo método que las demás ciudades de la provincia. Hechos los **6 cuadrados con
≥ 5 edificios OSM** (127 edificios OSM): d3_3 (colegio), d3_2 (Ayuntamiento, biblioteca e iglesia), d0_3, d0_2,
d2_2 y d2_3 (Santa María de la Varga).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

6 distritos: **1.023 bloques** de casas (Catastro + láser), **72 nudos**, **42 calles** y 24 manzanas, **624
piezas** de mobiliario del juego, **22 paseos** de gente (118 paseantes) y la **iglesia de Nuestra Señora de la
Varga** como modelo propio (732 triángulos). `ciudades/uceda` 1,86 MB (9 GLB, 1,43 MB). `validate uceda` pasa sin
errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `uceda_d3_2`: 579 partes de 737) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 193×193 de 8 m, `at = [0, 0]`, cota 0 = 765 m s.n.m., **σ 24 celdas (192 m)** | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50; para la torre, el máximo); donde no hay percentil (463 de 579), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; POIs | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia de Nuestra Señora de la Varga: `iglesia_uceda.glb` (732 tri) + `_media` (219) + `_lejos` (42) | CC0 / propio |

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia de Nuestra Señora de la Varga | Modelo propio en Baku desde la nave `0916301VL6201N_part1` (896 m², 18 m) y la torre `_part3` (179 m², 25 m) | Es el monumento de d3_2 |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado con **σ 24** (192 m), cota 0 = 765 m | El casco está en un cerro (676…825 m) |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.4800,40.8340,-3.4450,40.8520, 1,47 MB; 127 edificios), `cuadricula.py`
   con origen UTM 30N (460019, 4522113) → 6 × 6 = 36 cuadrados; 9 con edificios, 6 con ≥ 5. Piloto: `d3_2`.
2. **Dossier**: `npm run dossier -- data/uceda_d3_2.json --fotos 2` (579/737 partes; `osm.json` timeout) y
   `npm run alturas -- ... --mds` (579 partes, 117 con percentiles).
3. **Ciudad**: `ciudades/uceda/city.toml` + `tools/ciudades/uceda/` (`UCE_DIST`, relieve, `genera.py`,
   `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`); los 6 cuadrados con `nuevo_cuadrado.py dX_Y`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/uceda/iglesia_high_geo.json` → `iglesia_high.js` (blend +
   vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_iglesia_uce`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (`PALACIO` con las dos partes + grupo «Iglesia de Nuestra Señora de la Varga» con 5
   cajas `solid` en d3_2), `gente.py`, `mobiliario.py`; `validate uceda`; `informe_paso6.md`.
7. **Revisión**: escala (8 pares), triángulos, materiales, tamaños, sha256 idénticos al repetir los programas;
   `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6.
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- 3 cuadrados con ≤ 4 edificios sueltos: fuera del piloto.
- El **Castillo (restos)** (d1_3) y Santa María de la Varga (d2_3): sin modelar.

## 5. Errores y solución

- **Relieve**: σ 4 daba 73 % / 67 % y σ 12 seguía en 32 % → **σ 24** (192 m), 16,3 % / 13,0 %.
- **Tejado de la nave plano**: la planta del Catastro trae 2 huecos y el tejado inclinado con inset caía a
  `add_cap` → **tejado a cuatro aguas** sobre el rectángulo mínimo.
- **Torre con la altura mediana**: se usaba el p50 (22 m) → para la torre se toma el **máximo** del MDSnE (25 m).
- **Start**: [896, 896] caía dentro de un edificio → [803,4, 934,6] (nudo de calle).
- **Dossier incompleto**: 463 de 579 partes sin percentil del láser → altura por plantas × 3 m.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/uceda/` a la ciudad nueva y cambia nombre, `UCE_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Si una parte es una torre, su altura es el máximo del MDSnE, no el p50.

## 7. Pendiente

- Gate `revision_visual`: ver Uceda en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 3 con edificios sueltos ≤ 4 no están hechos).
- Modelar el castillo (restos) y Santa María de la Varga si se quiere completo.
