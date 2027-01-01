# Open City: guía para agentes

Juego de ciudad en mundo abierto, en Rust y Bevy. Qué es y qué hay en cada carpeta: [README.md](README.md). Aquí va solo lo que hace falta para trabajar en él.

## Skills

Son guías para una tarea concreta. **Antes de empezar, mira si la tuya está en la tabla y lee entero su `SKILL.md`.** Lo de `references/`, solo cuando la skill lo pida.

| Skill | Cuándo se usa |
| :--- | :--- |
| [edificio-real](skills/edificio-real/SKILL.md) | Copiar, medir o corregir un edificio, una plaza o un monumento que existe |

Para añadir otra: `skills/<nombre>/SKILL.md`, con `name` y `description` en la cabecera, y una fila en esta tabla. Corta, con órdenes que se puedan comprobar. Si la tarea ya está explicada en `docs/`, se enlaza; no se copia.

## Dónde mirar

| Para | Lee |
| :--- | :--- |
| Ciudades: calles, piezas, modelos, cuestas | [docs/CIUDADES.md](docs/CIUDADES.md) |
| Cómo se rehace una ciudad | `tools/ciudades/<ciudad>/LEEME.md` |
| Coches, canciones, periódicos | [docs/COCHES.md](docs/COCHES.md), [minijuegos/LEEME.md](minijuegos/LEEME.md), [prensa/LEEME.md](prensa/LEEME.md) |
| Moverse, armas, golpes, cámara, sensaciones y mira | [gameplay/README.md](gameplay/README.md) |
| Luz, materiales y rendimiento | [docs/ASPECTO.md](docs/ASPECTO.md) |
| Variables `OC_…` y pruebas dentro del juego | [docs/ENTORNO_DESARROLLO.md](docs/ENTORNO_DESARROLLO.md) |
| Qué se decidió y por qué | [docs/DECISIONES_FASE1.md](docs/DECISIONES_FASE1.md) |

## Cada mapa y su cuaderno

`docs/aprendizaje/` tiene un cuaderno por mapa: de dónde sale, qué se descartó, qué falló y cómo se arregló. **Antes de tocar un mapa, lee el suyo.**

