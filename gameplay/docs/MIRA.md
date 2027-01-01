# Mira CS:GO (nativa)

Mira estilo CS:GO dibujada con **UI nativa de Bevy** (`MaterialNode<ReticleMaterial>` +
shader WESL), sin CEF.

## Comportamiento

- **Solo apuntando (ADS)**: se ve con `Aiming.0` y un arma en la mano; en cadera, en
  pausa/menú, en cámara libre/minijuego o con `OC_HIDE_HUD=1` queda oculta.
- **Apertura CS:GO** (`Dynamic` por defecto): cada disparo propio (`ShotFired`) suma
  apertura al hueco según la cadencia del arma (pistola 0,32 s, rifle 0,14 s,
  lanzamisiles 0,8 s) con tope de 24 px de referencia; durante la ráfaga se sostiene y
  al soltar el gatillo recupera en ~0,3 s. Correr o estar en el aire también abre.
  `ClassicStatic` nunca abre, `Hybrid` solo abre al disparar y `DotOnly` dibuja un punto.
- **Centro fijo**: la mira no se desplaza con el retroceso (el retroceso lo aplica la
  cámara de `PC`; el rayo de puntería sale del centro de la pantalla).
- **Hitmarker de 4 trazos**: en cualquier acierto confirmado (`BulletHit` sobre una
  persona o `Punched`), también disparando desde cadera. Blanco (cuerpo), dorado
  (cabeza, `zone > 2`) o rojo (golpe fuerte/derribo). Se dibuja en el mismo shader con
  `base_alpha = 0` cuando la cruz no se ve. Las paredes, fachadas, coches y escombros
  no dan hitmarker.
- **Sonido de tick**: clip sintetizado en código (sin assets) por tipo de acierto,
  limitado a un tick cada 28 ms y con el volumen/silencio de `SoundBank`. Respeta el
  tono global (hitstop/cámara lenta) y el filtro de conmoción (`MuffledClip`, vía
  `OneShotBaseSpeed`), igual que el zumbido de oído de Feel.
- **Colores de objetivo**: blanco si hay algo con lo que
  interactuar (`Counter::takes_e`: puerta, tienda, encargo o minijuego), rojo si una
  persona está bajo la línea de puntería a menos de 60 m (sin pared en medio), dorado
  reservado para un futuro bloqueo de objetivos (`locked`).
- **Mira de francotirador**: el `WeaponKind::Sniper` (tecla `4`) cambia la mira CS
  por un visor con shader propio (`crates/city_render/src/rifle_scope.wesl`): FOV 50°→22°
  con zoom variable en rueda, iris de resorte, sombra de *eyebox*, retícula negra y cruz
  roja con retroceso. El iris entra desde fuera de la pantalla hacia dentro (la apertura arranca
  en 1,30 y se cierra hasta la lente), igual que sale pero al revés. El retroceso escala con el daño de la bala (`ScopeSpec::shot_damage`,
  72 por defecto): a 72 el impulso de cruz, iris, zoom y *eyebox* sube un 60 % y la cruz y el
  *eyebox* tardan un 50 % más en asentarse; a 144 el impulso se duplica y la recuperación pasa
  a 2×, con topes para que el golpe no se recorte (36 < 72 < 144 crecen de forma monótona).
  El disparo añade además vibración de pantalla y golpe de FOV escalados con el daño
  (`sniper_shot_feedback`: a 72, trauma 0,44, retroceso 0,072 rad y FOV −3,8°).
  A máximo zoom la lente ocupa **el 33 % de la superficie de pantalla**
  (`MAX_ZOOM_LENS_AREA = 0,33`; radio derivado del aspecto con `lens_radius_for_area`, ≈0,432
  en unidades de altura a 16:9, círculo de ≈933 px de diámetro a 1080p, en vez del 0,16
  anterior). Mientras el visor está abierto (o cerrándose) se oculta toda la HUD (veto,
  hora/estrellas, dinero/arma/munición, vida/chaleco/minimapa, velocidad/ayuda, emisora,
  encargo, barra de persecución y avisos), la mira CS (`ReticleState.scoped`), el cuerpo del
  jugador y el desenfoque de personaje; al cerrarse del todo la HUD vuelve. El giro del ratón
  se escala al FOV. Teclas de arma: `1` lanzamisiles, `2` rifle, `3` pistola, `4` francotirador,
  `5` manos vacías.

