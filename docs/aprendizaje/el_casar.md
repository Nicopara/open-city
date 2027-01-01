# Open City El Casar: el casco en cuadrícula (iglesia de la Asunción de Nuestra Señora)

Casco de **El Casar** (comarca de La Campiña, provincia de Guadalajara) en una cuadrícula de
**10 × 8 = 80 cuadrados** de 256 × 256 m, hecha con el mismo método que Guadalajara, Sigüenza, Brihuega,
Pastrana, Molina de Aragón, Cifuentes, Sacedón, Cogolludo, Atienza, Checa, Azuqueca de Henares, Alovera,
Marchamalo, Cabanillas del Campo y Villanueva de la Torre. Hechos los **13 cuadrados con ≥ 5 edificios OSM**
(291 edificios OSM).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

13 distritos: **2.632 bloques** de casas (Catastro + láser), **195 nudos** y **148 calles** con 74 manzanas,
pasos de peatones, **1.567 piezas** de mobiliario del juego, **68 paseos** de gente (337 paseantes) y la
**iglesia de la Asunción de Nuestra Señora** como modelo propio (687 triángulos). `ciudades/el_casar` 4,8 MB
(16 GLB, 3,8 MB). `validate el_casar` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossiers `el_casar_<dist>`, radio 190 m; piloto `d5_4`: 634 partes completas de 861) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 321×257 de 8 m, `at = [0, 0]`, cota 0 = 832 m s.n.m., σ 10 celdas (80 m) | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil (414 de 634 en el piloto), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; el edificio `place_of_worship` de la iglesia para situarla | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia de la Asunción: `iglesia_el_casar.glb` (687 tri) + `_media` (205) + `_lejos` (39); `.blend` high en `trabajo/el_casar/iglesia/` | CC0 / propio |

La ciudad se publica como **ODbL-1.0** porque usa OpenStreetMap.

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia de la Asunción de Nuestra Señora | Modelo propio en Baku desde la parte `4160701VL6046S_part1` (1.026 m², 9 m) + torre de 18 m (MDSnE) con chapitel | Es la iglesia del piloto `d5_4` |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada (buffer 1,4 m) | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado (σ 10 celdas de 8 m = 80 m), cota 0 = 832 m | El término va de 760 a 841 m y tiene laderas fuertes |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego (árboles, farolas, bancos, papeleras) | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.4450,40.6950,-3.4150,40.7130), `cuadricula.py` con origen UTM 30N
   (462458, 4506899) → 10 × 8 = 80 cuadrados; 31 con edificios (291), 13 con ≥ 5. Piloto: `d5_4`.
2. **Dossier**: `npm run dossier -- data/el_casar_d5_4.json --fotos 2` (634/861 partes; `osm.json` timeout) y
   `npm run alturas -- data/dossiers/el_casar_d5_4 --mds` (634 partes, 223 con percentiles). `fuentes.md`.
3. **Ciudad**: `ciudades/el_casar/city.toml` + `tools/ciudades/el_casar/` (`distrito.py` con `ELC_DIST`,
   `relieve_ciudad.py`, `genera.py`, `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`).
   Los 13 cuadrados con `haz_cuadrados.py el_casar 13`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/el_casar/iglesia_high_geo.json` → `iglesia_high.js`
   (blend + vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_iglesia_elc`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (grupo «Iglesia de la Asunción de Nuestra Señora» con 1 caja `solid` en d5_4),
   `gente.py`, `mobiliario.py`; `validate el_casar`; `informe_paso6.md`.
7. **Revisión**: escala (5 pares de POIs), triángulos, materiales, tamaños, sha256 idénticos al repetir los
   programas; `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6
  (`osm_<dist>.xml`).
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.

## 5. Errores y solución

- **Cuesta del 23 % en d2_2** (569,8 · 769,5) con el relieve σ 4 → `validate` la rechaza («como mucho, 20 %»).
  Subido a **σ 10** (80 m): pendiente máx 17,8 % / 12,9 %; regenerados los 10 cuadrados ya hechos y validado.
- **La iglesia no está en el POI**: el POI «Iglesia de la Asunción de Nuestra Señora» está a 97 m del edificio;
  la huella se sacó del edificio OSM `place_of_worship` (1482,9 · 1109,7) → parte `4160701VL6046S_part1`.
- **Rejilla de 8 m**: 10 × 8 cuadrados (2.560 × 2.048 m) no caben a 4 m en un TOML → 8 m (321 × 257, 566 KB).

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/el_casar/` a la ciudad nueva y cambia nombre, `ELC_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Si `validate` saca una cuesta > 20 %, sube σ (aquí de 4 a 10) y regenera todos los distritos.
- Sitúa las iglesias con el edificio OSM `place_of_worship`, no con el POI.

## 7. Pendiente

- Gate `revision_visual`: ver El Casar en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 49 sin edificios son campo o polígono industrial).
