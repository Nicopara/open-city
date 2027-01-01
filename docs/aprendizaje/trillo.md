# Open City Trillo: el casco en cuadrícula (iglesia de Nuestra Señora de la Asunción)

Casco de **Trillo** (comarca de La Alcarria, provincia de Guadalajara) en una cuadrícula de **4 × 4 = 16 cuadrados**
de 256 × 256 m. Hechos **los 7 cuadrados con ≥ 5 edificios OSM** (75 edificios OSM). El monumento es la **iglesia
de Nuestra Señora de la Asunción** (526 triángulos, torre de 23 m).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

7 distritos: **946 bloques** de casas (Catastro + láser), **113 nudos**, **49 calles** y 18 manzanas, **684 piezas**
de mobiliario del juego, **18 paseos** de gente (124 paseantes) y la iglesia como modelo propio (526 triángulos).
`ciudades/trillo` 1,66 MB (10 GLB, 1,47 MB). `validate trillo` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `trillo_d2_1`: 304 partes de 406) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 129×129 de 8 m, `at = [0, 0]`, cota 0 = 748 m s.n.m., **σ 16 celdas (128 m)** | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50; para la torre, el máximo 23 m); donde no hay percentil (235 de 304), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; POIs | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia de Nuestra Señora de la Asunción: `iglesia_trillo.glb` (526 tri) + `_media` (160) + `_lejos` (35) | CC0 / propio |

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia de Nuestra Señora de la Asunción | Modelo propio en Baku desde `4559306WL3045N_part1` (642 m², 15 m) con torre de 5 × 5 m hasta 23 m en el extremo oeste | Es el monumento de d2_1 |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado con **σ 16** (128 m), cota 0 = 748 m | La ventana va de 720 a 825 m (105 m de desnivel) |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -2.5990,40.6969,-2.5870,40.7059, 870 KB; 73 edificios), `cuadricula.py` con
   origen UTM 30N (533894, 4506087) → 4 × 4 = 16 cuadrados; 10 con edificios, 7 con ≥ 5. Piloto: `d2_1`.
2. **Dossier**: `npm run dossier -- data/trillo_d2_1.json --fotos 2` (304/406 partes; `osm.json` timeout, Commons
   «cirrussearch-too-busy») y `npm run alturas -- ... --mds` (304 partes, 82 con percentiles).
3. **Ciudad**: `ciudades/trillo/city.toml` + `tools/ciudades/trillo/` (`TRILLO_DIST`, relieve, `genera.py`,
   `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`); los cuadrados con `nuevo_cuadrado.py dX_Y`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/trillo/iglesia_high_geo.json` → `iglesia_high.js` y
   `iglesia_lod.js` en Baku (`ba --session gta_iglesia_trl`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (`PALACIO` + grupo «Iglesia de Nuestra Señora de la Asunción» con 1 caja `solid` en
   d2_1), `gente.py`, `mobiliario.py`; `validate trillo`; `informe_paso6.md`.
7. **Revisión**: escala (5 pares), triángulos, materiales, tamaños, sha256 idénticos al repetir los programas;
   `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6.
- Fotos de Wikimedia Commons: «cirrussearch-too-busy», 0 cámaras válidas.
- 3 cuadrados con ≤ 4 edificios sueltos: fuera del piloto; `d0_1` (4) tiene las dos ermitas (San Roque y de la
  Soledad), sin modelo propio.

## 5. Errores y solución

- **Relieve**: σ 4 daba 35,1 % / 47,6 % → **σ 16** (128 m), 13,1 % / 18,8 %.
- **Tejado de la iglesia**: con tejado que sigue el contorno (inset 1,2 y 2,5) salían picos, solapes y un hueco
  triangular junto a la torre; con a cuatro aguas una cuña oscura → **se añadió `add_gable_roof`** (dos faldones
  sobre el rectángulo mínimo girado + dos hastiales de piedra) y el tejado sale limpio.
- **Dossier incompleto**: 235 de 304 partes sin percentil del láser → altura por plantas × 3 m.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/trillo/` a la ciudad nueva y cambia nombre, `TRILLO_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Si el tejado que sigue el contorno deja picos (planta con entrantes), prueba `add_gable_roof` antes que a cuatro
  aguas: en Trillo salió limpio.

## 7. Pendiente

- Gate `revision_visual`: ver Trillo en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Ermitas de San Roque y de la Soledad (d0_1, 4 edificios): sin modelo propio, fuera del casco.
- Completar el resto de cuadrados del término (los 3 con ≤ 4 edificios sueltos no están hechos).
