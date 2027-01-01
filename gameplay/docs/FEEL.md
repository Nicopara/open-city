# Game feel (`city_feel`)

Game feel unificado en Rust + Bevy sobre el núcleo puro `city_feel`, con un solo árbitro por mundo.

## Qué incluye

- **Trauma de cámara al cuadrado**: desplazamiento local y giro por suma de senos no periódicos,
  con decaimiento y perfil configurables (`decay`, `freq_hz`, amplitud máxima).
- **Hitstop y cámara lenta**: hitstop con prioridad al de mayor duración restante; cámara lenta
  suave con `slowmo_target`/`blend_speed`; pila de tokens `TimeScale` con prioridad (desempate por
  escala más baja) que se limpia siempre al terminar o cancelar el feedback.
- **Warpeo de tono de audio**: `audio_pitch_scale = clamp(0.45 + 0.55·time_scale, 0.35, 1.5)`,
  aplicado a efectos de un solo uso y a sirena.
- **Muelles y curvas**: muelles semi-implícitos para FOV y retroceso; `FloatSpring`
  exacto en forma cerrada (independiente de los FPS) y 14 curvas analíticas
  (`FeelCurveKind`, más curvas horneadas `BakedCurve`).
- **Feedbacks temporizados estilo MMF**: retardo inicial con arrastre de tiempo sobrante, duración,
  tiempo escalado o sin escalar, probabilidad, cooldown por feedback y atenuación por distancia
  (`att²`). Tipos: FOV kick, radial kick, upwards kick, radial blur, camera shake, time scale,
  chromatic flash, haptics, shockwave (onda de choque 3D), directional flinch y audio concussion.
  Secuencias (`FeelSequence`) y presets por nombre (`FeelRuntime::trigger_preset`).
- **Post-FX de pantalla**: `FeelPostFx` (`city_render/src/feel_postfx.wesl`) en un `FullscreenMaterial`
  de Bevy: desenfoque radial por calidad (Baja/Media/Alta → 4/8/16 muestras), aberración cromática,
  viñeta, destello de impacto y arco direccional de daño. La viñeta normaliza la distancia radial
  al aspecto de la ventana (`quality.z`, respaldo 16:9) para que las esquinas valgan 1 y cubre
  desde el 20 % al 95 % del radio; como el `tonemapping` comprime el oscurecido lineal, la fuerza
  se amplifica (`fuerza = clamp(viñeta·2,2, 0..0,68)`, `1 − vig·fuerza`): ADS 0,28 deja las
  esquinas ~30 % más oscuras en pantalla (ratio medido 0,70 con Feel apagado), agacharse 0,08 se
  nota suave y la velocidad del coche llega a tope 0,68. Se ordena después de `SpeedBlur` y
  antes de `tonemapping`, y solo se inserta en la cámara mientras algún efecto esté activo;
  mientras lo está, `sync_postfx` muta el componente in situ (sin reinsertarlo cada fotograma).
- **Viñetas, FOV a pie y agacharse**: viñeta al apuntar (0,28, `ADS_VIGNETTE_STRENGTH`; se
  anula mientras la mira del francotirador está activa), al agacharse (0,08, `CROUCH_VIGNETTE`,
  escalada por el peso de `Crouching`) y al coger velocidad con el coche
  (`driving_speed_vignette`: 0 bajo el 35 % de la velocidad máxima, hasta 0,38 al 95 %; escala con
  la máxima y entra/sale a 2,5 Hz). FOV dinámico a pie: `speed_fov_boost_rad(speed, base_fov)`
  (+8° al correr a 60° de base, escala con el FOV elegido; rampa suave 1,8→5,0 m/s; sin boost
  apuntando o con la mira). El FOV base sale de `Settings.fov` (60..=110°, por defecto 60°,
  Ajustes → Campo de visión (FOV), clave `"fov"` y `OC_FOV`). Agacharse estrecha la vista con su
  propio offset (−4° a 60° escalado con el FOV base) y su muelle crítico (1,8 Hz). Todo se suaviza
  con el muelle crítico único (`FOV_SPRING_HZ = 2,4`, `FOV_SPRING_DAMPING = 1,0`) sin
  sobreimpulso. El aterrizaje duro
  del coche añade desenfoque radial proporcional a la dureza (0 a 0,30 desde 3,5 m/s, 0,3 s).
