# Open City Checa: el casco en cuadrícula (iglesia)

Casco de **Checa** (comarca de Molina y Alto Tajo, provincia de Guadalajara) en una cuadrícula de
**6 × 6 = 36 cuadrados** de 256 × 256 m, hecha con el mismo método que Guadalajara, Sigüenza, Brihuega,
Pastrana, Molina de Aragón, Cifuentes, Sacedón, Cogolludo y Atienza. Hechos los **7 cuadrados con ≥ 5 edificios**
(434 edificios OSM).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

7 distritos (`d2_2`, `d2_3`, `d3_0`, `d3_1`, `d3_2`, `d3_3`, `d4_2`): **861 bloques** de casas (Catastro + láser),
**99 nudos** y **39 calles** con 19 manzanas, pasos de peatones, **756 piezas** de mobiliario del juego,
**19 paseos** de gente (149 paseantes) y la **iglesia** como modelo propio (1.047 triángulos).
`ciudades/checa` 2,38 MB. `validate checa` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossiers `checa_<dist>`, radio 190 m; piloto `checa_d2_2`: 405 partes completas de 506) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 2 m | Relieve del suelo: `relief.toml`, rejilla 385×385 de 4 m, `at = [0, 0]`, cota 0 = 1416 m s.n.m., σ 40 celdas (160 m) | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil (370 de 405 en el piloto), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Solo referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia: `iglesia_checa.glb` (1.047 tri) + `_media` (313) + `_lejos` (61); `.blend` high en `trabajo/checa/iglesia/` | CC0 / propio |

La ciudad se publica como **ODbL-1.0** porque usa OpenStreetMap.

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia de Checa | Modelo propio en Baku desde 2 partes catastrales (nave 768 m², 21 m; cuerpo bajo 209 m², 11 m) + torre de 25 m | Es el edificio más alto y reconocible del casco |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada (buffer 1,1 m) | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 2 m suavizado (σ 40 celdas de 4 m = 160 m), cota 0 = 1416 m | El término va de 1332 a 1607 m (Alto Tajo) |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego (árboles, farolas, bancos, papeleras) | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -1.8000,40.5790,-1.7810,40.5930), `cuadricula.py` con origen UTM 30N
   (601607, 4494238) → 6 × 6 = 36 cuadrados; 18 con edificios (434), 7 con ≥ 5. Piloto: `d2_2` (ayuntamiento).
2. **Dossier**: `npm run dossier -- data/checa_d2_2.json --fotos 2` (405/506 partes; `osm.json` timeout) y
   `npm run alturas -- data/dossiers/checa_d2_2 --mds` (405 partes, 37 con percentiles). `fuentes.md`.
3. **Ciudad**: `ciudades/checa/city.toml` + `tools/ciudades/checa/` (`distrito.py` con `CHE_DIST`,
   `relieve_ciudad.py`, `genera.py`, `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`).
   Los 7 cuadrados con `haz_cuadrados.py checa 7`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/checa/iglesia_high_geo.json` → `iglesia_high.js`
   (blend + vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_iglesia_checa`).
   Nave y cuerpo bajo con tejado a dos aguas y ventanas; torre de 25 m con chapitel en el extremo este.
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (grupo «Iglesia de Checa» con 2 cajas `solid`), `gente.py`, `mobiliario.py`;
   `validate checa`; `informe_paso6.md`.
7. **Revisión**: escala (5 pares de POIs), triángulos, materiales, tamaños, sha256 idénticos al repetir los
   programas; `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6
  (`osm_<dist>.xml`).
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- **El castillo de Checa**: es el castro celtibérico de Castil de Griegos (680 m², 44 × 13 m, 1.474 m), a ~1,5 km
  al sur del casco, fuera de la cuadrícula y sin huella en Catastro ni en OSM. Queda pendiente para cuando la
  rejilla se amplíe al sur.

## 5. Errores y solución

- **Start dentro de un edificio**: el `[start]` inicial [700, 690] caía dentro de una casa → movido al nudo n1
  de `d2_2` [707.7, 711.2].
- **Torre pequeña**: la torre (25 m) solo sobresale 4 m de la nave (21 m), que es lo que da el MDSnE; se ve
  pequeña en el render pero es lo que dicen los datos.
- **Bloque de `PALACIO`**: el `genera.py` copiado de Atienza traía el bloque del castillo; se quitó y se puso
  el de la iglesia (el primer intento no aplicó el reemplazo por un comentario distinto → `ayuntamiento 0`).
- **`d2_2` sin piezas**: las calles del centro son demasiado estrechas para colocar mobiliario.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/checa/` a la ciudad nueva y cambia nombre, `CHE_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- σ del relieve: empieza por 8 celdas (32 m) y súbelo si `validate` saca cuestas > 20 % en las calles
  (Checa necesitó 40).
- Si el monumento que toca no está en la cuadrícula (castillo a 1,5 km), modela el edificio más alto del casco
  y anota el pendiente.

## 7. Pendiente

- Gate `revision_visual`: ver Checa en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Ampliar la cuadrícula al sur para incluir el castro de Castil de Griegos (a ~1,5 km).
- Completar el resto de cuadrados del término (los 18 sin edificios son campo).
