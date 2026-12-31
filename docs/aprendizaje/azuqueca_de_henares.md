# Open City Azuqueca de Henares: el casco en cuadrícula (iglesia de Santa Cruz)

Casco de **Azuqueca de Henares** (comarca de La Campiña, provincia de Guadalajara) en una cuadrícula de
**13 × 9 = 117 cuadrados** de 256 × 256 m, hecha con el mismo método que Guadalajara, Sigüenza, Brihuega,
Pastrana, Molina de Aragón, Cifuentes, Sacedón, Cogolludo, Atienza y Checa. Hechos los **48 cuadrados con
≥ 5 edificios** (1.541 edificios OSM).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

48 distritos: **7.951 bloques** de casas (Catastro + láser), **604 nudos** y **434 calles** con 217 manzanas,
pasos de peatones, **5.719 piezas** de mobiliario del juego, **187 paseos** de gente (1.059 paseantes) y la
**iglesia de Santa Cruz** como modelo propio (567 triángulos). `ciudades/azuqueca_de_henares` 14,4 MB (51 GLB,
12,4 MB). `validate azuqueca_de_henares` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossiers `azuqueca_de_henares_<dist>`, radio 190 m; piloto `d3_4`: 371 partes completas de 678) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 417×289 de 8 m, `at = [0, 0]`, cota 0 = 619 m s.n.m., σ 4 celdas (32 m) | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil, plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Solo referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia de Santa Cruz: `iglesia_azuqueca.glb` (567 tri) + `_media` (169) + `_lejos` (33); `.blend` high en `trabajo/azuqueca_de_henares/iglesia/` | CC0 / propio |

La ciudad se publica como **ODbL-1.0** porque usa OpenStreetMap.

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia de Santa Cruz | Modelo propio en Baku desde 1 parte catastral (`7507002VK7970N_part4`, 741 m², 8 m) + torre de 13 m | Es la iglesia del piloto `d3_4` |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada (buffer 1,4 m) | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado (σ 4 celdas de 8 m = 32 m), cota 0 = 619 m | El término es llano (604–649 m) |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego (árboles, farolas, bancos, papeleras) | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: 4 teselas OSM (lon -3.2820..-3.2420, lat 40.5560..40.5840), `cuadricula.py` con origen UTM 30N
   (476356, 4491576) → 13 × 9 = 117 cuadrados; 72 con edificios (1.541), 48 con ≥ 5. Piloto: `d3_4` (ayuntamiento).
2. **Dossier**: `npm run dossier -- data/azuqueca_de_henares_d3_4.json --fotos 2` y `npm run alturas ... --mds`.
   `fuentes.md`.
3. **Ciudad**: `ciudades/azuqueca_de_henares/city.toml` + `tools/ciudades/azuqueca_de_henares/` (`distrito.py`
   con `AZQ_DIST`, `relieve_ciudad.py`, `genera.py`, `calles.py`, `gente.py`, `mobiliario.py`,
   `nuevo_cuadrado.py`). Los 48 cuadrados con `haz_cuadrados.py azuqueca_de_henares 48`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/azuqueca_de_henares/iglesia_high_geo.json` →
   `iglesia_high.js` (blend + vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku
   (`ba --session gta_iglesia_azq`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (grupo «Iglesia de Santa Cruz» con 1 caja `solid` en d3_4), `gente.py`,
   `mobiliario.py`; `validate azuqueca_de_henares`; `informe_paso6.md`.
7. **Revisión**: escala (5 pares de POIs), triángulos, materiales, tamaños, sha256 idénticos al repetir los
   programas; `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6
  (`osm_<dist>.xml`).
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- El castillo de Alvarfáñez: no hay huella en Catastro ni en OSM. La iglesia de San Miguel está en `d5_2`
  (235 m², 10 m), fuera del piloto.

## 5. Errores y solución

- **Giro sobre la acera en d4_5** (`un giro se sube a la acera en (1179.5, 1313.2)`): el `calles.py` de
  Azuqueca no tenía el retranqueo de Guadalajara → se añadió `calzada.buffer(1.4)` (con 1,1 daba 0,67 m del
  bordillo, mínimo 0,7) y el troceo de manzanas con hueco (partir por una recta que cruza el hueco); se
  regeneraron los 48 distritos.
- **Start dentro de un edificio**: [1152, 896] caía dentro de una casa → movido al nudo n8 de `d4_3`
  [1160.9, 927.0].
- **Rejilla de 8 m**: con 13 × 9 cuadrados (3.328 × 2.304 m) la rejilla de 4 m no cabe en un TOML; se usó 8 m
  (417 × 289, 822 KB).

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/azuqueca_de_henares/` a la ciudad nueva y cambia nombre, `AZQ_DIST`, origen
  (`X0, Y_TOP`) y la rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Para más de ~30 cuadrados usa rejilla de 8 m (como Guadalajara y Azuqueca).
- σ del relieve: empieza por 4–8 celdas y súbelo si `validate` saca cuestas > 20 % en las calles.

## 7. Pendiente

- Gate `revision_visual`: ver Azuqueca en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 69 sin edificios son campo o polígono industrial).
- Si se quiere, modelar la iglesia de San Miguel (`d5_2`) como segundo monumento.
