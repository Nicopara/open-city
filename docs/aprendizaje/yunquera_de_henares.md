# Open City Yunquera de Henares: el casco en cuadrícula (iglesia parroquial de San Pedro)

Casco de **Yunquera de Henares** (comarca de La Campiña, provincia de Guadalajara) en una cuadrícula de
**10 × 9 = 90 cuadrados** de 256 × 256 m, hecha con el mismo método que las demás ciudades de la provincia.
Hechos los **7 cuadrados con ≥ 5 edificios OSM** (187 edificios OSM): d3_5, d3_4 (iglesia), d2_6, d2_5, d4_5,
d2_4 (Ayuntamiento) y d3_6.

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

7 distritos: **2.231 bloques** de casas (Catastro + láser), **162 nudos**, **119 calles** y 53 manzanas,
**826 piezas** de mobiliario del juego, **46 paseos** de gente (220 paseantes) y la **iglesia parroquial de San
Pedro** como modelo propio (655 triángulos). `ciudades/yunquera_de_henares` 4,12 MB (10 GLB, 3,18 MB).
`validate yunquera_de_henares` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `yunquera_de_henares_d2_4`: 544 partes de 680) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 321×289 de 8 m, `at = [0, 0]`, cota 0 = 687 m s.n.m., σ 4 celdas (32 m) | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil (426 de 544), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; POI de la iglesia | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia parroquial de San Pedro: `iglesia_yunquera_de_henares.glb` (655 tri) + `_media` (196) + `_lejos` (38) | CC0 / propio |

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia parroquial de San Pedro | Modelo propio en Baku desde la parte `6117001VL8161N_part1` (872 m², 13 m) + torre de 4,5 × 4,5 m hasta 34 m con chapitel | Es el monumento de d3_4 |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado (σ 4 celdas de 8 m = 32 m), cota 0 = 687 m | El término va de 658 a 710 m, suave |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.1850,40.7420,-3.1450,40.7660, 1,47 MB; 187 edificios), `cuadricula.py`
   con origen UTM 30N (485169, 4512749) → 10 × 9 = 90 cuadrados; 17 con edificios, 7 con ≥ 5. Piloto: `d2_4`.
2. **Dossier**: `npm run dossier -- data/yunquera_de_henares_d2_4.json --fotos 2` (544/680 partes; `osm.json`
   timeout) y `npm run alturas -- ... --mds` (544 partes, 118 con percentiles).
3. **Ciudad**: `ciudades/yunquera_de_henares/city.toml` + `tools/ciudades/yunquera_de_henares/` (`YUN_DIST`,
   relieve, `genera.py`, `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`); los 7 cuadrados con
   `nuevo_cuadrado.py dX_Y`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/yunquera_de_henares/iglesia_high_geo.json` →
   `iglesia_high.js` (blend + vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku (`gta_iglesia_yun`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (`PALACIO` + grupo «Iglesia parroquial de San Pedro» con 1 caja `solid` en d3_4),
   `gente.py`, `mobiliario.py`; `validate yunquera_de_henares`; `informe_paso6.md`.
7. **Revisión**: escala (8 pares), triángulos, materiales, tamaños, sha256 idénticos al repetir los programas;
   `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6.
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- 10 cuadrados con ≤ 4 edificios sueltos: fuera del piloto.

## 5. Errores y solución

- **La torre salía cortada en la vista**: con 34 m + chapitel no cabía en el encuadre → cámara a
  [940, −1340, 80] mirando a [855, −1260, 22].
- **`palace_boxes` duplicada** en `genera.py` (copia de pioz) → se quitó la primera definición.
- **Start**: [640, 1152] caía fuera de los distritos existentes y [896, 1408] dentro de un edificio →
  [893,0, 1450,7] (nudo de la calle).
- **Dossier incompleto**: 426 de 544 partes sin percentil del láser → altura por plantas × 3 m.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/yunquera_de_henares/` a la ciudad nueva y cambia nombre, `YUN_DIST`, origen
  (`X0, Y_TOP`) y la rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Busca la celda más alta del MDSnE dentro de la planta para saber dónde va la torre.

## 7. Pendiente

- Gate `revision_visual`: ver Yunquera de Henares en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 10 con edificios sueltos ≤ 4 no están hechos).