- **Conmoción auditiva**: filtro paso bajo de corte vivo (`MuffledClip` + `LiveLowPass` sobre
  `BltFilter` de rodio) para los efectos del juego y motor/derrape/ambiente/sirena/lluvia, con curva
  `ConcussionMuffle` y recuperación automática. En reposo es bypass literal (no colorea el sonido).
  La radio de música va aparte y no se filtra. Cuando el corte baja de 2,6 kHz suena un zumbido
  sutil de oído (~3,3 kHz) que también pasa por el filtro vivo (se aclara según vuelve el oído) y
  por el tono en vivo.
- **Tono en vivo**: los efectos de un solo uso llevan `OneShotBaseSpeed` y se actualizan cada fotograma
  (`warp_oneshot_pitch` con `AudioSink::set_speed`), así un sonido empezado durante un hitstop no se
  queda grave al acabar; el motor y el derrape también multiplican su tono por `audio_pitch_scale`,
  y el zumbido de oído usa el mismo mecanismo.
- **Foley de ADS y mirilla**: `Clip::AdsUp`/`AdsDown` al entrar y salir de ADS con un arma
  normal (tercera persona a pie) y `Clip::ScopeUp`/`ScopeDown`/`ScopeTick` en la mira del
  francotirador y su zoom, todo por `SoundBank` (mismo mute, volumen, tono y conmoción que el
  resto). Detalle en [MIRA.md](MIRA.md).
- **Movimiento con compromiso (`MoveBlend`, `Sprint`)**: `city_physics::character::MoveBlend
  { run, crouch }` (0..1) mezcla la velocidad de Tnua en `feed_character`: `lerp(andar, correr,
  smoothstep(run))` y luego `lerp(escala, agachado, smoothstep(crouch))`; sin el componente se
  usa la escala booleana de `MoveIntent` de siempre. `player.rs` inserta `MoveBlend` en el
  jugador (`ensure_move_blend`) y lo alimenta con `step_crouch` (peso de agachado a `6 Hz` ≈ 0,4 s
  de transición, `CROUCH_RATE`) y `step_sprint`:
  - Pulsar Mayús con movimiento arranca un armado de `SPRINT_WINDUP_S = 0,18 s`; soltar antes no
    corre (un toque rápido no dispara la acción).
  - Al completar el armado queda comprometido `SPRINT_COMMIT_S = 0,28 s`: aunque se suelten Mayús
    y las teclas en ese tramo, el peso sigue subiendo.
  - El peso sube 0→1 en `SPRINT_ENTER_S = 0,55 s` y baja en `SPRINT_EXIT_S = 0,45 s`, siempre con
    smoothstep; nunca hay salto instantáneo. Se cancela/rebaja al soltar movimiento, agacharse,
    apuntar (`Aiming.0`), conducir o salir de tercera persona; al soltar apuntarse/agacharse, si
    Mayús sigue pulsado se vuelve a armar. Los guiones que fijan `MoveIntent` a mano
    (`prueba_protagonista`, `film.rs`, paseo) fuerzan `MoveBlend` para no esperar la rampa.
  - `figures.rs` no cambia: sus umbrales de velocidad (`RUN_FROM`/`RUN_UNTIL`) mezclan
    idle→andar→correr solos con la velocidad real que produce la rampa.
- **FOV suave y transición ADS única**: `AimCameraSprings` (FOV, distancia, hombro y FOV de
  agachado), `GripState.aim_spring`, el desenfoque y la viñeta ADS usan el mismo muelle crítico
  (`AIM_SPRING_HZ = 2,4`, `AIM_SPRING_DAMPING = 1,0`; `FOV_SPRING_HZ/DAMPING` son alias de esas
  constantes), tanto a pie/ADS/mira como en la cámara clásica de conducción. Así cámara, FOV,
  arma, blur y viñeta se mueven en una sola transición monótona, sin escalones ni sobreimpulso.
  El objetivo `want_fov` combina el FOV base de `Settings.fov`, el boost de velocidad escalado, el
  offset de agachado (`crouch_fov_offset_rad`, muelle crítico propio a `CROUCH_FOV_SPRING_HZ = 1,8`)
  y el apuntado/mira. Cámara ADS normal: distancia 1,8 m, hombro izquierdo/arriba (−0,75, 0,525)
  por defecto, FOV 0,68 rad (~39°); con `X` a pie o `R3` en mando el hombro se espeja a (+0,75,
  0,525) con la misma transición `FloatSpring` y el lado se guarda en Ajustes (`hombro_derecho`).
  El lanzamisiles mantiene 3,05 m y 0,90 rad con el hombro espejado (−0,85, 0,18). El zoom de la mira conserva sus propios muelles.
