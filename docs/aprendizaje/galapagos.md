# Open City Galápagos: el casco en cuadrícula (iglesia de la Cátedra de San Pedro en Antioquía)

Casco de **Galápagos** (comarca de La Campiña, provincia de Guadalajara) en una cuadrícula de **4 × 5 = 20
cuadrados** de 256 × 256 m. Hechos **los 6 cuadrados con edificios OSM** (21 edificios en total, pueblo disperso;
ninguno llega a 5). El monumento es la **iglesia de la Cátedra de San Pedro en Antioquía** (526 triángulos, torre
de 18 m).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

6 distritos: **939 bloques** de casas (Catastro + láser), **91 nudos**, **57 calles** y 34 manzanas, **724 piezas**
de mobiliario del juego, **28 paseos** de gente (139 paseantes) y la iglesia como modelo propio (526 triángulos).
`ciudades/galapagos` 1,54 MB (9 GLB, 1,32 MB). `validate galapagos` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `galapagos_d2_2`: 132 partes de 215) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 129×161 de 8 m, `at = [0, 0]`, cota 0 = 738 m s.n.m., **σ 8 celdas (64 m)** | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50; para la torre, el máximo 18 m); donde no hay percentil (76 de 132), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; POIs | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia de la Cátedra de San Pedro en Antioquía: `iglesia_galapagos.glb` (526 tri) + `_media` (157) + `_lejos` (30) | CC0 / propio |

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia de la Cátedra de San Pedro en Antioquía | Modelo propio en Baku desde `1653201VL7015S_part1` (522 m², 9 m) con torre de 5 × 5 m hasta 18 m en la esquina NO | Es el monumento de d2_2 |
| Palacio de los Condes de Moriana | Bloque de relleno (no tiene modelo propio) | Solo se hizo la iglesia en el paso 4 |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado con **σ 8** (64 m), cota 0 = 738 m | La ventana va de 723 a 767 m (44 m de desnivel) |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.3520,40.6880,-3.3240,40.7050, 502 KB; 21 edificios), `cuadricula.py`
   con origen UTM 30N (470957, 4505679) → 4 × 5 = 20 cuadrados; 6 con edificios. Piloto: `d2_2`.
2. **Dossier**: `npm run dossier -- data/galapagos_d2_2.json --fotos 2` (132/215 partes; `osm.json` timeout) y
   `npm run alturas -- ... --mds` (132 partes, 57 con percentiles).
3. **Ciudad**: `ciudades/galapagos/city.toml` + `tools/ciudades/galapagos/` (`GAL_DIST`, relieve, `genera.py`,
   `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`); los cuadrados con `nuevo_cuadrado.py dX_Y`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/galapagos/iglesia_high_geo.json` → `iglesia_high.js` (blend +
   vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_iglesia_gal`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (`PALACIO` + grupo «Iglesia de la Cátedra de San Pedro en Antioquía» con 1 caja `solid`
   en d2_2), `gente.py`, `mobiliario.py`; `validate galapagos`; `informe_paso6.md`.
7. **Revisión**: escala (10 pares), triángulos, materiales, tamaños, sha256 idénticos al repetir los programas;
   `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6.
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- 14 cuadrados sin edificios (pueblo disperso).
- El Palacio de los Condes de Moriana sin modelo propio.

## 5. Errores y solución

- **Relieve**: σ 4 daba 22,2 % / 14,6 % de pendiente → **σ 8** (64 m), 15,1 % / 8,3 %.
- **Tejado de la iglesia**: con tejado que sigue el contorno salían bordes dentados por el ábside curvo de 40
  vértices → **tejado a cuatro aguas** sobre el rectángulo mínimo.
- **Arranque (`start`)**: [640, 1152] caía en un cuadrado sin distrito → [640, 640] en d2_2.
- **Dossier incompleto**: 76 de 132 partes sin percentil del láser → altura por plantas × 3 m.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/galapagos/` a la ciudad nueva y cambia nombre, `GAL_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Con plantas curvas (ábsides), mejor tejado a cuatro aguas que tejado que sigue el contorno.

## 7. Pendiente

- Gate `revision_visual`: ver Galápagos en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Modelar el Palacio de los Condes de Moriana (d1_2) si se quiere monumento doble.
