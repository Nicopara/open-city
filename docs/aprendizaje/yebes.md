# Open City Yebes: el casco en cuadrícula (iglesia parroquial de San Bartolomé Apóstol)

Casco de **Yebes** (comarca de La Alcarria / La Campiña, provincia de Guadalajara) en una cuadrícula de
**4 × 4 = 16 cuadrados** de 256 × 256 m, hecha con el mismo método que Guadalajara, Sigüenza, Brihuega,
Pastrana, Molina de Aragón, Cifuentes, Sacedón, Cogolludo, Atienza, Checa, Azuqueca de Henares, Alovera,
Marchamalo, Cabanillas del Campo, Villanueva de la Torre, El Casar y Torrejón del Rey. Hechos los **3
cuadrados con ≥ 5 edificios OSM** (122 edificios OSM).

## Índice

1. [Resultado y fuentes](#1-resultado-y-fuentes)
2. [Qué se aprovechó y qué se rehízo](#2-qué-se-aprovechó-y-qué-se-rehízo)
3. [Cómo se hizo, paso a paso](#3-cómo-se-hizo-paso-a-paso)
4. [Lo descartado](#4-lo-descartado)
5. [Errores y solución](#5-errores-y-solución)
6. [Para empezar otra ciudad así](#6-para-empezar-otra-ciudad-así)
7. [Pendiente](#7-pendiente)

## 1. Resultado y fuentes

3 distritos: **865 bloques** de casas (Catastro + láser), **65 nudos** y **34 calles** con 17 manzanas, pasos
de peatones, **412 piezas** de mobiliario del juego, **13 paseos** de gente (67 paseantes) y la **iglesia
parroquial de San Bartolomé Apóstol** como modelo propio (469 triángulos). `ciudades/yebes` 1,3 MB (6 GLB,
1,0 MB). `validate yebes` pasa sin errores.

| Fuente | Qué se usa | Condiciones |
| --- | --- | --- |
| Catastro INSPIRE BU (D. G. del Catastro) | Planta, pisos y partes de los edificios (dossier `yebes_d0_2`, radio 190 m: 290 partes completas de 308) | Reutilizable citando a la D. G. del Catastro |
| MDT05 (IGN), 5 m | Relieve del suelo: `relief.toml`, rejilla 129×129 de 8 m, `at = [0, 0]`, cota 0 = 906 m s.n.m., σ 6 celdas (48 m) | CC BY 4.0: «Obra derivada de MDT05 CC-BY 4.0 scne.es» |
| MDSnE 2,5 m (IGN) | Alto de los tejados (p50); donde no hay percentil (243 de 290), plantas × 3 m | CC BY 4.0: «Obra derivada de MDSnE2,5 CC-BY 4.0 scne.es» |
| PNOA (IGN) | Referencia visual (ortofoto del dossier) | CC BY 4.0; no se distribuye |
| OpenStreetMap (API 0.6) | Cuadrícula, nombres de calles, red de calles, aceras, pasos y paseos; el edificio `place_of_worship` de la iglesia | ODbL 1.0 → la ciudad entera va `ODbL-1.0` |
| Modelos propios | Iglesia parroquial de San Bartolomé Apóstol: `iglesia_yebes.glb` (469 tri) + `_media` (139) + `_lejos` (26); `.blend` high en `trabajo/yebes/iglesia/` | CC0 / propio |

La ciudad se publica como **ODbL-1.0** porque usa OpenStreetMap.

## 2. Qué se aprovechó y qué se rehízo

| Parte | Qué se hizo | Motivo |
| --- | --- | --- |
| Edificios de relleno | Bloques extruidos de la planta del Catastro con la altura del láser | Silueta del casco en un paso |
| Iglesia parroquial de San Bartolomé Apóstol | Modelo propio en Baku desde la nave `1173001VK9817S_part3` (353 m², 12 m) + torre de 21 m (part1, MDSnE) con chapitel | Es la iglesia del piloto `d0_2` |
| Calles y aceras | Red desde OSM; aceras = complemento de la calzada (buffer 1,4 m) | El motor necesita nudos, calles y manzanas |
| Relieve | MDT05 5 m suavizado (σ 6 celdas de 8 m = 48 m), cota 0 = 906 m | El término va de 848 a 920 m y tiene laderas fuertes |
| Gente y mobiliario | `gente.py` y `mobiliario.py` del juego (árboles, farolas, bancos, papeleras) | Los paseos cierran por la acera |

## 3. Cómo se hizo, paso a paso

1. **Cuadrícula**: tesela OSM (bbox -3.1250,40.5250,-3.0950,40.5420, 837 KB; 122 edificios), `cuadricula.py`
   con origen UTM 30N (490440, 4487612) → 4 × 4 = 16 cuadrados; 6 con edificios, 3 con ≥ 5. Piloto: `d0_2`.
2. **Dossier**: `npm run dossier -- data/yebes_d0_2.json --fotos 2` (290/308 partes; `osm.json` timeout) y
   `npm run alturas -- ... --mds` (290 partes, 45 con percentiles). `fuentes.md`.
3. **Ciudad**: `ciudades/yebes/city.toml` + `tools/ciudades/yebes/` (`distrito.py` con `YEB_DIST`,
   `relieve_ciudad.py`, `genera.py`, `calles.py`, `gente.py`, `mobiliario.py`, `nuevo_cuadrado.py`).
   Los 3 cuadrados con `haz_cuadrados.py yebes 3`.
4. **Monumento**: `iglesia_geometria.py` → `trabajo/yebes/iglesia_high_geo.json` → `iglesia_high.js`
   (blend + vista) y `iglesia_lod.js` (GLB cerca/media/lejos) en Baku (`ba --session gta_iglesia_yeb`).
5. **Exportar y reimportar**: `comprueba_glb.js` en Baku (`gta_verif`); `informe_paso5.md`.
6. **Montar**: `genera.py` (grupo «Iglesia parroquial de San Bartolomé Apóstol» con 1 caja `solid` en d0_2),
   `gente.py`, `mobiliario.py`; `validate yebes`; `informe_paso6.md`.
7. **Revisión**: escala (5 pares), triángulos, materiales, tamaños, sha256 idénticos al repetir los programas;
   `informe_paso7.md`.

## 4. Lo descartado

- El `osm.json` del reconstructor (Overpass da timeout): las calles se bajan aparte con la API 0.6
  (`osm_<dist>.xml`).
- Fotos de Wikimedia Commons: 0 cámaras válidas en el piloto.
- **Valdeluz** (el ensanche del término, al sur, 40,50 · -3,10): queda fuera de esta cuadrícula; aquí solo se
  hace el casco de Yebes.

## 5. Errores y solución

- **La torre salía exenta**: con la cota del MDSnE (x 153,7) quedaba separada 4,7 m de la nave → se pegó a la
  nave (x 156,0…160,5) y se volvió a mirar la vista en Baku: adosada.
- **Ladera fuerte** (72 m de desnivel en 1 km; pendiente máx 28,1 %): relieve con **σ 6** (48 m).
- **La iglesia no está en el POI**: el POI del Ayuntamiento está a 76 m de la iglesia; la huella se sacó del
  edificio OSM `place_of_worship` (174,0 · 516,9).
- **Pocos POIs**: la cuadrícula solo tiene 2 (Ayuntamiento e iglesia) → la escala se comprobó también con las
  dos partes catastrales de la iglesia.

## 6. Para empezar otra ciudad así

- Copia `tools/ciudades/yebes/` a la ciudad nueva y cambia nombre, `YEB_DIST`, origen (`X0, Y_TOP`) y la
  rejilla (`NX, NY`) de `relieve_ciudad.py`.
- La cota 0 del relieve es la mediana del MDT05; anótala en el comentario de `relief.toml`.
- Sube σ si la ciudad está en ladera (aquí 6, en El Casar 10).
- Mira la vista en Baku: si la torre sale exenta, pégala a la nave y vuelve a exportar.

## 7. Pendiente

- Gate `revision_visual`: ver Yebes en `cargo jugar`.
- Gate `pr_ok`: OK explícito antes de push/PR a `guadalajara-pilotos`.
- Completar el resto de cuadrados del término (los 10 sin edificios son campo) y, si se quiere, Valdeluz.