- **Cámara de acción al conducir** (`city_feel::DriveCamera`): seguimiento con inercia, FOV que
  sube con velocidad/aceleración/nitro y baja al frenar, acercamiento y rigidez al frenar («pegarse
  detrás»), retraso longitudinal al acelerar (la cámara se queda detrás y luego sigue), balanceo y
  desplazamiento lateral en curva/derrape, vibración breve al cambiar de marcha y rumor de
  velocidad. Se ajusta en Ajustes (`Cámara de acción` Sí/No e `Intensidad` Suave/Normal/
  Marcada) y se puede apagar con `OC_CAMARA_ACCION=0`; al apagarla vuelve la cámara de conducción
  clásica. Los clics de mando del cambio de marcha siguen en `collect_driving_cues`.
- **Desenfoque del personaje al apuntar (ADS, estilo Arc Raiders)**: pase de post-proceso con
  máscara de silueta (`crates/city_render/src/character_blur.{rs,wesl}` + `gameplay/protagonista/src/ads_blur.rs`).
  Ver la sección propia más abajo.
- **Haptics de mando**: tabla `HapticCue` con patrones por familia de mando (genérico, PlayStation,
  Switch), ritmo mínimo por cue y global (25 ms), atenuación por distancia y pulsos programados que
  toman precedencia sobre el zumbido continuo. Un rumor ambiente (`set_ambient_haptics`, p. ej. la
  vibración de alta velocidad) se mezcla por máximo con los pulsos sin taparlos. Se envían a Bevy
  con `GamepadRumbleRequest` (`strong` = motor grave, `weak` = motor agudo) y se cortan en
  pausa/menú. `trigger_resistance` se conserva en la salida, pero no se envía al hardware
  (Bevy/rodio no exponen gatillos adaptativos).
- **Explosión y ondas de choque**: `eval_sphere_blast_batch` (caída `t²`) para cálculo por lotes, y
  `Shockwave` con frente de onda que se expande a `speed_mps`, sondas verticales de 3 puntos con
  rayos de línea de vista (Avian `SpatialQuery`), impulsos a cuerpos dinámicos según llega la onda
  (sin tocar el daño estructural de `blast.rs`), efectos de cámara/conmoción al cruzar la cámara y
  anillo visual en el suelo.

## Cómo está dividido

| Pieza | Dónde | Dependencias |
| --- | --- | --- |
| Núcleo puro (`FeelRuntime`, curvas, muelles, feedbacks, haptics, blast) | `gameplay/sensaciones` | Solo `glam` (sin Bevy, sin estáticos globales) |
| Material de post-FX (`FeelPostFx`) | `crates/city_render/src/feel_postfx.rs` y `.wesl` | `FullscreenMaterial` de Bevy |
| Desenfoque del personaje (`CharacterBlur`) | `crates/city_render/src/character_blur.rs` y `.wesl` | Pase de render propio (textura de pantalla + máscara) |
| Cámara de máscara y control del desenfoque | `gameplay/protagonista/src/ads_blur.rs` | Bevy, `city_render`, `city_physics` |
| `FeelPlugin`, adaptación a Bevy/Avian, collectors y prueba | `gameplay/protagonista/src/feel.rs` | Bevy, Avian, `city_feel` |

La cámara aplica sus offsets en `PostUpdate` (antes de `TransformSystems::Propagate`) restaurando
primero la pose y FOV limpios del fotograma anterior, así `MainCamera.yaw/pitch` y el FOV base no
acumulan deriva y funciona en tercera persona, apuntado, conducción y cámara libre.

El reloj entra como factor multiplicativo (`relative_speed` y paso fijo) sin pisar la cámara lenta
de conducción (`C`), los cambios de reloj de otras pruebas ni la pausa del menú.

## Cámara de acción al conducir

- **Núcleo puro** (`gameplay/sensaciones/src/drive_cam.rs`): `DriveCamera::step(&DriveCamInput) ->
  DriveCamFrame` con muelles `FloatSpring`; sin Bevy, determinista y reutilizable desde fuera.
  Escala distancias/altura con el tamaño del vehículo y la velocidad con `max_speed_ms`.
- **FOV**: parte de 58° en reposo; sube con la velocidad normalizada, el gas/aceleración y el nitro
  (hasta ~75–88° según intensidad) y baja unos grados al frenar. Muelle lento y sin rebote: subida
  a `1,5 Hz`, bajada a `1,8 Hz`, amortiguación `1,0` (también para el tirón de cambio de marcha).
