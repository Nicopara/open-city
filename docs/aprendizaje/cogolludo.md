# Open City Cogolludo: el casco en cuadrícula (palacio ducal)

Casco de **Cogolludo** (comarca de la Sierra Norte, provincia de Guadalajara) en una cuadrícula de
**5 × 4 = 20 cuadrados** de 256 × 256 m, hecha con el mismo método que Guadalajara, Sigüenza, Brihuega,
Pastrana, Molina de Aragón, Cifuentes y Sacedón. Hechos los **10 cuadrados con ≥ 5 edificios** (630 edificios OSM).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

10 distritos (`d0_0`, `d0_1`, `d0_2`, `d1_0`, `d1_1`, `d1_2`, `d2_0`, `d2_1`, `d2_2`, `d4_1`): **1.285 bloques**
de casas (Catastro + láser), **123 nudos** y **70 calles** con 35 manzanas, pasos de peatones, **1.150 piezas**
de mobiliario del juego, **33 paseos** de gente (188 paseantes) y el **palacio ducal** como modelo propio
(504 triángulos). `ciudades/cogolludo` 2,50 MB. `validate cogolludo` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossiers `cogolludo_<dist>`, radio 190 m; piloto `cogolludo_d1_1`: 545 partes completas de 730) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 2 m | Relieve del suelo: `relief.toml`, rejilla 321×257 de 4 m, `at = [0, 0]`, cota 0 = 851 m s.n.m., σ 24 celdas (96 m) | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil (408 de 545 en el piloto), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Solo referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Palacio Ducal: `palacio_cogolludo.glb` (504 tri) + `_media` (150) + `_lejos` (29); `.blend` high en `trabajo/cogolludo/palacio/` | CC0 / propio |

La ciudad se publica como **ODbL-1.0** porque usa OpenStreetMap.

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Palacio Ducal de Cogolludo | Modelo propio en Baku desde la parcela `2731101VL9323S`: ala principal (346 m², 14 m) y cuerpo con patio (635 m² con hueco, 7 m) | Es el edificio más reconocible del casco |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada (buffer 1,1 m) | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 2 m suavizado (σ 24 celdas de 4 m = 96 m), cota 0 = 851 m | Con σ 8 salía una cuesta del 26 % en d1_0 |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego (árboles, farolas, bancos, papeleras) | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.0980,40.9400,-3.0790,40.9540), `cuadricula.py` con origen UTM 30N
   (492155, 4533216) → 5 × 4 = 20 cuadrados; 14 con edificios (630), 10 con ≥ 5. Piloto: `d1_1` (palacio).
2. **Dossier**: `npm run dossier -- data/cogolludo_d1_1.json --fotos 2` (545/730 partes; `osm.json` timeout y
   `commons.json` `cirrussearch-too-busy-error`) y `npm run alturas -- data/dossiers/cogolludo_d1_1 --mds`
   (545 partes, 135 con percentiles). `fuentes.md`.
3. **Ciudad**: `ciudades/cogolludo/city.toml` + `tools/ciudades/cogolludo/` (`distrito.py` con `COG_DIST`,
   `relieve_ciudad.py`, `genera.py`, `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`).
   Los 10 cuadrados con `haz_cuadrados.py cogolludo 10`.
4. **Monumento**: `palacio_geometria.py` → `trabajo/cogolludo/palacio_high_geo.json` → `palacio_high.js`
   (blend + vistas) y `palacio_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_palacio`).
   Ala con tejado a dos aguas y ventanas; cuerpo del patio con tejado en anillo alrededor del hueco.
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (grupo «Palacio Ducal de Cogolludo» con 5 cajas `solid`), `gente.py`,
   `mobiliario.py`; `validate cogolludo`; `informe_paso6.md`.
7. **Revisión**: escala (5 pares de POIs), triángulos, materiales, tamaños, sha256 idénticos al repetir los
   programas; `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6
  (`osm_<dist>.xml`).
- Fotos de Wikimedia Commons: la API respondió `cirrussearch-too-busy-error` (0 fotos).
- Otros edificios singulares del término (castillo, iglesia de San Pedro, Pozo de Nieve): son bloques de relleno
  en este piloto; solo el palacio ducal tiene modelo propio.

## 5. Errores y solución

- **Cuesta del 26 % en d1_0**: con σ 8 el relieve dejaba calles demasiado empinadas; se subió a σ 24 (96 m) y
  la pendiente máxima bajó a 16,4 % / 16,6 %.
- **Altura del cuerpo del patio**: el MDSnE mide el suelo del patio (p50 0,0 · máx 3,0) y la parte tiene 1
  planta catastral; se tomó 7,0 m (2 plantas × 3,5 m) → **sin comprobar** con el láser.
- **`node = []` en d4_1**: un cuadrado sin calles rompía `validate` («missing field `node`»); `calles.py` de
  cogolludo, cifuentes y sacedon escriben ahora `node = []` / `street = []` / `block = []` si no hay nada.
- **Vista pequeña**: el render por defecto salía a 320×180 y no se distinguían los tejados; se hizo un render
  grande (1280×720) con `ba render.frame --json '{"width":1280,"height":720,"view":{...}}'`.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/cogolludo/` a la ciudad nueva y cambia nombre, `COG_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- σ del relieve: empieza por 8 celdas (32 m) y súbelo si `validate` saca cuestas > 20 % en las calles
  (Cogolludo necesitó 24).
- Para un monumento: parcela catastral → `*_geometria.py` → `*_high.js` / `*_lod.js` en Baku → `PALACIO` y
  grupo en `genera.py` → `comprueba_glb.js`.

## 7. Pendiente

- Gate `revision_visual`: ver Cogolludo en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 10 sin edificios son campo).