- **Sonidos de ADS, mirilla y zoom** (procedurales en `gameplay/protagonista/src/sound.rs`,
  sin assets): al entrar o salir de ADS con un arma normal en tercera persona a pie suena
  `Clip::AdsUp` / `Clip::AdsDown` (volumen 0,26 / 0,22, solo en transiciones reales; se calla en
  pausa, menú, conducción, cámara libre y con el arma guardada). El francotirador delega en la
  mirilla: al abrir `scoped` suena `Clip::ScopeUp` (0,28) y al soltar `Clip::ScopeDown` (0,22),
  todo por `SoundBank` (respeta M, +/−, `OC_SOUND=0`, tono de hitstop/cámara lenta y filtro de
  conmoción). Con la mira abierta y zoom variable, cada escalón real de `step_zoom` dispara un
  `Clip::ScopeTick` (0,16) de trinquete con tono determinista 0,94–1,06, limitado a un tick cada
  35 ms y como mucho 2 por fotograma; no suena en el tope de zoom, en cadera ni en pausa/menú.

## Controles y ajustes

| Entrada | Efecto |
|---|---|
| `O` | Recorre los 8 colores de `ReticleColors` (aviso en pantalla) |
| `N` | Recorre los modos: Dinámica → Clásica fija → Híbrida → Solo punto |
| Clic derecho / `R` / `LT` (mando) | Apuntar (la mira solo aparece así) |
| Clic izquierdo / `RT` (mando) | Disparar: abre el hueco y, si aciertas a una persona, marca el golpe |
| Rueda / `D-Pad` arriba-abajo (mando) | Zoom de cámara en cadera; zoom del visor con el francotirador apuntando |
| `X` a pie / `R3` (mando) | Cambiar de hombro al apuntar (izquierdo ↔ derecho) |
| Ajustes del menú | Color de la mira, borde oscuro y comportamiento (también con ratón) |

En `ajustes.json` (con valores de fábrica para ficheros antiguos):

```json
{
  "crosshair_color": "light_blue",
  "crosshair_outline": true,
  "crosshair_style": "dynamic"
}
```

`crosshair_color` acepta la clave o el nombre de cualquier preset (`light_blue`,
`white`, `mint_green`, `sun_yellow`, `tangerine`, `rose_pink`, `cherry_red`, `aqua`) o
su posición 0–7. `crosshair_style`: `dynamic`, `classic_static`, `hybrid`, `dot_only`.

## Piezas

- `gameplay/mira`: lógica pura sin Bevy (formas SDF, paleta, resolución
  `clamp(alto/1080, 0.5, 3)`, apertura, hitmarker, síntesis del tick y pruebas).
  Estilo por defecto: cruz fina de 4 brazos (`gap 2.5`, `arm_length 9`, `thickness 1.8`,
  sin punto central, borde oscuro `1.3`), tamaños en px de referencia a 1080 líneas.
- `crates/city_render/src/reticle.rs` + `reticle.wesl`: `ReticleMaterial` (`UiMaterial`)
  y shader SDF (cruz, punto, anillo, estrella, chevrones, corchetes, borde crecido hacia
  fuera y trazos del hitmarker), con antialiasing de un píxel de pantalla pasado como
  uniforme (`1 / scale`), sin `fwidth()`.
- `gameplay/protagonista/src/crosshair.rs`: `CrosshairPlugin`, nodo único centrado con
  `GlobalZIndex(100)`, lectura de `ShotFired`/`BulletHit`/`Punched`, velocidad del
  jugador, objetivo bajo la mira y ajustes; teclas `O`/`N` con `Notice`.