- **Frenada**: con freno de servicio yendo hacia delante (no en marcha atrás ni con freno de mano)
  la cámara se acerca hasta un 22 % (Normal), baja el foco, estrecha el FOV y endurece el
  seguimiento del rumbo; al soltar vuelve con muelle. Es suave, sin tirón: el peso de freno va en
  un muelle de `1,2 Hz` y amortiguación `0,95`; `follow_hz` suma `0,6·brake_v` con tope `3,2`, y
  la distancia usa `2,2 Hz`/`0,9` tanto para acercar como para alejar. Los objetivos de tuck
  (distancia −22 %, altura, pitch, FOV) llegan en ~1 s y sin sobreimpulso. El freno de
  mano/derrape no activa el acercamiento: abre la vista y acompaña el deslizamiento.
- **Retraso longitudinal al acelerar**: `lag_m` (`DriveCamFrame`, acotado `0..LAG_MAX_M = 1,4 m`)
  sigue un muelle lento (`1,3 Hz`, amortiguación `0,9`): objetivo
  `LAG_MAX_M · clamp(gain · accel_ms2 / 8, 0, 1)` solo con aceleración positiva (frenar y la
  marcha atrás no lo generan); se engancha a 0 en el primer fotograma y ante un teletransporte o
  salto grande. `player.rs` desplaza el foco `-forward_h · lag_m`, así la cámara se queda atrás
  al acelerar y alcanza después.
- **Curvas y derrape**: yaw con retardo (inercia) y mirada sesgada hacia dirección/derrape, con
  `roll` y desplazamiento lateral acotados.
- **Muelle vertical y relieve**: la Y del foco no va rígidamente pegada al coche: un `FloatSpring`
  independiente (2,6 Hz, amortiguación 0,72, retraso máximo ±0,85 m) absorbe badenes, saltos y
  aterrizajes, y se engancha sin muelle si el coche salta más de 3 m (teletransporte). La cámara
  acompaña parcialmente la pendiente del terreno (`city::up`, ignorada en el aire) y el
  cabeceo/balanceo del coche: pitch `0,28·pendiente + 0,20·coche`, roll
  `0,16·pendiente + 0,22·coche`, con topes ±0,24 rad / ±0,14 rad para no volcarse con él.
- **Cambio de marcha**: pulso de ~0,16–0,20 s con tirón de FOV/altura y vibración de pitch/roll
  escalada por RPM y carga; al subir y al bajar cambia de signo/duración. En `feel.rs` el mismo
  cambio dispara un pulso corto de haptics; a baja velocidad, marcha atrás o con `Sacudida`
  apagada no se dispara. El FOV sostenido del nitro lo lleva la cámara (Feel mantiene trauma,
  blur radial y haptics de entrada).
- **Rumor de velocidad**: envolvente `speed_rumble_envelope` (expuesta en
  `DriveCamFrame::speed_rumble`) que empieza al 50 % de la velocidad máxima del coche
  (`SPEED_RUMBLE_START = 0,50`), sube suave (smoothstep) hasta el máximo al 88 %
  (`SPEED_RUMBLE_FULL = 0,88`), es 0 por debajo y con el coche en el aire (`grounded = false`), se
  corta al saltar y vuelve con suavidad al aterrizar. En la cámara se suma en el mismo fotograma a
  cambios de marcha, derrape, baches y aterrizajes sin taparlos: capas no periódicas de pitch, roll
  y guiñada (~23/31/43, 29/37/47 y 21/35 Hz con modulación lenta de amplitud) más un micro-jitter
  vertical muy leve en `focus_y_m` (~±5 mm). Pico a intensidad Normal ≈ ±0,18° de pitch, ±0,13° de
  roll y ±0,09° de guiñada (0,0032 / 0,0023 / 0,0016 rad); Suave ≈ ×0,6 y Marcada ≈ ×1,3. Solo con
  Cámara de acción activa, `grounded` y `Sacudida` encendida (`K` / ajuste / `OC_SACUDIDA=0`); se
  apaga con Cámara de acción = No o `OC_FEEL=0`.
- **Rumor de velocidad en el mando**: la misma envolvente alimenta un rumor continuo suave (motor
  agudo 0,12·envolvente y grave 0,07·envolvente, escalados por la intensidad ×0,6 Suave / ×1,3
  Marcada; ~0,08–0,14 y ~0,04–0,08 en el pico), solo con Cámara de acción activa, coche en el
  suelo y haptics activados; respeta `OC_FEEL_HAPTICS=0`, el ajuste de haptics de Feel y la
  pausa/menú. Se mezcla por máximo con los pulsos de nitro/cambio/derrape/aterrizaje, que
  conservan la prioridad, y se corta al bajar del 50 % o entrar en menú/pausa.