| Mapa | Cuaderno | Sirve de ejemplo para |
| :--- | :--- | :--- |
| Palma | [palma.md](docs/aprendizaje/palma.md) | Hacer una ciudad desde cero |
| Murcia | [murcia.md](docs/aprendizaje/murcia.md) | Traer una ciudad de otro juego |
| Santander | [santander.md](docs/aprendizaje/santander.md) | Traer una ciudad hecha de datos |
| Guadalajara | [guadalajara.md](docs/aprendizaje/guadalajara.md) | Ciudad desde Catastro + IGN + OSM con monumento propio (Palacio del Infantado) |
| Sigüenza | [siguenza.md](docs/aprendizaje/siguenza.md) | Ciudad desde Catastro + IGN + OSM con catedral (anillo con claustro) |
| Brihuega | [brihuega.md](docs/aprendizaje/brihuega.md) | Distrito que no es d0_0 (d0_1) y Ayuntamiento propio |
| Pastrana | [pastrana.md](docs/aprendizaje/pastrana.md) | Distrito d1_0 (columna 1): XOFF en la caja y en el relief |
| Molina de Aragón | [molina_de_aragon.md](docs/aprendizaje/molina_de_aragon.md) | Monumento sin castillo en Catastro: Convento de Santa Clara |
| Sacedón | [sacedon.md](docs/aprendizaje/sacedon.md) | Ciudad nueva con 10 cuadrados y iglesia con torre (MDSnE) |
| Cifuentes | [cifuentes.md](docs/aprendizaje/cifuentes.md) | Castillo con almenas y torres cilíndricas (earcut sobre contorno real) |
| Cogolludo | [cogolludo.md](docs/aprendizaje/cogolludo.md) | Palacio con patio (hueco + tejado en anillo) y σ de relieve alto (24) |
| Atienza | [atienza.md](docs/aprendizaje/atienza.md) | Monumento fuera de Catastro (castillo desde OSM) y σ de relieve 40 |
| Checa | [checa.md](docs/aprendizaje/checa.md) | Ciudad nueva (6 × 6) y monumento fuera de la cuadrícula (iglesia en su lugar) |
| Azuqueca de Henares | [azuqueca_de_henares.md](docs/aprendizaje/azuqueca_de_henares.md) | Ciudad grande (13 × 9, 48 cuadrados, rejilla de 8 m) y retranqueo de acera 1,4 m |
| Alovera | [alovera.md](docs/aprendizaje/alovera.md) | Espadaña en vez de torre (mirada la ortofoto) y comillas en los nombres de calle |
| Marchamalo | [marchamalo.md](docs/aprendizaje/marchamalo.md) | POI de iglesia desplazado 59 m (mirar la ortofoto) y torre de 23 m |
| Cabanillas del Campo | [cabanillas_del_campo.md](docs/aprendizaje/cabanillas_del_campo.md) | POI de iglesia desplazado 123 m: sacar el edificio OSM place_of_worship |
| Villanueva de la Torre | [villanueva_de_la_torre.md](docs/aprendizaje/villanueva_de_la_torre.md) | OSM casi vacío (198 edificios): ampliar la tesela y buscar place_of_worship sin nombre |
| El Casar | [el_casar.md](docs/aprendizaje/el_casar.md) | Cuesta del 23 % con σ 4: subir σ a 10 y regenerar todos los distritos |
| Torrejón del Rey | [torrejon_del_rey.md](docs/aprendizaje/torrejon_del_rey.md) | Nominatim da el centro del polígono (2,5 km del pueblo): buscar el Ayuntamiento |
| Yebes | [yebes.md](docs/aprendizaje/yebes.md) | Torre exenta con la cota del MDSnE: pegarla a la nave y volver a mirar la vista |
| Pioz | [pioz.md](docs/aprendizaje/pioz.md) | La planta del Catastro del castillo es un polígono lleno: hay que abrir el patio; las torres, en las esquinas del rectángulo mínimo |
| Yunquera de Henares | [yunquera_de_henares.md](docs/aprendizaje/yunquera_de_henares.md) | La celda más alta del MDSnE dentro de la planta dice dónde va la torre; sube la cámara si pasa de 30 m |
| Chiloeches | [chiloeches.md](docs/aprendizaje/chiloeches.md) | Pueblo en un cerro: σ 32 para bajar del 20 %; planta irregular pequeña → rectángulo mínimo girado |
| Uceda | [uceda.md](docs/aprendizaje/uceda.md) | Si una parte es una torre, su altura es el máximo del MDSnE, no el p50; los huecos del Catastro tumban el tejado inclinado |
| Horche | [horche.md](docs/aprendizaje/horche.md) | Planta de iglesia irregular: el tejado sigue el contorno; un «giro se sube a la acera» sin calle cerca bloqueó d3_3 |
| Mondéjar | [mondejar.md](docs/aprendizaje/mondejar.md) | Iglesia en tres partes del Catastro (nave 20 m, torre 40 m, anexo 14 m); σ 10 para 69 m de desnivel |
| Galápagos | [galapagos.md](docs/aprendizaje/galapagos.md) | Pueblo disperso (21 edificios en 6 cuadrados); ábside curvo → tejado a cuatro aguas, no el que sigue el contorno |
| Fontanar | [fontanar.md](docs/aprendizaje/fontanar.md) | Planta en L (580 m² en caja de 1.122): el tejado a cuatro aguas deja bloques sueltos → tejado que sigue el contorno |
| Torija | [torija.md](docs/aprendizaje/torija.md) | Castillo de dos partes: filtrar la parte del recinto en el GML (el bucle se queda con la última); torres al máximo del láser |
| Humanes | [humanes.md](docs/aprendizaje/humanes.md) | «Un giro pasa a 0,70 m del bordillo» → subir el buffer de acera a 1,55 m y regenerar calles, gente y mobiliario |
| Pozo de Guadalajara | [pozo_de_guadalajara.md](docs/aprendizaje/pozo_de_guadalajara.md) | Con iglesias bajas (< 8 m) hay que bajar las filas de ventanas o flotan sobre el tejado; rejilla ampliada por el este |
| Trijueque | [trijueque.md](docs/aprendizaje/trijueque.md) | Si el monumento cae en otro cuadrado, usa el dossier de ese cuadrado; la iglesia puede no tener nombre en OSM |
| Loranca de Tajuña | [loranca_de_tajuna.md](docs/aprendizaje/loranca_de_tajuna.md) | Si `validate` saca una cuesta del 20 % en una calle, sube σ del relieve (12 → 20) y regenera; pueblo en cerro (+30 m de base) |
| Jadraque | [jadraque.md](docs/aprendizaje/jadraque.md) | Con 200 m de desnivel en la ventana hace falta σ 32; un POI en un cuadrado con 0 edificios (castillo) no entra en el casco |
| Tórtola de Henares | [tortola_de_henares.md](docs/aprendizaje/tortola_de_henares.md) | Si OSM no tiene edificios, el casco sale del Catastro; lee **todos** los `*-catastro.gml` del dossier (con `next()` un dossier de 2 GML da 0 triángulos) |
| Trillo | [trillo.md](docs/aprendizaje/trillo.md) | Si el tejado que sigue el contorno deja picos, `add_gable_roof` (a dos aguas con hastiales) sale limpio; antes que a cuatro aguas |
| Almoguera | [almoguera.md](docs/aprendizaje/almoguera.md) | Un castillo sin Catastro sale de las murallas `barrier=city_wall` de OSM (`castillo_geometria.py` de Almoguera) |
| Valdeaveruelo | [valdeaveruelo.md](docs/aprendizaje/valdeaveruelo.md) | Casco pequeño (2 cuadrados, 78 edificios OSM); la ermita del cuadro suelto queda sin modelo |

