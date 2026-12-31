# Open City Atienza: el casco en cuadrícula (castillo y torre del Homenaje)

Casco de **Atienza** (comarca de la Sierra Norte, provincia de Guadalajara) en una cuadrícula de
**5 × 5 = 25 cuadrados** de 256 × 256 m, hecha con el mismo método que Guadalajara, Sigüenza, Brihuega,
Pastrana, Molina de Aragón, Cifuentes, Sacedón y Cogolludo. Hechos los **10 cuadrados con ≥ 5 edificios**
(508 edificios OSM).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

10 distritos (`d1_2`, `d1_3`, `d2_1`, `d2_2`, `d2_3`, `d2_4`, `d3_1`, `d3_2`, `d3_3`, `d3_4`): **1.233 bloques**
de casas (Catastro + láser), **219 nudos** y **124 calles** con 51 manzanas, pasos de peatones, **1.168 piezas**
de mobiliario del juego, **49 paseos** de gente (251 paseantes) y el **castillo de Atienza** con su torre del
Homenaje como modelo propio (2.066 triángulos). `ciudades/atienza` 2,85 MB. `validate atienza` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossiers `atienza_<dist>`, radio 190 m; piloto `atienza_d2_2`: 325 partes completas de 464) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 2 m | Relieve del suelo: `relief.toml`, rejilla 321×321 de 4 m, `at = [0, 0]`, cota 0 = 1121 m s.n.m., σ 40 celdas (160 m) | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil (248 de 325 en el piloto), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Solo referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; **planta del castillo** (ways `197749811` y `197749810`) | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Castillo de Atienza: `castillo_atienza.glb` (2.066 tri) + `_media` (619) + `_lejos` (123); `.blend` high en `trabajo/atienza/castillo/` | CC0 / propio |

La ciudad se publica como **ODbL-1.0** porque usa OpenStreetMap.

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Castillo de Atienza | Modelo propio en Baku desde los ways de OSM (recinto 3.986 m², torre 101 m²) con alturas estimadas | Es el edificio más reconocible del término y no está en el Catastro |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada (buffer 1,1 m) | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 2 m suavizado (σ 40 celdas de 4 m = 160 m), cota 0 = 1121 m | El término sube de 1063 a 1268 m: con menos σ las calles pasaban del 20 % |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego (árboles, farolas, bancos, papeleras) | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -2.8800,41.1920,-2.8610,41.2060), `cuadricula.py` con origen UTM 30N
   (510082, 4561483) → 5 × 5 = 25 cuadrados; 15 con edificios (508), 10 con ≥ 5. Piloto: `d2_2` (ayuntamiento).
2. **Dossier**: `npm run dossier -- data/atienza_d2_2.json --fotos 2` (325/464 partes; `osm.json` timeout) y
   `npm run alturas -- data/dossiers/atienza_d2_2 --mds` (325 partes, 78 con percentiles). `fuentes.md`.
3. **Ciudad**: `ciudades/atienza/city.toml` + `tools/ciudades/atienza/` (`distrito.py` con `ATZ_DIST`,
   `relieve_ciudad.py`, `genera.py`, `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`).
   Los 10 cuadrados con `haz_cuadrados.py atienza 10`.
4. **Monumento**: `castillo_geometria.py` (OSM + relieve) → `trabajo/atienza/castillo_high_geo.json` +
   `castillo_solids.json` → `castillo_high.js` (blend + vistas) y `castillo_lod.js` (GLB cerca/media/lejos) en
   Baku (`ba --session gta_castillo_atz`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (grupo «Castillo de Atienza» con 40 cajas `solid` por tramos en d1_2), `gente.py`,
   `mobiliario.py`; `validate atienza`; `informe_paso6.md`.
7. **Revisión**: escala (5 pares de POIs), triángulos, materiales, tamaños, sha256 idénticos al repetir los
   programas; `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6
  (`osm_<dist>.xml`).
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- El Catastro para el castillo: no hay BuildingPart en el recinto (la parte más cercana está a 78 m y es una
  parcela rústica de 104 m²).
- `d1_1`: no tiene distrito (0 edificios); el recinto del castillo lo cruza y se coloca con coordenadas
  absolutas en `scenery/d1_2.toml`.

## 5. Errores y solución

- **Cuestas**: con σ 16 el relieve daba un 21 % en d3_2 y con σ 24 un 23 % en d2_3 → σ 40 (160 m), pendiente
  máxima 19,3 % / 16,3 %; los distritos ya hechos se regeneraron con el relieve final.
- **`ROOT` no definido** en `genera.py` de Atienza al leer `castillo_solids.json`: se usa `HERE.parents[3]`.
- **Alturas del castillo**: el MDSnE da 0,0 en el cerro (sin datos) → muralla 6 m y torre 14 m estimadas a ojo,
  marcadas **sin comprobar**.
- **Vista del castillo cortada**: el primer render (320×180) no abarcaba el recinto; se hizo un render grande
  (1280×720) con `ba render.frame --json '{"width":1280,"height":720,"view":{...}}'`.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/atienza/` a la ciudad nueva y cambia nombre, `ATZ_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- σ del relieve: empieza por 8 celdas (32 m) y súbelo si `validate` saca cuestas > 20 % en las calles
  (Atienza necesitó 40).
- Si el monumento no está en el Catastro (ruina, castillo), la planta puede salir de OSM y las alturas se
  estiman a mano (márcalas sin comprobar).

## 7. Pendiente

- Gate `revision_visual`: ver Atienza en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 15 sin edificios son campo).
