# Open City Cifuentes: el casco en cuadrícula (castillo de Don Juan Manuel)

Casco de **Cifuentes** (comarca de la Alcarria Alta, provincia de Guadalajara) en una cuadrícula de
**5 × 6 = 30 cuadrados** de 256 × 256 m, hecha con el mismo método que Guadalajara, Sigüenza, Brihuega,
Pastrana y Molina de Aragón. Hechos los **9 cuadrados con edificios** (276 edificios OSM).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

9 distritos (`d2_1`, `d2_2`, `d2_3`, `d2_4`, `d3_1`, `d3_2`, `d3_3`, `d3_4`, `d4_2`): **1.524 bloques** de casas
(Catastro + láser), **151 nudos** y **88 calles** con 45 manzanas, pasos de peatones, **1.166 piezas** de
mobiliario del juego, **36 paseos** de gente (209 paseantes) y el **castillo de Don Juan Manuel** como modelo
propio (971 triángulos). `ciudades/cifuentes` 3,49 MB. `validate cifuentes` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossiers `cifuentes_<dist>`, radio 190 m; piloto `cifuentes_d3_3`: 384 partes) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 2 m | Relieve del suelo: `relief.toml`, rejilla 321×385 de 4 m, `at = [0, 0]`, cota 0 = 897 m s.n.m., σ 8 celdas (32 m) | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil (248 de 384 en el piloto), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Solo referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Castillo de Don Juan Manuel: `castillo_cifuentes.glb` (971 tri) + `_media` (290) + `_lejos` (57); `.blend` high en `trabajo/cifuentes/castillo/` | CC0 / propio |

La ciudad se publica como **ODbL-1.0** porque usa OpenStreetMap.

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Castillo de Don Juan Manuel | Modelo propio en Baku desde la parte catastral `19101A01900001_part1` (856 m², 11 m) | Es el edificio más reconocible del cuadrado |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada (buffer 1,1 m) | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 2 m suavizado (σ 8 celdas de 4 m = 32 m), cota 0 = 897 m | Las cuestas se deciden antes de apoyar los edificios |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego (árboles, farolas, bancos, papeleras) | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -2.6320,40.7780,-2.6120,40.7930), `cuadricula.py` con origen UTM 30N
   (531162, 4515718) → 5 × 6 = 30 cuadrados; 18 con edificios (276), 9 con ≥ 5. Piloto: `d3_3` (castillo).
2. **Dossier**: `npm run dossier -- data/cifuentes_d3_3.json --fotos 2` (384 partes) y
   `npm run alturas -- data/dossiers/cifuentes_d3_3 --mds`. `fuentes.md`.
3. **Ciudad**: `ciudades/cifuentes/city.toml` + `tools/ciudades/cifuentes/` (`distrito.py` con `CIF_DIST`,
   `relieve_ciudad.py`, `genera.py`, `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`).
4. **Monumento**: `castillo_geometria.py` → `trabajo/cifuentes/castillo_high_geo.json` → `castillo_high.js`
   (blend + vista) y `castillo_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_castillo`).
   Muralla del contorno + terraza de armas + almenas cada 2,6 m + saeteras + 2 torres cilíndricas con
   remate cónico de teja.
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (grupo «Castillo de Don Juan Manuel» con 1 caja `solid`), `gente.py`,
   `mobiliario.py`; `cargo comprobar cifuentes`; `informe_paso6.md`.
7. **Revisión**: escala (5 pares de POIs), triángulos, materiales, tamaños, sha256 idénticos al repetir los
   programas; `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6
  (`osm_<dist>.xml`).
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- Otras partes de la parcela `19101A01900001` (part2 16 m², part3 287 m², part4 188 m², part5 450 m²,
  part6 86 m²): no son el castillo.

## 5. Errores y solución

- **Tejado/terraza**: la terraza de armas se hace con `add_cap` (earcut) sobre el contorno real de 45
  vértices; las almenas y las torres van aparte con cajas orientadas.
- **`node = []`**: un cuadrado sin calles rompía `validate` («missing field `node`»); `calles.py` de cifuentes,
  sacedon y cogolludo escriben ahora `node = []` / `street = []` / `block = []` si no hay nada.
- **Cabecera de `crowd/*.toml`**: decía «distrito d0_0» (heredado de Brihuega); corregida a `{DIST}` en `gente.py`.
- **Vista en blanco**: la primera vista del castillo salió blanca porque la cámara apuntaba a otro punto; se
  corrigió la vista (centro del castillo en (991, 921)) y se volvió a renderizar.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/cifuentes/` a la ciudad nueva y cambia nombre, `CIF_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- σ del relieve: empieza por 8 celdas (32 m) y súbelo si `validate` saca cuestas > 20 % en las calles.
- Para un monumento: parte catastral → `*_geometria.py` → `*_high.js` / `*_lod.js` en Baku → `PALACIO` y grupo
  en `genera.py` → `comprueba_glb.js`.

## 7. Pendiente

- Gate `revision_visual`: ver Cifuentes en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 21 sin edificios son campo).