**Al terminar un cambio en un mapa, apunta en su cuaderno lo que hayas aprendido**, en el mismo commit:

- Apúntalo si le ahorra tiempo o un error a quien venga después: un fallo y su causa, algo descartado y por qué, una fuente que engaña, una medida que no cuadra.
- No lo apuntes si solo cuenta qué cambió: eso ya está en git. Las órdenes para rehacer el mapa van en `tools/ciudades/<ciudad>/LEEME.md`.
- Ponlo en el apartado que ya exista («Lo descartado», «Errores y solución», «Pendiente») y quita lo que haya dejado de ser verdad.
- Un mapa sin cuaderno estrena el suyo, con los apartados de `murcia.md`, y una fila en esta tabla.

## Normas

- **Una sola forma de hacer cada cosa.** Antes de añadir un sistema, busca el que ya lo hace y amplíalo.
- **El motor no nombra ninguna ciudad.** Lo propio de una va en `ciudades/<ciudad>/`; los programas que la fabrican, en `tools/ciudades/<ciudad>/`.
- **Lo que hace el protagonista va en `gameplay/`**, que no conoce la ciudad: ni policía, ni tráfico, ni misiones. Pruébalo antes en su campo de pruebas, `cargo gameplay`.
- **Todo modelo hecho por un programa se puede rehacer.** Cambia el programa, no solo su resultado.
- **Lo que entra tiene licencia y procedencia** en [docs/FUENTES_Y_LICENCIAS.md](docs/FUENTES_Y_LICENCIAS.md). Nada de marcas reales, de otros juegos ni de Google.
- **`CREDITS.md` se genera**: `cargo run -p city_tools -- credits`. Lo escrito a mano se pierde.
- **`coches/`, `npcs/` y `reconstructor/` tienen su propio repositorio**: todo cambio va también allí, en una PR (apartado siguiente).
- **La lista de vehículos, siempre al día**: si cambia algún coche de `coches/listos/`, `python3 coches/tools/lista.py` en el mismo commit.
- Modelos, imágenes y sonido van por Git LFS. No subas `generated/`, `.cache/` ni `reconstructor/data/`.
- Documentación en español, con frases cortas y sin jerga. Commits con el formato `feat(zona): …`, también en español.

## Módulos con repositorio propio

**Todo cambio en estas carpetas se manda como PR a su repositorio**, para que no se quede atrás. Sin esa PR, el cambio no está terminado.

| Carpeta | PR a | Dónde se hace el cambio |
| :--- | :--- | :--- |
| `coches/` | [NicoRuedaA/car-editor](https://github.com/NicoRuedaA/car-editor) | Aquí o allí, pero no en los dos a la vez |
| `npcs/` | [NicoRuedaA/npc-generator](https://github.com/NicoRuedaA/npc-generator) | Allí |
| `reconstructor/` | [rubmoyanop/city-reconstruction](https://github.com/rubmoyanop/city-reconstruction) | En [nuestra copia](https://github.com/NicoRuedaA/city-reconstruction) |

Los repositorios van en la misma carpeta que open-city. `tools/sincronizar.sh` iguala las copias que hay en el ordenador, siempre con lo que está en `main`; ni sube nada ni abre la PR.

1. **Cambio hecho en el otro repositorio**: rama nueva, pruebas y PR. Cuando esté en su `main`, se sincroniza. En `reconstructor/` no hace falta esperar a su autor: basta con juntar la rama en el `main` de nuestra copia.
2. **Cambio hecho aquí, en `coches/`**: con el commit ya en `main`, se sincroniza. El script lo deja en el `main` local de car-editor; súbelo como rama y abre la PR:
   ```bash
   git -C ../car-editor push origin main:refs/heads/desde-open-city
   gh pr create -R NicoRuedaA/car-editor --base main --head desde-open-city
   ```
   Al integrarla, con *Create a merge commit*, no con *squash*: el script busca ese commit para saber por dónde iba.
3. Enlaza esa PR en la de open-city. No la integres sin permiso.

**No van a ningún otro sitio**, porque solo existen aquí: `reconstructor/LEEME.md`; `fabrica/`, `fabrica.sh`, `abrir.sh` y `.gitattributes` de `npcs/`; y `README.md` y `Cargo.toml` de `coches/`. En cambio, car-editor lleva copia de `city_types`, `city_proto`, `city_procgen`, `city_sim`, `city_stream` y `city_render`, y de lo que esos llevan dentro (`data/` y `programas.toml`, de los materiales pintados): si cambian, también hay que igualarlo.

## Antes de dar algo por hecho

```bash
cargo test --workspace
cargo run -p city_tools -- validate    # o validate <ciudad>
```

- Si se ve en pantalla, míralo en el juego: las pruebas no ven una pared mal puesta. `tools/comparar/comparar.py` saca las mismas vistas de antes y después.
- Di qué has medido, qué has puesto a ojo y qué no has probado.