- **Integración** (`player.rs`): rama de conducción de `third_person_camera`; pasa a `DriveCamera`
  la altura, el cabeceo/balanceo del coche y la pendiente del terreno (`city::up`), usa `focus_y_m`
  como pivote vertical suavizado y `driving_focus` con `lag_m` detrás del rumbo del coche.
  Conserva órbita manual con ratón (que vuelve sola tras ~0,85 s), zoom con rueda, colisión con
  `Obstacles::place` y `see_through`. La cámara a pie/ADS no cambia. `dt` real acotado para no
  volverse gelatinosa durante la cámara lenta `C`.
- **Ajustes**: `camara_accion` (Sí/No, por defecto Sí) y `camara_accion_intensidad`
  (`suave`/`normal`/`marcada`, por defecto `normal`) en `ajustes.json`; variables de arranque
  `OC_CAMARA_ACCION=0` y `OC_CAMARA_INTENSIDAD=...`. Con `OC_FEEL=0` o la cámara apagada se usa la
  cámara de conducción clásica y no hay rumor de velocidad (ni en cámara ni en el mando).

## Viñetas, FOV a pie y agacharse

- **Viñeta ADS**: `weapon::GripState::aim_weight()` (muelle crítico 2,4 Hz/1,0) alimenta
  `set_ads_hold_modulation` con `ADS_VIGNETTE_STRENGTH = 0,28`; se desvanece sola al soltar y se
  anula mientras `ScopeView.active` está activo (el visor dibuja su propia viñeta).
- **Viñeta de agachado**: `player::Crouching { on, weight }` (C a pie, peso suavizado a 6 Hz, ~0,4 s
  de transición) → `sync_stance_vignette` escribe
  `StanceVignette(weight * CROUCH_VIGNETTE)` (`CROUCH_VIGNETTE = 0,08`) →
  `FeelRuntime::set_stance_vignette`; se suma a las viñetas transitorias por la regla de merge
  existente y respeta `OC_FEEL=0`. `Crouching.weight` se escribe también en `MoveBlend.crouch` para
  que la velocidad frene con la misma curva. Agachado: 1,2 m/s, sin salto, cámara −0,45 m y clip
  `crouch` del protagonista; se levanta al conducir o salir de tercera persona.
- **Viñeta de velocidad en coche**: `driving_speed_vignette(speed_ms, max_speed_ms)` en
  `collect_driving_cues` (0 por debajo del 35 % de la velocidad máxima, smoothstep hasta
  `SPEED_VIGNETTE_MAX = 0,38` al 95 %; misma fracción da la misma viñeta y a igualdad de km/h un
  coche más rápido da menos). Se suaviza a 2,5 Hz (`DrivingCueTimers`), se pasa cada fotograma a
  `FeelRuntime::set_speed_vignette` y se suma con postura/ADS; sin coche vuelve a 0.
- **FOV dinámico a pie y muelle lento**: `speed_fov_boost_rad(speed_ms, base_fov_rad)` (0 por
  debajo de 1,8 m/s, smoothstep hasta `FOV_SPEED_BOOST_RAD` a 5,0 m/s, solo velocidad horizontal;
  escala con el FOV base: 8° a 60°, 12° a 90°, factor acotado 0,5..=2×) se suma al FOV base en
  `third_person_camera` si no se apunta, no se apunta con el lanzamisiles y la mira no está activa.
  El FOV base sale de `Settings.fov` (`FOV_RANGE = 60..=110°`, pasos de 5°, por defecto 60°).
  `AimCameraSprings.fov` lo suaviza con `FOV_SPRING_HZ = 2,4` y `FOV_SPRING_DAMPING = 1,0`
  (crítico, sin sobreimpulso): la respuesta al escalón es monótona. Agacharse añade
  `crouch_fov_offset_rad` (−4° a 60° escalado con el FOV base, según `Crouching.weight`) con su
  propio `crouch_fov` crítico a 1,8 Hz antes del muelle final; se anula con la mira abierta.
  La cámara clásica de conducción usa el mismo muelle para su FOV.
- **Blur radial al aterrizar**: en `collect_driving_cues`, con `impact = (-min_vy).clamp(1,5,
  12,0)` se calcula `harsh = ((impact − 3,5) / 8,5).clamp(0,1)`; si `harsh > 0` se lanza un
  `RadialBlur` de `0,30 · harsh` durante 0,3 s: nada en aterrizajes suaves (< 3,5 m/s), ~0,15 a
  mitad y 0,30 al máximo. Respeta `Sacudida`, `OC_FEEL=0` y la calidad (taps del shader).

