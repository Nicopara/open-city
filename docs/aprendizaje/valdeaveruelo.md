# Open City Valdeaveruelo: el casco en cuadrícula (iglesia de San Juan)

Casco de **Valdeaveruelo** (comarca de La Campiña, provincia de Guadalajara) en una cuadrícula de **3 × 2 = 6
cuadrados** de 256 × 256 m. Hechos **los 2 cuadrados con ≥ 5 edificios OSM** (78 edificios OSM). El monumento es la
**iglesia de San Juan** (373 triángulos, torre de 16 m).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

2 distritos: **286 bloques** de casas (Catastro + láser), **29 nudos**, **17 calles** y 10 manzanas, **276 piezas**
de mobiliario del juego, **9 paseos** de gente (45 paseantes) y la iglesia como modelo propio (373 triángulos).
`ciudades/valdeaveruelo` 555 KB (5 GLB, 475 KB). `validate valdeaveruelo` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `valdeaveruelo_d1_0`: 333 partes de 378) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 97×65 de 8 m, `at = [0, 0]`, cota 0 = 733 m s.n.m., σ 4 | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50; para la torre, la celda de 16 m al oeste de la planta); donde no hay percentil (269 de 333), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; POIs | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia de San Juan: `iglesia_valdeaveruelo.glb` (373 tri) + `_media` (111) + `_lejos` (21) | CC0 / propio |

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia de San Juan | Modelo propio en Baku desde `3187003VK7938N_part2` (220 m², 9 m) con torre de 5 × 5 m hasta 16 m en el extremo oeste | Es el monumento de d1_0 |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado con σ 4 (32 m), cota 0 = 733 m | La ventana va de 720 a 757 m (37 m de desnivel) |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.3238,40.6310,-3.3096,40.6418, 1,23 MB; 78 edificios), `cuadricula.py` con
   origen UTM 30N (472757, 4498655) → 3 × 2 = 6 cuadrados; 5 con edificios, 2 con ≥ 5. Piloto: `d1_0`.
2. **Dossier**: `npm run dossier -- data/valdeaveruelo_d1_0.json --fotos 2` (333/378 partes; `osm.json` timeout,
   Commons «cirrussearch-too-busy») y `npm run alturas -- ... --mds` (333 partes, 64 con percentiles).
3. **Ciudad**: `ciudades/valdeaveruelo/city.toml` + `tools/ciudades/valdeaveruelo/` (`VDR_DIST`, relieve,
   `genera.py`, `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`); los cuadrados con
   `nuevo_cuadrado.py dX_Y`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/valdeaveruelo/iglesia_high_geo.json` → `iglesia_high.js` y
   `iglesia_lod.js` en Baku (`ba --session gta_iglesia_vdr`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (`PALACIO` + grupo «Iglesia de San Juan» con 1 caja `solid` en d1_0), `gente.py`,
   `mobiliario.py`; `validate valdeaveruelo`; `informe_paso6.md`.
7. **Revisión**: escala (2 pares), triángulos, materiales, tamaños, sha256 idénticos al repetir los programas;
   `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6.
- Fotos de Wikimedia Commons: «cirrussearch-too-busy», 0 cámaras válidas.
- 3 cuadrados con ≤ 4 edificios sueltos: fuera del piloto; `d1_1` (3) tiene la **Ermita Virgen de las Angustias**,
  sin modelo propio.

## 5. Errores y solución

- **Arranque (`start`)**: [384, 128] caía dentro de un edificio → [383,0, 146,0] (nudo de d1_0).
- **Dossier incompleto**: 269 de 333 partes sin percentil del láser → altura por plantas × 3 m.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/valdeaveruelo/` a la ciudad nueva y cambia nombre, `VDR_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Si la torre sale de una sola celda del MDSnE, déjala como «sin comprobar» en el cuaderno.

## 7. Pendiente

- Gate `revision_visual`: ver Valdeaveruelo en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- **Sin comprobar** la torre de 16 m (una celda del MDSnE al oeste de la planta).
- Ermita Virgen de las Angustias (d1_1, 3 edificios): sin modelo propio.
- Completar el resto de cuadrados del término (los 3 con ≤ 4 edificios sueltos no están hechos).
