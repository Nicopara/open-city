# Open City Alovera: el casco en cuadrícula (iglesia de San Miguel)

Casco de **Alovera** (comarca de La Campiña, provincia de Guadalajara) en una cuadrícula de
**9 × 7 = 63 cuadrados** de 256 × 256 m, hecha con el mismo método que Guadalajara, Sigüenza, Brihuega,
Pastrana, Molina de Aragón, Cifuentes, Sacedón, Cogolludo, Atienza, Checa y Azuqueca de Henares. Hechos los
**22 cuadrados con ≥ 5 edificios** (518 edificios OSM).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

22 distritos: **5.964 bloques** de casas (Catastro + láser), **234 nudos** y **151 calles** con 76 manzanas,
pasos de peatones, **2.521 piezas** de mobiliario del juego, **66 paseos** de gente (459 paseantes) y la
**iglesia de San Miguel** como modelo propio (831 triángulos). `ciudades/alovera` 8,9 MB (25 GLB, 7,7 MB).
`validate alovera` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossiers `alovera_<dist>`, radio 190 m; piloto `d4_2`: 665 partes completas de 951) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 289×225 de 8 m, `at = [0, 0]`, cota 0 = 643 m s.n.m., σ 4 celdas (32 m) | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil (469 de 665 en el piloto), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier): sirvió para ver que la iglesia tiene espadaña y no torre | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia de San Miguel: `iglesia_alovera.glb` (831 tri) + `_media` (248) + `_lejos` (48); `.blend` high en `trabajo/alovera/iglesia/` | CC0 / propio |

La ciudad se publica como **ODbL-1.0** porque usa OpenStreetMap.

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia de San Miguel | Modelo propio en Baku desde 2 partes catastrales (cuerpo alto 247 m², 13,5 m; cuerpo bajo 227 m², 8,5 m) + espadaña de 18,5 m | Es la iglesia del piloto `d4_2` |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada (buffer 1,4 m) | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado (σ 4 celdas de 8 m = 32 m), cota 0 = 643 m | El término va de 623 a 685 m |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego (árboles, farolas, bancos, papeleras) | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.2620,40.5860,-3.2360,40.6040), `cuadricula.py` con origen UTM 30N
   (477839, 4494621) → 9 × 7 = 63 cuadrados; 32 con edificios (518), 22 con ≥ 5. Piloto: `d4_2` (San Miguel).
2. **Dossier**: `npm run dossier -- data/alovera_d4_2.json --fotos 2` (665/951 partes; `osm.json` timeout) y
   `npm run alturas -- data/dossiers/alovera_d4_2 --mds` (665 partes, 201 con percentiles). `fuentes.md`.
3. **Ciudad**: `ciudades/alovera/city.toml` + `tools/ciudades/alovera/` (`distrito.py` con `ALO_DIST`,
   `relieve_ciudad.py`, `genera.py`, `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`).
   Los 22 cuadrados con `haz_cuadrados.py alovera 22`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/alovera/iglesia_high_geo.json` → `iglesia_high.js`
   (blend + vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_iglesia_alo`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (grupo «Iglesia de San Miguel» con 2 cajas `solid` en d4_2), `gente.py`,
   `mobiliario.py`; `validate alovera`; `informe_paso6.md`.
7. **Revisión**: escala (5 pares de POIs), triángulos, materiales, tamaños, sha256 idénticos al repetir los
   programas; `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6
  (`osm_<dist>.xml`).
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- La torre campanario: la ortofoto del dossier muestra **espadaña**, no torre (las celdas de 15 m del MDSnE son
  la cumbrera de la nave). Se modeló espadaña de 4,5 × 0,8 m en el extremo sur.

## 5. Errores y solución

- **TOML roto por comillas**: una calle de Alovera se llama `Calle de Isidoro Ocaña Sanz "Sorín"` → `calles.py`
  de todas las ciudades escapa comillas y barras en el nombre; regenerado `d4_2`.
- **Espadaña en vez de torre**: al principio se puso una torre de 4,5 × 4,5 m de 15 m, que quedaba escondida
  bajo la cumbrera (16,3 m); al mirar la ortofoto se vio la espadaña y se rehízo (18,5 m, hueco de campana).
- **Rejilla de 8 m**: 9 × 7 cuadrados (2.304 × 1.792 m) no caben a 4 m en un TOML → 8 m (289 × 225, 436 KB).

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/alovera/` a la ciudad nueva y cambia nombre, `ALO_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Para más de ~30 cuadrados usa rejilla de 8 m (como Guadalajara, Azuqueca y Alovera).
- Antes de modelar un monumento, mira la ortofoto del dossier: puede que la iglesia tenga espadaña en vez de
  torre.

## 7. Pendiente

- Gate `revision_visual`: ver Alovera en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 41 sin edificios son campo o polígono industrial).