## Desenfoque del personaje al apuntar

Al apuntar con un arma normal en tercera persona el personaje se ve desenfocado de verdad (no
oculto), con la silueta suavizada/fundida; en cadera se ve nítido y con la mira del francotirador
no se aplica (el cuerpo ya se oculta).

- **Pase de render** (`crates/city_render/src/character_blur.{rs,wesl}`): componente `CharacterBlur`
  en la `MainCamera` con uniforme `params = (strength 0..1, radius_px a 1080p, aspect, alto_px)` y
  `flags = (lite, alta, _, _)`. Nodo propio en `Core3dSystems::PostProcess`, después de `FeelPostFx`,
  antes de `RifleScope` y de `tonemapping`, con bind group de textura de pantalla + sampler + textura de máscara +
  uniform buffer. El shader suaviza la máscara (3×3, `smoothstep(0.02, 0.55)`), muestrea la pantalla
  con espiral áurea de 4 (calidad Baja, `lite`) / 8 (Media) / 12 (Alta) taps y mezcla
  `mix(screen, blurred, mask)`; añade un leve desaturado (0,30·strength) y oscurecido
  (0,16·strength) para que el cuerpo no tire la vista.
- **Radio**: a ADS completo 10 / 12 / 14 px a 1080p según calidad (`ADS_BLUR_RADIUS_*_PX`), circular
  en píxeles; escalado por `strength` y por `height/1080`. Debe verse claramente (no invisible).
- **Máscara** (`gameplay/protagonista/src/ads_blur.rs`): cámara `AdsMaskCamera` (orden −1,
  `is_active` solo mientras el efecto está activo, capa de render 1, sin tonemapping/efectos,
  limpia a transparente) que pinta la silueta del jugador en una imagen RGBA8 a media resolución
  (se rehace en resize) y copia cada fotograma `Transform` y `Projection` de la `MainCamera`.
  La `MainCamera` ve las capas 0 y 1; `tag_player_meshes` pone `RenderLayers::from_layers(&[0, 1])`
  en todas las mallas colgadas de `PlayerVisualRoot` (y sus materiales pasan a
  `OpaqueRendererMethod::Forward` para que la cámara de máscara los dibuje aunque el juego use el
  paso diferido). La imagen se comparte con el render por `CharacterBlurMask`.
- **Control**: `blur_strength()` = `GripState::aim_weight()` (muelle ya suavizado) × 1,0; se anula
  siempre con el francotirador (nunca coincide con `RifleScope`), con `ScopeView.active ||
  frame.active || frame.hide_body`, conduciendo o fuera de tercera persona. Con
  `strength <= 0.01` se quita `CharacterBlur` de la cámara y la máscara queda
  `is_active = false` (coste cero). `step_ads_blur` corre en `PostUpdate`, después de
  `feel::apply_camera` y antes de `TransformSystems::Propagate`.

## Controles y variables

