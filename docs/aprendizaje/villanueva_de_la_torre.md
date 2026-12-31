# Open City Villanueva de la Torre: el casco en cuadrícula (iglesia sin nombre en OSM)

Casco de **Villanueva de la Torre** (comarca de La Campiña, provincia de Guadalajara) en una cuadrícula de
**8 × 5 = 40 cuadrados** de 256 × 256 m, hecha con el mismo método que Guadalajara, Sigüenza, Brihuega,
Pastrana, Molina de Aragón, Cifuentes, Sacedón, Cogolludo, Atienza, Checa, Azuqueca de Henares, Alovera,
Marchamalo y Cabanillas del Campo. Hechos los **11 cuadrados con ≥ 5 edificios OSM** (198 edificios OSM; el
casco real salió de Catastro: 2.310 bloques).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

11 distritos: **2.310 bloques** de casas (Catastro + láser), **118 nudos** y **88 calles** con 41 manzanas,
pasos de peatones, **1.253 piezas** de mobiliario del juego, **31 paseos** de gente (214 paseantes) y la
**iglesia** como modelo propio (620 triángulos). `ciudades/villanueva_de_la_torre` 3,6 MB (14 GLB, 3,0 MB).
`validate villanueva_de_la_torre` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossiers `villanueva_de_la_torre_<dist>`, radio 190 m; piloto `d5_3`: 454 partes completas de 612) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 257×161 de 8 m, `at = [0, 0]`, cota 0 = 706 m s.n.m., σ 4 celdas (32 m) | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil (352 de 454 en el piloto), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; el `place_of_worship` sin nombre para situar la iglesia | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia: `iglesia_villanueva.glb` (620 tri) + `_media` (185) + `_lejos` (37); `.blend` high en `trabajo/villanueva_de_la_torre/iglesia/` | CC0 / propio |

La ciudad se publica como **ODbL-1.0** porque usa OpenStreetMap.

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia | Modelo propio en Baku desde la parte `4629701VK7942N_part1` (450 m², 9 m) + torre de 23 m (MDSnE) con chapitel | Es el único monumento claro del casco |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada (buffer 1,4 m) | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado (σ 4 celdas de 8 m = 32 m), cota 0 = 706 m | El término va de 678 a 733 m |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego (árboles, farolas, bancos, papeleras) | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: OSM API 0.6 (la primera tesela solo tenía 101 edificios → bbox ampliado a
   -3.3500,40.5800,-3.2900,40.6100: 198 edificios), `cuadricula.py` con origen UTM 30N (473086, 4493445) →
   8 × 5 = 40 cuadrados; 22 con edificios, 11 con ≥ 5. Piloto: `d5_3` (Ayuntamiento).
2. **Dossier**: `npm run dossier -- data/villanueva_de_la_torre_d5_3.json --fotos 2` (454/612 partes;
   `osm.json` timeout) y `npm run alturas -- ... --mds` (454 partes, 101 con percentiles). `fuentes.md`.
3. **Ciudad**: `ciudades/villanueva_de_la_torre/city.toml` + `tools/ciudades/villanueva_de_la_torre/`
   (`distrito.py` con `VLL_DIST`, `relieve_ciudad.py`, `genera.py`, `calles.py`, `gente.py`, `mobiliario.py`,
   `nuevo_cuadrado.py`). Los 11 cuadrados con `haz_cuadrados.py villanueva_de_la_torre 11`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/villanueva_de_la_torre/iglesia_high_geo.json` →
   `iglesia_high.js` (blend + vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku
   (`ba --session gta_iglesia_vll`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (grupo «Iglesia de Villanueva de la Torre» con 1 caja `solid` en d5_2), `gente.py`,
   `mobiliario.py`; `validate villanueva_de_la_torre`; `informe_paso6.md`.
7. **Revisión**: escala (5 pares de POIs), triángulos, materiales, tamaños, sha256 idénticos al repetir los
   programas; `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6
  (`osm_<dist>.xml`).
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- El nombre de la iglesia: OSM no lo trae (solo `place_of_worship`); no se inventa.

## 5. Errores y solución

- **OSM casi vacío**: la primera tesela (bbox -3.3200..-3.2900) solo tenía 101 edificios; se amplió a
  -3.3500..-3.2900 y aun así solo hay 198 en todo el término → la cuadrícula tiene 11 celdas con ≥ 5 y el casco
  real lo da Catastro (2.310 bloques). Las calles de OSM son pocas (88): manzanas y paseos pueden quedar
  incompletos.
- **Start dentro de un edificio**: [1152.0, 896.0] caía dentro de una casa → movido al nudo n0 de `d4_3`
  [1243.6, 900.1].
- **Iglesia en otro cuadrado**: el piloto es `d5_3` (Ayuntamiento) pero la iglesia (`4629701VK7942N_part1`) cae
  en `d5_2`; se modeló allí.
- **Base negativa**: la iglesia tiene base −16,17 m (el casco está en ladera, pendiente máx 22,8 %).

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/villanueva_de_la_torre/` a la ciudad nueva y cambia nombre, `VLL_DIST`, origen
  (`X0, Y_TOP`) y la rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Si OSM está vacío, amplía la tesela antes de dar la ciudad por mapeada: en Villanueva solo había 198 edificios.
- Busca la iglesia por `place_of_worship` en la tesela aunque no tenga nombre.

## 7. Pendiente

- Gate `revision_visual`: ver Villanueva de la Torre en `cargo jugar` (ojo a calles y manzanas, OSM escaso).
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 18 sin edificios OSM son campo o polígono industrial).
