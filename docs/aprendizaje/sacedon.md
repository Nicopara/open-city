# Open City Sacedón: el casco en cuadrícula (iglesia de la Asunción)

Casco de **Sacedón** (comarca de la Alcarria Baja, provincia de Guadalajara) en una cuadrícula de
**5 × 6 = 30 cuadrados** de 256 × 256 m, hecha con el mismo método que Guadalajara, Sigüenza, Brihuega,
Pastrana, Molina de Aragón y Cifuentes. Hechos los **10 cuadrados con ≥ 5 edificios** (434 edificios OSM).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

10 distritos (`d0_1`, `d0_2`, `d1_1`, `d1_2`, `d1_3`, `d2_1`, `d2_2`, `d2_4`, `d3_2`, `d3_3`): **1.962 bloques**
de casas (Catastro + láser), **69 nudos** y **36 calles** con 22 manzanas, pasos de peatones, **856 piezas**
de mobiliario del juego, **19 paseos** de gente (150 paseantes) y la **iglesia de la Asunción** como modelo
propio (810 triángulos). `ciudades/sacedon` 4,71 MB. `validate sacedon` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossiers `sacedon_<dist>`, radio 190 m; piloto `sacedon_d1_1`: 585 partes completas de 719) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 2 m | Relieve del suelo: `relief.toml`, rejilla 321×385 de 4 m, `at = [0, 0]`, cota 0 = 739 m s.n.m., σ 8 celdas (32 m) | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil (447 de 585 en el piloto), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Solo referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia de la Asunción: `iglesia_sacedon.glb` (810 tri) + `_media` (242) + `_lejos` (47); `.blend` high en `trabajo/sacedon/iglesia/` | CC0 / propio |

La ciudad se publica como **ODbL-1.0** porque usa OpenStreetMap.

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia de la Asunción | Modelo propio en Baku desde 1 parte catastral (`2875101WK2827N_part2`, 962 m²) y el MDSnE | Es el edificio más reconocible del casco |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada (buffer 1,1 m) | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 2 m suavizado (σ 8 celdas de 4 m = 32 m), cota 0 = 739 m | Las cuestas se deciden antes de apoyar los edificios |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego (árboles, farolas, bancos, papeleras) | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -2.7420,40.4740,-2.7230,40.4890), `cuadricula.py` con origen UTM 30N
   (522193, 4481717) → 5 × 6 = 30 cuadrados; 18 con edificios (434), 10 con ≥ 5. Piloto: `d1_1` (iglesia).
2. **Dossier**: `npm run dossier -- data/sacedon_d1_1.json --fotos 2` (585/719 partes; `osm.json` timeout) y
   `npm run alturas -- data/dossiers/sacedon_d1_1 --mds` (585 partes, 140 con percentiles). `fuentes.md`.
3. **Ciudad**: `ciudades/sacedon/city.toml` + `tools/ciudades/sacedon/` (`distrito.py` con `SAC_DIST`,
   `relieve_ciudad.py`, `genera.py`, `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`).
   Los 10 cuadrados con `haz_cuadrados.py sacedon 10`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/sacedon/iglesia_high_geo.json` → `iglesia_high.js`
   (blend + vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_iglesia`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (grupo «Iglesia de la Asunción» con 1 caja `solid`), `gente.py`, `mobiliario.py`;
   `cargo comprobar sacedon`; `informe_paso6.md`.
7. **Revisión**: escala (5 pares de POIs), triángulos, materiales, tamaños, sha256 idénticos al repetir los
   programas; `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6
  (`osm_<dist>.xml`).
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- El edificio `2778014WK2827N_part1` (382 m², 8 m) como iglesia: está a 220 m al norte; la iglesia es
  `2875101WK2827N_part2` (962 m², 18 m, torre de 36 m al oeste).

## 5. Errores y solución

- **Parte equivocada de la iglesia**: la conversión de coordenadas del dossier (locales respecto al centro)
  estaba mal aplicada y dio la parte `2778014WK2827N_part1`. Se detectó comparando con el GML (UTM) y con el
  MDSnE (celdas de 25–36 m en x 447,2…454,7 · z 495,7…505,6) → se rehízo con `2875101WK2827N_part2`.
- **Tejado con hueco**: `add_cornice` tapaba la nave con una tapa plana que `earcut` no triangulaba bien; se
  cambió por una cornisa en banda y un tejado a dos aguas (`add_slope_roof`, inset 2,2 m, rise 2,6 m).
- **`node = []`**: un cuadrado sin calles rompía `validate` («missing field `node`»); `calles.py` de sacedon,
  cifuentes y cogolludo escriben ahora `node = []` / `street = []` / `block = []` si no hay nada.
- **`start` fuera de distrito**: el `[start]` inicial caía en `d1_1` antes de generarlo; se movió al nudo de
  `d1_2` [458.3, 550.1].

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/sacedon/` a la ciudad nueva y cambia nombre, `SAC_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- σ del relieve: empieza por 8 celdas (32 m) y súbelo si `validate` saca cuestas > 20 % en las calles.
- Si un cuadrado no tiene calles, `calles.py` ya escribe los arrays vacíos.

## 7. Pendiente

- Gate `revision_visual`: ver Sacedón en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 20 sin edificios son campo).