| Tecla o variable | Qué hace |
| --- | --- |
| `C` / `B` (mando) (a pie) | Agacharse: 1,2 m/s, sin correr ni saltar, cámara −0,45 m, viñeta de postura (~0,08) y FOV −4° suaves; transición de ~0,4 s (6 Hz); se levanta al conducir o en cámara libre |
| Mayús / `LB` (mando) (a pie) | Correr con armado (`0,18 s`), compromiso (`0,28 s`) y rampa smoothstep (`0,55 s` subir / `0,45 s` bajar); un toque corto no dispara la acción |
| `X` a pie / `R3` (mando) | Cambiar el hombro de apuntado (izquierdo ↔ derecho), con muelle `FloatSpring` y guardado en `hombro_derecho`; al volante `X` sigue siendo la radio |
| `1`–`4` / `5` / `T` | Armas: lanzamisiles, rifle, pistola, francotirador (con mira) / manos vacías / recargar. En mando: cruceta izquierda/derecha cicla las armas poseídas, cruceta abajo deja las manos vacías (sin visor) y `X` (Oeste) recarga |
| `K` / ajustes de sacudida / `OC_SACUDIDA=0` | Enciende o apaga la sacudida de cámara (unificado con `CameraShake`); también apaga el rumor de velocidad y su vibración de mando |
| `J` | Recorre los presets de prueba (`heavy_hit`, `recoil`, `explosion`, `dash_blur`, `landing`, `heavy_shotgun`, `concussion`, `punch`, `shockwave`) con aviso en pantalla |
| `U` | Lanza una onda de choque física con anillo 5 m delante del jugador |
| `OC_FEEL=0` | Apaga todo el paquete (incluido el rumor de velocidad en cámara y mando) |
| `OC_FEEL_HAPTICS=0` | Apaga la vibración de mando (incluido el rumor continuo de alta velocidad) |
| `OC_REDUCE_FLASHES=1` | Reduce la intensidad de los destellos de pantalla (accesibilidad) |
| `OC_MANDO_DEMO=1` | Inyecta entradas sintéticas de mando por el mismo `Gamepad`/mapeo que uno real (deadzone, gatillos, botones), para probar o grabar sin hardware |
| `OC_FEEL_BLOOM=0` | Apaga la dispersión de tiro por ráfaga |
| Ajustes → Cámara de acción / Intensidad | Enciende/apaga la cámara de acción y elige Suave/Normal/Marcada (la intensidad también escala el rumor de alta velocidad; apagada no hay rumor) |
| Ajustes → Campo de visión (FOV) / `"fov"` / `OC_FOV=60..110` | FOV vertical a pie (grados, pasos de 5°, por defecto 60°); el boost al correr y el estrechamiento al agacharse escalan con él |
| `OC_CAMARA_ACCION=0`, `OC_CAMARA_INTENSIDAD=suave\|normal\|marcada` | Fija la cámara de acción para ese arranque |
| `OC_PRUEBA=feel OC_TITULO=0` | Ejecuta la prueba automática completa: deja `logs/feel.txt` y `logs/feel-*.png` y sale |
| `OC_PRUEBA=scope OC_TITULO=0` | Prueba la mira del francotirador, zoom, lente al 33 %, HUD oculta/restaurada, patada, viñetas ADS/agachado y blur radial; deja `logs/scope.txt`, `logs/scope-*.png` y `logs/showcase-*.png` y sale |
| `OC_PRUEBA=crosshair OC_TITULO=0` | Prueba la mira CS (cadera/ADS/recarga/hitmarker) y las capturas de cadera nítida y ADS con el personaje desenfocado; deja `logs/crosshair.txt` y `logs/crosshair-*.png` |

Desde código, o bien `Commands` con mensajes `TriggerFeelPreset { name, pos, intensity }` y
`TriggerFeelCue { cue }`, o directamente `ResMut<Feel>` llamando a sus métodos (`add_trauma`,
`trigger_hitstop`, `play_feedback_cue`, `play_haptic_cue`, etc.).

## Cues conectados hoy en el juego

- Disparos del jugador (`ShotFired` con `from = None`): retroceso, sacudida y FOV por arma
  (pistola, rifle, lanzamisiles y francotirador) más patrón de haptics; con cooldown para no saturar.
  El francotirador escala su vibración de pantalla, retroceso de cámara, golpe de FOV y dispersión
  lateral con el daño de la bala (`sniper_shot_feedback` / `sniper_damage_scale`, referencia 72:
  trauma 0,44, retroceso 0,072 rad, FOV −3,8°; acotado 0,25–2,5× y seguro con daños inválidos).
- Apuntado y postura: viñeta ADS (0,28) que se cancela con la mira activa y desenfoque visible
  del personaje (`CharacterBlur`, ver arriba), y viñeta de agachado (0,08) desde
  `Crouching.weight`; ambas se suman al resto de viñetas.
- Explosiones (`Explosion`): trauma, FOV, empuje radial con desenfoque, giro/daño direccional y
  conmoción auditiva según cercanía (el daño estructural y físico de la explosión sigue en `blast.rs`).
- Golpes del jugador (`Punched`): hitstop breve, trauma y haptics (más fuerte si tumba al objetivo).
- Impactos de bala propios (`BulletHit` tras disparo reciente): hitstop muy corto con cooldown.
- Daño al jugador (`PlayerHurt.source`): el arco rojo y el giro de flinch apuntan al origen real
  (`PlayerHurt` lleva `source: Option<Vec3>` rellenado por disparos, puñetazos y escombros), además
  de flash/viñeta, trauma y haptics.
- Retroceso del arma: muelles `FloatSpring` de empuje en Z y subida de boca sobre el modelo del arma
  y las manos (por IK). Dispersión de ráfaga opcional (`FeelBloom`, máximo 1,6° en disco, decae rápido;
  `OC_FEEL_BLOOM=0` la apaga).
