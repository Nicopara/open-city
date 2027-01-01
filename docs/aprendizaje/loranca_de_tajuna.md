# Open City Loranca de Tajuña: el casco en cuadrícula (iglesia sin nombre de OSM, way 941886171)

Casco de **Loranca de Tajuña** (comarca de La Alcarria, provincia de Guadalajara) en una cuadrícula de **3 × 3 = 9
cuadrados** de 256 × 256 m. Hechos **los 5 cuadrados con ≥ 5 edificios OSM** (144 edificios OSM). El monumento es la
**iglesia de Loranca de Tajuña** (770 triángulos, torre de 19 m; en OSM no tiene nombre).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

5 distritos: **746 bloques** de casas (Catastro + láser), **67 nudos**, **29 calles** y 18 manzanas, **569 piezas**
de mobiliario del juego, **17 paseos** de gente (104 paseantes) y la iglesia como modelo propio (770 triángulos).
`ciudades/loranca_de_tajuna` 1,30 MB (8 GLB, 1,18 MB). `validate loranca_de_tajuna` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `loranca_de_tajuna_d0_1`: 258 partes de 318) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 97×97 de 8 m, `at = [0, 0]`, cota 0 = 675 m s.n.m., **σ 20 celdas (160 m)** | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50; para la torre, el máximo 19 m); donde no hay percentil (210 de 258), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; POIs (la iglesia es un `place_of_worship` sin nombre, way 941886171) | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia de Loranca de Tajuña: `iglesia_loranca_de_tajuna.glb` (770 tri) + `_media` (230) + `_lejos` (46) | CC0 / propio |

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia de Loranca de Tajuña | Modelo propio en Baku desde `0276201VK9707N_part5` (527 m², 10 m) con torre de 5 × 5 m hasta 19 m en el extremo oeste | Es el único monumento del casco |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado con **σ 20** (160 m), cota 0 = 675 m | El pueblo está en un cerro: la ventana va de 660 a 796 m |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.1320,40.4390,-3.1000,40.4570, 741 KB; 144 edificios), `cuadricula.py`
   con origen UTM 30N (489957, 4477754) → 3 × 3 = 9 cuadrados; 6 con edificios, 5 con ≥ 5. Piloto: `d0_1`.
2. **Dossier**: `npm run dossier -- data/loranca_de_tajuna_d0_1.json --fotos 2` (258/318 partes; `osm.json`
   timeout) y `npm run alturas -- ... --mds` (258 partes, 49 con percentiles).
3. **Ciudad**: `ciudades/loranca_de_tajuna/city.toml` + `tools/ciudades/loranca_de_tajuna/` (`LOR_DIST`, relieve,
   `genera.py`, `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`); los cuadrados con
   `nuevo_cuadrado.py dX_Y`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/loranca_de_tajuna/iglesia_high_geo.json` → `iglesia_high.js`
   (blend + vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_iglesia_lor`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (`PALACIO` + grupo «Iglesia de Loranca de Tajuña» con 1 caja `solid` en d0_1), `gente.py`,
   `mobiliario.py`; `validate loranca_de_tajuna`; `informe_paso6.md`.
7. **Revisión**: escala (1 par), triángulos, materiales, tamaños, sha256 idénticos al repetir los programas;
   `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6.
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- 1 cuadrado con 1 edificio suelto (d2_0): fuera del piloto.

## 5. Errores y solución

- **Relieve**: σ 4 daba 39,8 % / 39,1 %; σ 12 daba 18,1 % pero `validate` sacó «la calle de (325.4, 206.0), en
  d1_0, tiene una cuesta del 20 %» → **σ 20** (160 m), 12,5 % / 11,0 %, y regenerados relieve y los dos cuadrados ya
  hechos.
- **Arranque (`start`)**: [128, 384] caía fuera de los distritos ya hechos → [299,6, 420,9] (nudo de d1_1).
- **Tejado de la iglesia**: planta en dos volúmenes; a cuatro aguas dejaba una cuña oscura junto a la torre, inset
  2,5 y 4,0 solapes → **inset 1,2**, queda una pequeña cuña oscura en el valle entre cubiertas.
- **Dossier incompleto**: 210 de 258 partes sin percentil del láser → altura por plantas × 3 m.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/loranca_de_tajuna/` a la ciudad nueva y cambia nombre, `LOR_DIST`, origen (`X0, Y_TOP`) y
  la rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Si `validate` se queja de una cuesta del 20 % en una calle, sube σ (aquí de 12 a 20) y regenera relieve y
  cuadrados.
- Con pueblos en cerro, la base de la iglesia puede quedar 30 m por encima de la cota 0.

## 7. Pendiente

- Gate `revision_visual`: ver Loranca de Tajuña en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- **Sin comprobar** el nombre real de la iglesia (OSM no lo trae).
- Completar el resto de cuadrados del término (el suelto d2_0 no está hecho).
