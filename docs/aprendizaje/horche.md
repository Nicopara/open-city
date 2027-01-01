# Open City Horche: el casco en cuadrícula (iglesia de Nuestra Señora de la Asunción)

Casco de **Horche** (comarca de La Campiña, provincia de Guadalajara) en una cuadrícula de **9 × 7 = 63
cuadrados** de 256 × 256 m. Hechos **17 de los 18 cuadrados con ≥ 5 edificios OSM** (599 edificios OSM); falta
`d3_3`, bloqueado (ver errores). El monumento es la **iglesia de Nuestra Señora de la Asunción** (986 triángulos).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

17 distritos: **3.240 bloques** de casas (Catastro + láser), **254 nudos**, **133 calles** y 68 manzanas, **2.131
piezas** de mobiliario del juego, **60 paseos** de gente (353 paseantes) y la iglesia como modelo propio (986
triángulos). `ciudades/horche` 5,52 MB (20 GLB, 4,53 MB). `validate horche` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `horche_d3_3`: 826 partes de 1.036) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 289×225 de 8 m, `at = [0, 0]`, cota 0 = 897 m s.n.m., **σ 40 celdas (320 m)** | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50; para la torre, el máximo); donde no hay percentil (681 de 826), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; POIs | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia de Nuestra Señora de la Asunción: `iglesia_horche.glb` (986 tri) + `_media` (295) + `_lejos` (58) | CC0 / propio |

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia de Nuestra Señora de la Asunción | Modelo propio en Baku desde la parte `5008703VK9950N_part2` (1.110 m², 11 m) con torre de 5 × 5 m hasta 28 m en la esquina NO | Es el monumento de d5_3 |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado con **σ 40** (320 m), cota 0 = 897 m | La ventana va de 715 a 936 m (221 m de desnivel) |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.0800,40.5560,-3.0500,40.5750, 2,20 MB; 599 edificios), `cuadricula.py`
   con origen UTM 30N (493565, 4491472) → 9 × 7 = 63 cuadrados; 30 con edificios, 18 con ≥ 5. Piloto: `d3_3`.
2. **Dossier**: `npm run dossier -- data/horche_d3_3.json --fotos 2` (826/1.036 partes; `osm.json` timeout) y
   `npm run alturas -- ... --mds` (826 partes, 147 con percentiles).
3. **Ciudad**: `ciudades/horche/city.toml` + `tools/ciudades/horche/` (`HOR_DIST`, relieve, `genera.py`,
   `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`); los cuadrados con `nuevo_cuadrado.py dX_Y`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/horche/iglesia_high_geo.json` → `iglesia_high.js` (blend +
   vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_iglesia_hor`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (`PALACIO` + grupo «Iglesia de Nuestra Señora de la Asunción» con 1 caja `solid` en
   d5_3), `gente.py`, `mobiliario.py`; `validate horche`; `informe_paso6.md`.
7. **Revisión**: escala (16 pares), triángulos, materiales, tamaños, sha256 idénticos al repetir los programas;
   `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6.
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- 12 cuadrados con ≤ 4 edificios sueltos: fuera del piloto.
- Las ermitas de San Sebastián, San Roque y San Isidro y la Plaza de Toros: sin modelar.

## 5. Errores y solución

- **`d3_3` bloqueado**: `validate` da «un giro se sube a la acera en (820.6, 961.8)», un punto dentro de la
  Manzana 3 y sin ninguna calle a menos de 30 m (ni en OSM ni en `streets/d3_3.toml`). El buffer de acera 1,4 →
  1,6/1,8/2,2 no lo arregla y con 1,8+ rompe paseos. El distrito se quitó de `city.toml` y se borraron sus
  ficheros; queda pendiente de averiguar de dónde sale ese carril.
- **Relieve**: σ 4 daba 40 % / 46 % y σ 28 seguía en 20,3 % → **σ 40** (320 m), 17,1 % / 3,5 %.
- **Tejado de la iglesia**: a cuatro aguas sobre el rectángulo mínimo salía una cuña negra (la planta es muy
  irregular: 1.110 m² en una caja de 2.493 m²) → **tejado que sigue el contorno** (inset 1,2 m, subida 2,2 m).
- **Dossier incompleto**: 681 de 826 partes sin percentil del láser → altura por plantas × 3 m.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/horche/` a la ciudad nueva y cambia nombre, `HOR_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Si la planta de la iglesia es irregular, el tejado tiene que seguir el contorno (no el rectángulo mínimo).

## 7. Pendiente

- Gate `revision_visual`: ver Horche en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- **Desbloquear `d3_3`** (el piloto): averiguar de dónde sale el carril que sube a la acera en (820.6, 961.8).
- Completar el resto de cuadrados del término (los 12 con edificios sueltos ≤ 4 no están hechos).