- Apuntado (ADS): el peso del arma, la transición de cámara (FOV, distancia y hombro), el
  desenfoque y la viñeta los mueven el mismo `FloatSpring` crítico (2,4 Hz, amortiguación 1,0):
  una transición monótona sin escalones ni rebote. La cámara pasa al hombro izquierdo/arriba
  (−0,75, 0,525) a 1,8 m y FOV 0,68 rad (~39°); `X` (a pie) o `R3` (mando) lo cambia al hombro
  derecho (+0,75, 0,525) con el mismo muelle y guarda el lado (`hombro_derecho`). El lanzamisiles
  usa (−0,85, 0,18), 3,05 m y 0,90 rad, también espejado.
- Conducción: golpe de nitro al arrancar (FOV + blur radial breve), microimpulso de cambio de marcha,
  vibración leve de neumáticos en derrape (`drift`), compresión de suspensión al aterrizar de un salto
  (con `grounded` y velocidad vertical; si la caída supera 3,5 m/s añade blur radial 0..0,30 según la
  dureza), golpes/baches (`Bump`), rumor continuo de alta velocidad
  (cámara en la cámara de acción y haptics en el mando), viñeta de velocidad que crece con la
  velocidad normalizada por la máxima del coche (`driving_speed_vignette`, suavizada a 2,5 Hz) y
  pulso de entrada de la cámara lenta `C` con curva `AnticipationDip`.
- Choques del coche que conduces (`CollisionStart` por encima de 5 m/s, con cooldown) y piezas que caen:
  las grandes generan un `Shockwave` (con anillo color polvo) cuyo frente sacude la cámara al llegar,
  con guarda anti-duplicado que no vuelve a empujar cuerpos dentro del radio de una `Explosion` reciente
  de `blast.rs`.
- Cámara en interiores: el desplazamiento posicional de la cámara se barre con `cast_shape_predicate`
  (esfera de 12 cm, ignorando jugador, peatones y cámara) para que los empujes no atraviesen paredes.
- Carga de partida (`LoadGameRequest`, F9 o menú): reinicia `FeelRuntime` y el reloj a 1,0.

## Pruebas

- `cargo test -p city_feel`: comprobaciones numéricas de referencia, curvas, muelles
  independientes de FPS, prioridad de hitstop y tokens, cooldown, post-FX, haptics, ondas,
  viñeta de velocidad que se suma a postura/ADS y se limpia, y
  cámara de acción de conducción (FOV, frenada suave sin sobreimpulso, retraso longitudinal al
  acelerar acotado y recuperado, derrape, cambios de marcha, intensidad, FPS y
  rumor de velocidad: umbral 50→88 % de la velocidad máxima, coches con distinta punta, suelo/aire,
  sacudida e intensidades). También la lente al 33 % (`lens_radius_for_area`) a 16:9, 4:3 y 21:9.
- `cargo test -p city_physics`: `MoveBlend`/`speed_scale_blended` continuo y `feed_character` con
  o sin componente.
- `cargo test -p gameplay --lib`: sprint (toque corto, armado, compromiso, rampa monótona sin
  saltos, cancelación por apuntar/agacharse/conducir/cámara libre y re-armado), muelle crítico
  único del apuntado/cámara (FOV, distancia y hombro monótonos y sincronizados), FOV de agacharse
  y boost escalado con el FOV base, `Settings.fov` (rango/roundtrip/almacenaje), viñeta ADS 0,28
  y viñeta de velocidad en coche (monótona, umbral, escala con la máxima e integración),
  mutación in situ de `RifleScope`/`FeelPostFx`/`CharacterBlur` sin reinserciones cada fotograma,
  `blur_strength`/`CharacterBlur` según `aim_weight` y `ScopeView`, capas y materiales del jugador,
  y la HUD oculta/restaurada con la mira.
- `cargo test -p city_app --lib feel`: restauración limpia de cámara, composición del reloj,
  inserción/eliminación del material post-FX, paso bajo de conmoción (bypass transparente y atenuación)
  y envolvente de haptics de alta velocidad (cero bajo el umbral, en el aire o sin cámara de acción;
  positivo a alta velocidad).
- `OC_PRUEBA=feel OC_TITULO=0 ./target/release/open-city`: verificación en juego real con capturas.
- `OC_PRUEBA=scope OC_TITULO=0 ./target/release/open-city`: verificación en juego real de la mira
  del francotirador, zoom con rueda, lente al 33 %, HUD oculta/restaurada, patada de disparo,
  viñetas ADS/agachado y blur radial.
- `OC_PRUEBA=crosshair OC_TITULO=0 ./target/release/open-city`: cadera nítida y ADS con el
  personaje desenfocado, además de la mira CS.
