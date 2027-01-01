# Open City Mondéjar: el casco en cuadrícula (iglesia de Santa María Magdalena)

Casco de **Mondéjar** (comarca de La Alcarria, provincia de Guadalajara) en una cuadrícula de **8 × 6 = 48
cuadrados** de 256 × 256 m. Hechos **los 12 cuadrados con ≥ 5 edificios OSM** (232 edificios OSM). El monumento es
la **iglesia de Santa María Magdalena** (825 triángulos, torre de 40 m).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

12 distritos: **1.737 bloques** de casas (Catastro + láser), **135 nudos**, **78 calles** y 44 manzanas, **1.248
piezas** de mobiliario del juego, **38 paseos** de gente (242 paseantes) y la iglesia como modelo propio (825
triángulos). `ciudades/mondejar` 3,23 MB (15 GLB, 2,78 MB). `validate mondejar` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `mondejar_d3_2`: 1.196 partes de 1.464) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 257×193 de 8 m, `at = [0, 0]`, cota 0 = 805 m s.n.m., **σ 10 celdas (80 m)** | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50; para la torre, el máximo 40 m); donde no hay percentil (992 de 1.196), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; POIs | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia de Santa María Magdalena: `iglesia_mondejar.glb` (825 tri) + `_media` (247) + `_lejos` (47) | CC0 / propio |

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia de Santa María Magdalena | Modelo propio en Baku desde tres partes del Catastro: nave `_part3` (1.083 m², 20 m), torre `_part1` (70 m², 40 m) y anexo `_part2` (136 m², 14 m) | Es el monumento de d3_2 |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado con **σ 10** (80 m), cota 0 = 805 m | La ventana va de 755 a 824 m (69 m de desnivel) |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.1250,40.3140,-3.0950,40.3320, 1,43 MB; 232 edificios), `cuadricula.py`
   con origen UTM 30N (489796, 4464213) → 8 × 6 = 48 cuadrados; 28 con edificios, 12 con ≥ 5. Piloto: `d3_2`.
2. **Dossier**: `npm run dossier -- data/mondejar_d3_2.json --fotos 2` (1.196/1.464 partes; `osm.json` timeout) y
   `npm run alturas -- ... --mds` (1.196 partes, 220 con percentiles).
3. **Ciudad**: `ciudades/mondejar/city.toml` + `tools/ciudades/mondejar/` (`MON_DIST`, relieve, `genera.py`,
   `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`); los cuadrados con `nuevo_cuadrado.py dX_Y`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/mondejar/iglesia_high_geo.json` → `iglesia_high.js` (blend +
   vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_iglesia_mon`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (`PALACIO` + grupo «Iglesia de Santa María Magdalena» con 3 cajas `solid` en d3_2),
   `gente.py`, `mobiliario.py`; `validate mondejar`; `informe_paso6.md`.
7. **Revisión**: escala (14 pares), triángulos, materiales, tamaños, sha256 idénticos al repetir los programas;
   `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6.
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- 16 cuadrados con ≤ 4 edificios sueltos: fuera del piloto.
- Las ermitas de San Pedro y San Sebastián, el frontón y los parques: sin modelar.

## 5. Errores y solución

- **Relieve**: σ 4 daba 18,6 % / 30,3 % de pendiente → **σ 10** (80 m), 9,0 % / 18,5 %.
- **Tejado de la iglesia**: a cuatro aguas sobre el rectángulo mínimo salía una abertura triangular oscura → **tejado
  que sigue el contorno** (inset 1,2 m, subida 2,2 m).
- **Dossier incompleto**: 992 de 1.196 partes sin percentil del láser → altura por plantas × 3 m.
- **`d0_4`**: cuadrado con 6 edificios sueltos sin calles (0 nudos, 0 calles) pero con 95 piezas de mobiliario;
  valida igual.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/mondejar/` a la ciudad nueva y cambia nombre, `MON_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Si la planta de la iglesia es irregular o tiene partes, separa nave / torre / anexo y dale a la torre el máximo
  del láser.

## 7. Pendiente

- Gate `revision_visual`: ver Mondéjar en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 16 con edificios sueltos ≤ 4 no están hechos).
