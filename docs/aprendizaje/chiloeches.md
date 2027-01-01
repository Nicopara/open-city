# Open City Chiloeches: el casco en cuadrícula (ermita de San José)

Casco de **Chiloeches** (comarca de La Campiña, provincia de Guadalajara) en una cuadrícula de **8 × 5 = 40
cuadrados** de 256 × 256 m, hecha con el mismo método que las demás ciudades de la provincia. Hechos los **9
cuadrados con ≥ 5 edificios OSM** (297 edificios OSM): d4_2 (Ayuntamiento, ermitas y Plaza Mayor), d3_2, d3_3,
d4_3, d2_3, d4_1, d5_1, d5_2 y d1_3.

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

9 distritos: **1.402 bloques** de casas (Catastro + láser), **169 nudos**, **79 calles** y 41 manzanas,
**1.047 piezas** de mobiliario del juego, **37 paseos** de gente (215 paseantes) y la **ermita de San José** como
modelo propio (126 triángulos). `ciudades/chiloeches` 2,61 MB (12 GLB, 2,08 MB). `validate chiloeches` pasa sin
errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `chiloeches_d4_2`: 679 partes de 802) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 257×161 de 8 m, `at = [0, 0]`, cota 0 = 836 m s.n.m., **σ 32 celdas (256 m)** | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil (552 de 679), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; POIs de las ermitas | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Ermita de San José: `ermita_sanjose.glb` (126 tri) + `_media` (37) + `_lejos` (6) | CC0 / propio |

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Ermita de San José | Modelo propio en Baku desde la parte `6416022VK8961N_part1` (119 m², 8 m): nave rectangular con tejado a dos aguas | Es el monumento de d4_2 |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado con **σ 32** (256 m), cota 0 = 836 m | El pueblo está en un cerro (745…933 m) |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.1750,40.5660,-3.1480,40.5810, 1,73 MB; 297 edificios), `cuadricula.py`
   con origen UTM 30N (485197, 4492046) → 8 × 5 = 40 cuadrados; 18 con edificios, 9 con ≥ 5. Piloto: `d4_2`.
2. **Dossier**: `npm run dossier -- data/chiloeches_d4_2.json --fotos 2` (679/802 partes; `osm.json` timeout) y
   `npm run alturas -- ... --mds` (679 partes, 126 con percentiles).
3. **Ciudad**: `ciudades/chiloeches/city.toml` + `tools/ciudades/chiloeches/` (`CHI_DIST`, relieve, `genera.py`,
   `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`); los 9 cuadrados con `nuevo_cuadrado.py dX_Y`.
4. **Monumento**: `ermita_geometria.py` → `trabajo/chiloeches/ermita_high_geo.json` → `ermita_high.js` (blend +
   vista) y `ermita_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_ermita_chi`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (`PALACIO` + grupo «Ermita de San José» con 1 caja `solid` en d4_2), `gente.py`,
   `mobiliario.py`; `validate chiloeches`; `informe_paso6.md`.
7. **Revisión**: escala (6 pares), triángulos, materiales, tamaños, sha256 idénticos al repetir los programas;
   `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6.
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- 9 cuadrados con ≤ 4 edificios sueltos: fuera del piloto.
- La **Ermita de la Soledad** (d4_2, 162 m²): queda sin modelar.

## 5. Errores y solución

- **Relieve**: con σ 6 la pendiente daba 44 % / 52 % y con σ 20 seguía en 21,7 % → **σ 32** (256 m), 12,8 % / 18,0 %.
- **Ermita con la planta real**: el tejado salía deformado → se modeló con el **rectángulo mínimo girado**.
- **"Pinchos" sobre el tejado**: las ventanas de la 2.ª fila (8,1 m) quedaban por encima del alero de 8 m → una
  sola fila de ventanas (2,1 m).
- **Sin torre ni espadaña**: el MDSnE da 9,0 m de máximo en toda la planta.
- **Dossier incompleto**: 552 de 679 partes sin percentil del láser → altura por plantas × 3 m.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/chiloeches/` a la ciudad nueva y cambia nombre, `CHI_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Si el pueblo está en un cerro, sube σ hasta que la pendiente baje del 20 %.

## 7. Pendiente

- Gate `revision_visual`: ver Chiloeches en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 9 con edificios sueltos ≤ 4 no están hechos).
- Modelar la Ermita de la Soledad si se quiere completo.
