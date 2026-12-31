# Open City Cabanillas del Campo: el casco en cuadrícula (iglesia de San Pedro y San Pablo)

Casco de **Cabanillas del Campo** (comarca de La Campiña, provincia de Guadalajara) en una cuadrícula de
**8 × 4 = 32 cuadrados** de 256 × 256 m, hecha con el mismo método que Guadalajara, Sigüenza, Brihuega,
Pastrana, Molina de Aragón, Cifuentes, Sacedón, Cogolludo, Atienza, Checa, Azuqueca de Henares, Alovera y
Marchamalo. Hechos los **16 cuadrados con ≥ 5 edificios** (630 edificios OSM).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

16 distritos: **3.474 bloques** de casas (Catastro + láser), **172 nudos** y **115 calles** con 64 manzanas,
pasos de peatones, **1.751 piezas** de mobiliario del juego, **53 paseos** de gente (310 paseantes) y la
**iglesia de San Pedro y San Pablo** como modelo propio (826 triángulos). `ciudades/cabanillas_del_campo`
5,6 MB (19 GLB, 4,9 MB). `validate cabanillas_del_campo` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossiers `cabanillas_del_campo_<dist>`, radio 190 m; piloto `d4_1`: 672 partes completas de 865) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 257×129 de 8 m, `at = [0, 0]`, cota 0 = 685 m s.n.m., σ 4 celdas (32 m) | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil (495 de 672 en el piloto), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; el edificio `place_of_worship` de la iglesia para situarla | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia de San Pedro y San Pablo: `iglesia_cabanillas.glb` (826 tri) + `_media` (247) + `_lejos` (48); `.blend` high en `trabajo/cabanillas_del_campo/iglesia/` | CC0 / propio |

La ciudad se publica como **ODbL-1.0** porque usa OpenStreetMap.

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia de San Pedro y San Pablo | Modelo propio en Baku desde la parte `0289608VK8908N_part1` (887 m², 12 m) + torre de 33 m (MDSnE) con chapitel | Es la iglesia del piloto `d4_1` |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada (buffer 1,4 m) | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado (σ 4 celdas de 8 m = 32 m), cota 0 = 685 m | El término va de 660 a 730 m |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego (árboles, farolas, bancos, papeleras) | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.2560,40.6200,-3.2300,40.6400), `cuadricula.py` con origen UTM 30N
   (478780, 4498843) → 8 × 4 = 32 cuadrados; 18 con edificios (630), 16 con ≥ 5. Piloto: `d4_1`.
2. **Dossier**: `npm run dossier -- data/cabanillas_del_campo_d4_1.json --fotos 2` (672/865 partes;
   `osm.json` timeout) y `npm run alturas -- data/dossiers/cabanillas_del_campo_d4_1 --mds` (672 partes,
   181 con percentiles). `fuentes.md`.
3. **Ciudad**: `ciudades/cabanillas_del_campo/city.toml` + `tools/ciudades/cabanillas_del_campo/`
   (`distrito.py` con `CAB_DIST`, `relieve_ciudad.py`, `genera.py`, `calles.py`, `gente.py`, `mobiliario.py`,
   `nuevo_cuadrado.py`). Los 16 cuadrados con `haz_cuadrados.py cabanillas_del_campo 16`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/cabanillas_del_campo/iglesia_high_geo.json` →
   `iglesia_high.js` (blend + vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku
   (`ba --session gta_iglesia_cab`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (grupo «Iglesia de San Pedro y San Pablo» con 1 caja `solid` en d4_1), `gente.py`,
   `mobiliario.py`; `validate cabanillas_del_campo`; `informe_paso6.md`.
7. **Revisión**: escala (5 pares de POIs), triángulos, materiales, tamaños, sha256 idénticos al repetir los
   programas; `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6
  (`osm_<dist>.xml`).
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- El POI «Iglesia de San Pedro y San Pablo» como centro del piloto: está a 123 m del edificio; se usó el
  edificio OSM (`place_of_worship`, 1275,0 · 332,0) para situar la iglesia.

## 5. Errores y solución

- **Iglesia a 123 m del POI**: al buscar la iglesia por el POI del piloto no aparecía ninguna parcela grande;
  se sacó la huella del edificio OSM `place_of_worship` del tesela (`osm_tiles/t0.osm`) → (1275,0 · 332,0), y
  en Catastro es `0289608VK8908N_part1` (887 m², p50 12 m, máx 33 m con la torre al oeste).
- **Start**: [1408.0, 640.0] cae en el centro de `d5_2` (primer cuadrado generado) y no dentro de un edificio;
  no hubo que moverlo.
- **Rejilla de 8 m**: 8 × 4 cuadrados (2.048 × 1.024 m) → 8 m (257 × 129, 236 KB).

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/cabanillas_del_campo/` a la ciudad nueva y cambia nombre, `CAB_DIST`, origen
  (`X0, Y_TOP`) y la rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Antes de fiarte del POI de una iglesia, busca su edificio OSM (`amenity=place_of_worship`) en la tesela:
  en Cabanillas el POI estaba 123 m desplazado.
- σ del relieve: 4 celdas de 8 m; súbelo si `validate` saca cuestas > 20 % en las calles.

## 7. Pendiente

- Gate `revision_visual`: ver Cabanillas del Campo en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 16 sin edificios son campo o polígono industrial).