- `gameplay/sensaciones/src/scope.rs`: reglas puras de la mira: `ScopeSpec` (con `shot_damage`),
  `ScopeState`, `ScopeFrame`, muelles armónicos exactos, FOV, sensibilidad, zoom,
  `should_be_scoped`, patada de disparo escalada por daño (`damage_scale`, `recoil_gain`,
  `recoil_recovery`), `MAX_ZOOM_LENS_AREA` y `lens_radius_for_area(area, aspect)` (radio que
  conserva la fracción de área con el `portrait_fit = min(1, aspect/0.65)` del shader) y pruebas.
- `crates/city_render/src/rifle_scope.rs` + `rifle_scope.wesl`: componente
  `RifleScope` (`FullscreenMaterial`) con uniforms `a/b/c` y el shader de bisel,
  iris, lente, retícula y cruz roja; va después de `FeelPostFx` y antes de
  `tonemapping`, con modo `lite` en calidad Baja.
- `gameplay/protagonista/src/scope.rs`: `ScopePlugin` (`ScopeView`, `update_scope` antes de
  `player::third_person_camera` y después de `weapon::update_aiming`, `sync_scope` en
  PostUpdate que cuelga/quita `RifleScope` de la cámara, y `hide_hud_when_scoped` que oculta las
  raíces `HudRoot` mientras `active || frame.hide_body` y las restaura al cerrar del todo).
  Reinicio duro al cambiar de arma o salir de la vista local. Dispara los sonidos de abrir/cerrar
  mirilla y el trinquete de zoom (`scope_transition_sound`, `zoom_tick_plan`, `zoom_tick_speed`)
  con el limitador en `ScopeView`.
- `gameplay/protagonista/src/weapon.rs`: `ads_sounds` dispara `AdsUp`/`AdsDown` al cambiar
  `Aiming.0` con arma normal en tercera persona a pie (el francotirador delega en la mirilla).
- `gameplay/protagonista/src/sound.rs`: clips `AdsUp`, `AdsDown`, `ScopeUp`, `ScopeDown` y
  `ScopeTick` en `Clip`/`Clip::ALL`, sintetizados en código como el resto.
- `crates/city_app/src/hud.rs`: marca con `HudRoot` las raíces estáticas de la HUD (velo de
  daño, hora/estrellas, dinero/arma/munición, vida/chaleco/minimapa, velocidad/ayuda); los hijos
  quedan ocultos con la raíz. La HUD dinámica añade `!scoped` en sus condiciones de visibilidad
  (`radio.rs` panel, `missions.rs` texto, `pursuit.rs` barra y `show_notices` de `player.rs`).
- `crates/city_app/src/menu.rs` y `menu_view.rs`: filas de Ajustes para color, borde y
  comportamiento; `settings.rs` las guarda en `ajustes.json`.
- `crates/city_app/src/prueba_crosshair.rs`: prueba visual automática.

## Pruebas

```sh
cargo test --release -p city_crosshair
cargo test --release -p city_app --lib crosshair
OC_PRUEBA=crosshair OC_TITULO=0 ./target/release/open-city
OC_PRUEBA=scope OC_TITULO=0 ./target/release/open-city
```

La prueba en juego real deja `logs/crosshair.txt` y capturas `logs/crosshair-*.png`:
oculta en cadera, apuntando en reposo, ráfaga con el hueco abierto, recuperación,
acierto desde cadera, acierto a la cabeza apuntando y cámara libre tapándola.
`OC_PRUEBA=scope` recorre la mira del francotirador (abrir/cerrar, zoom con rueda, lente al
33 % de la pantalla, HUD oculta con el visor abierto y restaurada al cerrar, patada de disparo) y
guarda `logs/scope.txt`, `logs/scope-*.png` y `logs/showcase-*.png`.

El francotirador se compra en la armería (`900 $` con 15 balas; `10 balas de
francotirador` por `150 $`) y las partidas antiguas de 3 huecos se cargan con el
francotirador vacío. Para una captura rápida con la mira abierta:
`OC_TITULO=0 OC_GRIP_DEMO=sniper OC_SCREENSHOT=logs/scope.png OC_SHOT_FRAME=180 ./target/release/open-city`.
