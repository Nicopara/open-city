# Game feel (`city_feel`) y mira CS:GO (`city_crosshair`): cómo funcionan

Guía de las dos piezas de juego más "de sensación" de Open City. Las dos están separadas en un
**núcleo puro sin Bevy** que calcula el estado y devuelve valores; el juego (Bevy + Avian + render +
rodio) se encarga de aplicar esos valores. Esto permite probarlas numéricamente y reutilizarlas
desde otro motor o desde un proyecto externo.

Documentos hermanos, con más detalle de integración: [`FEEL.md`](FEEL.md) y
[`MIRA.md`](MIRA.md).

---

## 0. Mapa general

| Pieza | Crate / archivos | Dependencias | Responsabilidad |
| --- | --- | --- | --- |
| Núcleo de game feel | `gameplay/sensaciones` | Solo `glam` | `FeelRuntime`: trauma², hitstop, cámara lenta, tono de audio, muelles, curvas, feedbacks temporizados, haptics y ondas de choque; `DriveCamera`: cámara de acción de conducción (freno suave, FOV lento y retraso longitudinal) |
| Aceleración con compromiso | `crates/city_physics/src/character.rs`, `gameplay/protagonista/src/player.rs` | Avian/Tnua, Bevy | `MoveBlend { run, crouch }`, `speed_scale_blended`, `Sprint` (armado/compromiso/rampa) y FOV crítico lento |
| Adaptador Bevy de Feel | `gameplay/protagonista/src/feel.rs`, `player.rs` | Bevy, Avian, `city_feel` | `FeelPlugin`, `Feel`, colección de eventos del juego, cámara (a pie, ADS y cámara de acción al conducir), post-FX, sonido, vibración y prueba `OC_PRUEBA=feel` |
| Post-FX de Feel | `crates/city_render/src/feel_postfx.{rs,wesl}` | `FullscreenMaterial` de Bevy | Shader de blur radial, aberración cromática, viñeta, flash y arco direccional |
| Desenfoque del personaje al apuntar | `crates/city_render/src/character_blur.{rs,wesl}` | Pase de render propio | `CharacterBlur` + textura de máscara: blur en espiral áurea con desaturado/oscurizado proporcional |
| Cámara de máscara y control del desenfoque | `gameplay/protagonista/src/ads_blur.rs` | Bevy, `city_render` | `AdsMaskCamera` (capa 1, media resolución), `CharacterBlurMask`, capas/materiales del jugador y `step_ads_blur` regido por `aim_weight` |
| Núcleo de la mira | `gameplay/mira` | Ninguna | Formas, paleta, apertura dinámica, hitmarker, resolución y síntesis del tick |
| Shader de la mira | `crates/city_render/src/reticle.{rs,wesl}` | `UiMaterial` de Bevy | `ReticleMaterial` + SDF WESL para cruz, punto, formas, borde e hitmarker |
| Adaptador Bevy de la mira | `gameplay/protagonista/src/crosshair.rs` | Bevy, Avian, `city_crosshair`, `city_render` | `CrosshairPlugin`: nodo UI único, visibilidad ADS, objetivos, hitmarker, tick, ajustes y teclas `O`/`N` |
| Ajustes y menú | `crates/city_app/src/settings.rs`, `menu.rs`, `menu_view.rs` | Bevy | Filas de Ajustes y persistencia en `ajustes.json` |
| Prueba en juego de la mira | `crates/city_app/src/prueba_crosshair.rs` | Bevy | `OC_PRUEBA=crosshair`: comprueba el shader real y deja capturas/log |
| Núcleo de la mira del francotirador | `gameplay/sensaciones/src/scope.rs` | Solo `glam` | `ScopeSpec`, `ScopeState`, `ScopeFrame`, muelles armónicos, FOV/zoom/sensibilidad, `should_be_scoped`, patada de disparo, lente al 33 % (`MAX_ZOOM_LENS_AREA`, `lens_radius_for_area`) |
| Shader del visor | `crates/city_render/src/rifle_scope.{rs,wesl}` | `FullscreenMaterial` de Bevy | `RifleScope` (uniforms `a/b/c`), bisel, iris, lente, retícula y cruz roja; modo `lite` en calidad Baja |
| Plugin de la mira del francotirador | `gameplay/protagonista/src/scope.rs` | Bevy, `city_feel`, `city_render` | `ScopePlugin`, `ScopeView`, `update_scope`, `sync_scope`, `HudRoot` y `hide_hud_when_scoped` |
| Prueba del francotirador | `crates/city_app/src/prueba_scope.rs` | Bevy | `OC_PRUEBA=scope`: abrir/cerrar mira, zoom con rueda, disparo, viñetas y capturas |

Idea clave: **ningún núcleo puro conoce Bevy, el reloj del sistema, ficheros ni variables de
entorno**. Todo entra por parámetros (`dt`, `CameraBasis`, eventos) y sale por valores.

```text
             city_crosshair (puro)                 city_feel (puro)
             ┌──────────────────────┐              ┌──────────────────────────┐
 eventos ──► │ spread + hitmarker   │   eventos ──►│ FeelRuntime::step()      │
 del juego   │ resolve() → frame    │   del juego  │ → FeelStepOutput          │
             └──────────┬───────────┘              └────────────┬─────────────┘
                        │ ReticleFrame                          │ valores
                        ▼                                       ▼
             city_render: reticle.wesl              cámara, post-FX, audio, haptics,
             (MaterialNode, SDF)                    reloj, ondas de choque (Bevy/Avian)
```

---

## 1. Feel: el núcleo `city_feel`

### 1.1 Contrato de uso

`city_feel` expone un estado por mundo, `FeelRuntime`, y se usa siempre igual:

```rust
use city_feel::{CameraBasis, FeedbackCue, FeelRuntime};

let mut feel = FeelRuntime::new();
let basis = CameraBasis::default();          // pose/lente actual de la cámara

feel.play_feedback_cue(&FeedbackCue::heavy_shotgun()); // o trigger_preset(), add_trauma()...
let out = feel.step(1.0 / 60.0, &basis);     // dt sin escalar del fotograma
// out.camera, out.postfx, out.time_scale, out.audio_pitch_scale, out.haptic_*...
```

`step(unscaled_dt, &CameraBasis)` hace todo el cálculo del fotograma y devuelve
`FeelStepOutput`. El motor que lo llama debe aplicar la salida; `city_feel` no toca nada por su
cuenta. `unscaled_dt` se limita internamente a `0.05 s` para evitar saltos enormes.

### 1.2 Qué hay dentro de `FeelRuntime::step`

1. **Feedbacks activos**: avanzan los runners temporizados (con retardo, duración, curva,
   probabilidad, cooldown y atenuación por distancia). Cada runner va acumulando su contribución
   en los canales (`fov_kick`, `radial_kick`, `upwards_kick`, blur, trauma, flash, flinch...).
   El tiempo de un runner puede ser escalado o sin escalar (`unscaled_time`).
2. **Hitstop y cámara lenta**: el hitstop activo congela el tiempo escalado; la cámara lenta mezcla
   `slowmo_current` hacia `slowmo_target` con `blend_speed`. Encima se aplica la pila de tokens
   `TimeScale` con prioridad; gana el token de mayor prioridad (y, a igualdad, la escala más baja).
   La escala efectiva se limita a `0.005..2.0`.
3. **Trauma de cámara**: la sacudida es proporcional al **trauma al cuadrado** (`trauma²`). El
   trauma decae con el tiempo y se convierte en offsets de posición y giro mezclando senos no
   periódicos con semillas distintas.
4. **Muelles**: FOV y retroceso (`recoil_pitch/yaw`) usan muelles semi-implícitos; el
   amortiguamiento y la rigidez están fijados al comportamiento del juego. Para pesos de apuntado
   (ADS) y del arma se usa `FloatSpring`, un muelle amortiguado en **forma cerrada** (exacto para
   cualquier `dt`, independiente de los FPS).
5. **Haptics**: temporizador continuo + cola de pulsos programados + rumor ambiente opcional
   (`set_ambient_haptics`, p. ej. la vibración de alta velocidad); los pulsos programados tienen
   prioridad y el rumor se mezcla por máximo sin taparlos. Se aplican límites de frecuencia (25 ms
   global y mínimo por cue) y atenuación por distancia. En el juego los haptics se cortan en
   pausa/menú.
6. **Salida**: `FeelStepOutput` con los valores ya listos para el motor.

### 1.3 `FeelStepOutput`: qué devuelve y quién lo usa

| Campo | Significado | En Open City |
| --- | --- | --- |
| `camera.fov_offset_deg` | Desplazamiento de FOV (grados, limitado `-28..35`) | `Projection` de la `MainCamera` |
| `camera.upwards_offset_m`, `pitch_kick_deg`, `radial_kick_m` | Empuje vertical, cabeceo y desplazamiento radial | `MainCamera` en `PostUpdate` |
| `camera.shake_offset_local`, `shake_{pitch,yaw,roll}_rad` | Sacudida por trauma² | Transform de la cámara |
| `camera.flinch_roll_deg` | Giro por daño direccional | Cámara |
| `recoil_pitch_rad`, `recoil_yaw_rad` | Retroceso acumulado del arma | Modelo del arma/manos por IK |
| `time_scale` | Escala de tiempo efectiva del fotograma | `Time<Virtual>` y `Time<Fixed>` multiplicativos |
| `audio_pitch_scale` | Tono de audio: `clamp(0.45 + 0.55·time_scale, 0.35, 1.5)` | Motor, derrape, zumbido y efectos de un solo uso |
| `haptic_low_freq`, `haptic_high_freq` | Motor grave (`strong`) y agudo (`weak`), 0..1 | `GamepadRumbleRequest` |
| `trigger_resistance` | Resistencia de gatillo calculada | Se conserva en la salida; no se envía al hardware |
| `audio_concussion_cutoff_hz` | Corte del paso bajo de conmoción (20500 Hz = sin filtrar) | `MuffledClip` / `LiveLowPass` en `sound.rs` |
| `postfx` | `FeelPostFxFrame`: blur radial + centro, cromático, viñeta, flash RGBA, daño direccional (fuerza, vector, color) | Uniforme de `FeelPostFx` (`feel_postfx.wesl`) |
| `trauma_01`, `in_hitstop`, `active_runners` | Depuración/telemetría | Panel de telemetría, pruebas |
| `shock_rings`, `take_shock_queries`, `take_shock_impulses` | Ondas de choque activas, consultas y eventos de impulso | `city_app` lanza rayos Avian y aplica impulsos |

### 1.4 Piezas internas

- **`FloatSpring`** (`spring.rs`): muelle con `value` y `velocity`; resuelve las tres ramas
  (subamortiguado, crítico, sobreamortiguado) con fórmulas exactas y `dt` limitado a `0.05`.
  Tiene `reset`, `set`, `impulse` y `step_value` estático. Se usa en el apuntado del arma y de la
  cámara (`AIM_SPRING_HZ = 2.4`, `AIM_SPRING_DAMPING = 1.0`, crítico sin sobreimpulso), en el FOV
  (`FOV_SPRING_HZ/DAMPING` son esas mismas constantes), en el FOV de agacharse
  (`CROUCH_FOV_SPRING_HZ = 1.8`, amortiguación `1.0`, crítico) y en la verificación de FPS.
- **Curvas** (`curves.rs`): 14 curvas analíticas (`FovKick`, `RadialKick`, `UpwardsKick`,
  `RadialBlur`, `OvershootSnap`, `PunchDecay`, `AnticipationDip`, `DoublePulse`, `HitStopFreeze`,
  `RecoilKick`, `EaseOutExpo`, `SineBell`, `ConcussionMuffle`, `SpringDamped`) más
  `CustomCurve` con `BakedCurve` (muestras equiespaciadas).
- **Feedbacks temporizados** (`feedbacks.rs`): `FeelFeedback` con `initial_delay_sec`,
  `duration_sec`, `unscaled_time`, `intensity_multiplier`, `chance`, `cooldown_sec`,
  atenuación por distancia (`att²`), curva y parámetros de muelle. Tipos (`FeelFeedbackKind`):
  - `FovKick`, `RadialKick`, `UpwardsKick`, `RadialBlur`, `CameraShake`, `TimeScale`,
    `ChromaticFlash`, `Haptics`, `Shockwave`, `DirectionalFlinch`, `AudioConcussion`.
  - `FeelSequence` agrupa varios feedbacks con una intensidad común.
  - Presets por nombre en `FeelRuntime::trigger_preset`: `heavy_hit`, `recoil`, `explosion`,
    `dash_blur`, `landing`, `heavy_shotgun`, `concussion`, `punch`, `shockwave`.
- **Haptics** (`haptics.rs`): 22 cues (`HapticCue`: desde `UiHover`, `ShotLight`, `ShotHeavy`,
  `Impact`, `Explosion`, `PunchHit` hasta `LumenLevelUp`), tabla de especificaciones
  (`haptic_spec`), familias `Generic`, `PlayStation` y `Switch` (`build_pad_pattern`), pasos con
  primitiva, retardo, duración, motores y escala. El límite global es 25 ms. Además de los pulsos,
  `FeelRuntime::set_ambient_haptics` fija un rumor continuo suave (motor agudo y grave) que se
  combina por máximo con los pulsos programados sin taparlos y respeta `configure_haptics`.
- **Cámara de acción al conducir** (`drive_cam.rs`): `DriveCamera::step(&DriveCamInput) ->
  DriveCamFrame` con muelles `FloatSpring`. Sin Bevy ni estado global. Modela seguimiento con
  inercia (yaw con retardo y mirada sesgada en curva/derrape), FOV por velocidad + aceleración +
  nitro que se cierra al frenar (muelles lentos: subida `1,5 Hz`, bajada `1,8 Hz`, amortiguación
  `1,0`, también para el tirón de marcha), frenada de servicio que acerca la cámara al coche y
  endurece el seguimiento (no con freno de mano ni en marcha atrás; peso en muelle `1,2 Hz`/`0,95`,
  `follow_hz` con `0,6·brake_v` y tope `3,2`, distancia `2,2 Hz`/`0,9` en ambos sentidos, ~1 s sin
  sobreimpulso), retraso longitudinal al acelerar (`DriveCamFrame::lag_m`, muelle `1,3 Hz`/`0,9`,
  `0..LAG_MAX_M = 1,4 m`, objetivo `LAG_MAX_M·clamp(gain·accel_ms2/8,0,1)` solo con aceleración
  positiva, reset en primer fotograma/salto grande), altura/lateral/roll acotados y pulso breve
  de vibración y FOV al cambiar de marcha (escalado por RPM/carga). La intensidad se elige con
  `DriveCamIntensity` (`Soft`, `Normal`, `Marked`) y las vibraciones respetan `shake_enabled`.
  El **rumor de alta velocidad** usa la envolvente `speed_rumble_envelope` (expuesta en
  `DriveCamFrame::speed_rumble`): empieza al 50 % de la velocidad máxima del coche
  (`SPEED_RUMBLE_START = 0,50`), sube con smoothstep hasta el máximo al 88 %
  (`SPEED_RUMBLE_FULL = 0,88`) y es 0 por debajo y en el aire (`grounded = false`), se corta al
  saltar y vuelve con suavidad al aterrizar. Se suma en pitch/roll/guiñada con capas no periódicas
  (~23/31/43, 29/37/47 y 21/35 Hz con modulación lenta; pico Normal ≈ ±0,18° de pitch, ±0,13° de
  roll y ±0,09° de guiñada, Suave ≈ ×0,6, Marcada ≈ ×1,3) y un micro-jitter vertical muy leve en
  `focus_y_m` (~±5 mm), sin tapar cambios de marcha, derrape, baches ni aterrizajes. Se apaga con
  `Sacudida` (`K` / ajuste / `OC_SACUDIDA=0`), Cámara de acción = No o `OC_FEEL=0`. La altura del
  foco (`focus_y_m`) lleva además un **muelle vertical independiente** (2,6 Hz, amortiguación 0,72,
  retraso máximo ±0,85 m) que absorbe badenes, saltos y aterrizajes, y adapta la inclinación
  parcialmente a la pendiente del terreno y al cabeceo/balanceo del coche (pitch 0,28·terreno +
  0,20·coche; roll 0,16·terreno + 0,22·coche, con topes). En el aire la pendiente del terreno no
  cuenta.
- **Explosión y ondas de choque** (`blast.rs` + `runtime.rs`):
  - `eval_sphere_blast_batch` calcula impulsos radiales con caída `t²` dentro de un radio y
    `compute_falloff` / `radius_falloff` / `probe_height_offsets` (`[0.15, 0.65, 1.25] m`) para
    sondas.
  - Una `Shockwave` expande un frente a `speed_mps`; `attach_shockwave_candidates` recibe los
    candidatos, `take_shock_queries` devuelve las consultas a lanzar contra la física (el motor
    hace los rayos de línea de vista), `take_shock_impulses` devuelve los impulsos al cruzar cada
    cuerpo y `shock_rings` da los anillos visuales. Si el frente cruza la cámara, aplica trauma y
    conmoción.

### 1.5 Usarlo como pieza aislada desde fuera

`city_feel` se puede llamar desde un proyecto Cargo externo. Dependencia por ruta o git:

```toml
[dependencies]
city_feel = { path = "../open-city/gameplay/sensaciones" }
glam = "0.33"
```

Ejemplo mínimo compilado y ejecutado fuera del workspace:

```rust
use city_feel::{CameraBasis, FeedbackCue, FeelRuntime, FloatSpring};

fn main() {
    let mut feel = FeelRuntime::new();
    let basis = CameraBasis::default();

    feel.play_feedback_cue(&FeedbackCue::heavy_shotgun());
    let out = feel.step(1.0 / 60.0, &basis);
    println!(
        "hitstop={} time_scale={:.2} audio_pitch={:.2} trauma={:.2}",
        out.in_hitstop, out.time_scale, out.audio_pitch_scale, out.trauma_01
    );

    let mut spring = FloatSpring::new(0.0);
    for _ in 0..300 {
        spring.step(1.0, 5.0, 0.7, 1.0 / 60.0);
    }
    assert!((spring.value - 1.0).abs() < 1e-2);
}
```

Salida observada en esa prueba externa: `hitstop=true time_scale=0.04 audio_pitch=0.47`,
`trauma_peak=0.78`, `spring=1.000`.

La cámara de acción también se puede usar desde fuera: se construye un `DriveCamera`, se rellena
`DriveCamInput` con el estado del coche/mandos y se aplica el `DriveCamFrame` resultante (la
colisión de cámara y la órbita del ratón quedan en el llamador).

Bucle típico en cualquier motor:

1. Traducir eventos del juego a llamadas: `play_feedback_cue(&FeedbackCue { ... })`,
   `trigger_preset("explosion", pos, intensidad)`, `add_trauma(0.4)`,
   `trigger_hitstop(0.04, 0.1)`, `set_slowmo(0.4, 8.0)`, `play_feedback(FeelFeedback::new(...))`,
   `play_sequence(&mut FeelSequence)`, `play_haptic_cue(...)`, `trigger_shockwave_at(...)`.
2. Una vez por fotograma: construir `CameraBasis` con la pose y FOV reales de la cámara y llamar a
   `feel.step(dt, &basis)`.
3. Aplicar los campos de `FeelStepOutput` a cámara, post-FX, audio, haptics, reloj y física.

Rotura de dependencias si se quiere copiar fuera del repo o publicar:

- El `Cargo.toml` usa `workspace = true` para versión, edición, licencia, `publish` y `glam`.
  Como dependencia por ruta o git funciona tal cual (Cargo lee el workspace de origen); si se copia
  la carpeta sola hay que poner los valores explícitos (`version = "0.1.0"`, `edition = "2024"`,
  `license = "MIT OR Apache-2.0"`, `publish = true` si aplica y `glam = "0.33"`).
- `publish = false` en el workspace: no está publicado en crates.io.
- `city_feel` da **valores**, no render, sonido ni física. El post-FX (`feel_postfx.wesl`), el
  filtro de audio (`MuffledClip`/`LiveLowPass`), la vibración de mando y los rayos de las ondas viven
  en `city_app`/`city_render` y el consumidor externo debe poner su propia capa de aplicación.
- No usa reloj del sistema ni estado global mutable: dos `FeelRuntime` en el mismo proceso son
  independientes y el resultado es determinista para la misma secuencia de `dt` y llamadas.

### 1.6 Cómo se integra en Open City

`FeelPlugin` crea el recurso `Feel { runtime, last, enabled }` y conecta los eventos del juego:

- Escucha `ShotFired`, `Explosion`, `BulletHit`, `Punched`, `PlayerHurt`, `RubbleHit`,
  `CollisionStart`, `Bump` y `LoadGameRequest`. También acepta mensajes
  `TriggerFeelPreset { name, pos, intensity }` y `TriggerFeelCue { cue }` para que otros módulos
  pidan efectos sin depender del recurso `Feel`.
- Sistemas de `Update` (en cadena): recoger cues de combate/conducción/explosiones, reset al
  cargar partida, recibir peticiones, atajos de prueba, `step_feel`, aplicar el reloj y sincronizar
  `SoundBank`.
- Sistemas de `PostUpdate`: aplicar cámara antes de propagar transforms, sincronizar el material
  post-FX, zumbido de oído, aplicar haptics (cortándolos en pausa/menú) y sincronizar anillos de
  onda.
- Controles y variables: `K`/`OC_SACUDIDA=0` (sacudida; también apaga el rumor de velocidad),
  `J` (recorre presets), `U` (onda de choque física), `OC_FEEL=0` (apaga el paquete, incluido el
  rumor), `OC_FEEL_HAPTICS=0` (apaga la vibración de mando, incluido el rumor continuo),
  `OC_REDUCE_FLASHES=1`, `OC_FEEL_BLOOM=0`, `OC_PRUEBA=feel OC_TITULO=0` (prueba automática en
  juego real).

Cámara de acción en el juego: `player.rs` la usa en la rama de conducción de `third_person_camera`
cuando `settings.action_camera` (y Feel) está activo; le pasa la altura del coche, su cabeceo y
balanceo y la pendiente del terreno (`city::up`), y usa `focus_y_m` como pivote vertical suavizado.
Conserva la órbita con ratón (que vuelve sola tras ~0,85 s), el zoom con rueda, la colisión con
`Obstacles::place` y `see_through`. Se apaga en
Ajustes → **Cámara de acción** (Sí/No) o con `OC_CAMARA_ACCION=0`, y la intensidad se elige entre
Suave / Normal / Marcada (`OC_CAMARA_INTENSIDAD=...`); `OC_FEEL=0` también vuelve a la cámara
clásica. Al apagarla se usa la cámara de conducción clásica. El FOV sostenido del nitro lo lleva la
cámara de acción; Feel mantiene su trauma, blur radial y haptics de entrada, y añade un pulso corto
de haptics al cambiar de marcha.

El **rumor de alta velocidad del mando** usa la misma envolvente (`speed_rumble_envelope`) con un
rumor continuo suave: motor agudo 0,12·envolvente y grave 0,07·envolvente (escalados por la
intensidad ×0,6 Suave / ×1,3 Marcada; ~0,08–0,14 y ~0,04–0,08 en el pico). Solo está activo con
Cámara de acción activa, coche en el suelo y haptics activados; respeta `OC_FEEL_HAPTICS=0`, el
ajuste de haptics de Feel (`configure_haptics`) y la pausa/menú (`apply_haptics` envía `Stop`), y se
mezcla por máximo con los pulsos de nitro/cambio/derrape/aterrizaje sin taparlos. Pruebas: en
`city_app/Feel` la envolvente de haptics da 0 bajo el umbral, en el aire o con Cámara de acción =
No, y positivo a alta velocidad; en `city_feel` se prueban umbral 50→88 %, progresión, intensidades,
suelo/aire, sacudida, coches con distinta velocidad máxima y FPS.

Cues conectados en el juego: disparos (retroceso, sacudida, FOV, haptics), explosiones (trauma,
FOV, empuje radial, blur, flinch, conmoción), golpes, impactos de bala propios, daño recibido con
origen (`PlayerHurt.source`), retroceso del arma con muelles, apuntado con `FloatSpring`,
conducción (nitro, marchas, derrape, aterrizaje, baches, rumor continuo de alta velocidad en cámara
y mando, cámara lenta `C`), choques/piezas que caen, cámara interior barrida contra paredes y reset
al cargar partida.

---

## 2. Crosshairs: la mira CS:GO nativa

### 2.1 Piezas y filosofía

- **`gameplay/mira`** (sin dependencias): toda la lógica de la mira en tipos puros.
  No sabe nada de Bevy, de ventanas ni de ECS.
  - `ReticleStyle` define la forma (cruz, punto, anillo, estrella, chevrones, corchetes), `gap`,
    `arm_length`, `thickness`, `dot_radius`, borde, colores de relleno/objetivo/hitmarker y colores
    de golpe. El estilo `csgo()` es una cruz fina de 4 brazos (`gap = 2.5`, `arm_length = 9.0`,
    `thickness = 1.8`, `dot_radius = 1.6`, `outline_width = 1.3`, sin punto central).
  - `CrosshairSpread` calcula la apertura; `HitMarker` la cuenta atrás del golpe;
    `ReticleColors` define 8 presets; `resolve()` convierte estado + estilo + ajustes en un
    `ReticleFrame`; `tick_samples()` sintetiza el sonido del tick.
  - `resolution_scale(height)` = `clamp(height / 1080, 0.5, 3.0)`: los tamaños están en píxeles
    de referencia a 1080 líneas.
- **`crates/city_render/src/reticle.{rs,wesl}`**: un `MaterialNode<ReticleMaterial>` con shader
  WESL que dibuja la forma por distancia con signo (SDF), sin texturas ni CEF. El antialiasing es
  de un píxel de pantalla usando `1 / scale` en el uniforme (sin `fwidth()`). El borde oscuro se
  crece hacia fuera y el hitmarker se dibuja en el mismo shader.
- **`gameplay/protagonista/src/crosshair.rs`**: `CrosshairPlugin` crea un único nodo centrado
  (`GlobalZIndex(100)`) y lo actualiza en `PostUpdate` antes de `UiSystems::Layout`.

### 2.2 Flujo por fotograma

1. **Mensajes**: `ShotFired` (propio), `BulletHit`, `Punched`, `LoadGameRequest`.
   - `ShotFired` con `from = None` (disparo del jugador) llama a `CrosshairSpread::on_shot` con la
     cadencia del arma (pistola 0.32 s, rifle 0.14 s, lanzamisiles 0.8 s) y guarda el instante
     para atribuir aciertos.
   - `LoadGameRequest` reinicia apertura, hitmarker y cooldown del tick.
2. **Supresión**: la mira se oculta y no procesa aciertos si hay pausa/menú, cámara libre o
   minijuego, o si `OC_HIDE_HUD` está definido. En modo turista no se procesan disparos ni golpes.
3. **Estado del jugador y de la cámara**: lee `Aiming` (lo calcula el arma: ADS con clic derecho o
   `R`, o `GripState.demo`), `GripState` (arma en mano), velocidad horizontal y `airborne` del
   `CharacterController`, `ScopeView` y la cámara `MainCamera`. Si `ScopeView.active` o
   `ScopeView.frame.active` (mira abierta o cerrándose) la mira CS se oculta (`ReticleState.scoped`).
4. **Objetivos**:
   - **Interactuable** (`interactable`): `Counter::takes_e()` activo (puerta, tienda, encargo,
     minijuego).
   - **Persona en rango** (`enemy_in_range`): se lanza un rayo desde la cámara en la dirección de
     puntería con alcance 60 m; si hay física (`SpatialQuery`), el primer impacto (excluyendo al
     jugador) marca el muro más cercano. Si el tramo libre supera 0.5 m, se comprueba si alguna
     persona (`Pedestrian` o `RocketboxPed`) colocada cruza el segmento con
     `people::hits_body` (radio de cuerpo 0.30 m).
   - **Fijado** (`locked`): reservado para un futuro bloqueo de objetivos, de momento `false`.
5. **`resolve()`**: con `ReticleSettings` (modo, borde, color de la paleta) y `ReticleState`
   (armado, apuntando, suprimido, objetivos, apertura, velocidad, aire, hitmarker) calcula
   `ReticleFrame`: visibilidad, forma, `gap`, `arm_length`, grosor, `dot_radius`, colores, borde,
   fuerza/color del hitmarker, `extent`, etc.
6. **Aplicación**: si `frame.shown()` y no está suprimido, el nodo pasa a visible y se actualiza su
   tamaño (`extent * 2`) y el uniforme del material (`reticle_uniform`): geometría, colores
   convertidos de sRGB a lineal y parámetros del hitmarker.

### 2.3 Visibilidad, apertura y modos

- **Solo ADS**: la cruz se ve con `Aiming.0 = true` y el arma armada; en cadera está oculta. El nodo
  se enseña también mientras el hitmarker está vivo aunque la cruz esté oculta (`base_alpha = 0`).
  Con la mira del francotirador abierta o cerrándose (`ReticleState.scoped`) también queda oculta.
- **Hueco** (`gap`) = `style.gap` (2.5 px) + apertura; los brazos tienen
  `arm_length = max(9.0, gap + 6.0)`. El tope de apertura añadida es 24 px, así que el hueco máximo
  es 26.5 px de referencia.
- **Disparo** (`CrosshairSpread`): cada disparo suma `2.6 + interval_s·3.2` limitado a `2.6..5.2`
  px; el acumulado se limita a 24 px. Durante una ráfaga (`since_shot <= grace`, con
  `grace = min(interval·1.25, 0.20 s)`) decae con `tau = 0.42 s`; al soltar el gatillo decae con
  `tau = 0.07 s` y vuelve a la base en ~0.3 s. El mínimo de `bloom_px` se limpia a 0 por debajo de
  0.005.
- **Movimiento**: correr suma hasta 4.5 px a 5 m/s; estar en el aire añade 7.5 px. Solo aplica en
  modo `Dynamic`.
- **Modos** (`ReticleBehaviour`):

| Modo | Clave en `ajustes.json` | Disparo | Movimiento/aire | Dibujo |
| --- | --- | --- | --- | --- |
| Dinámica | `dynamic` | Abre | Abre | Cruz |
| Clásica fija | `classic_static` | No abre | No abre | Cruz |
| Híbrida | `hybrid` | Abre | No abre | Cruz |
| Solo punto | `dot_only` | No aplica | No aplica | Punto central |

La mira está siempre centrada en pantalla: no se mueve con el retroceso de la cámara; el rayo de
puntería sale del centro.

### 2.4 Colores, hitmarker y tick

- **Colores de la cruz**: la paleta tiene 8 presets (en `city_crosshair::colors`):
  `light_blue` (Azul claro), `white` (Blanco), `mint_green` (Verde menta), `sun_yellow`
  (Amarillo sol), `tangerine` (Mandarina), `rose_pink` (Rosa), `cherry_red` (Rojo cereza), `aqua`
  (Agua). El objetivo manda sobre el color elegido: interactuable = blanco; persona en rango = rojo
  salmón; bloqueado = dorado (reservado).
- **Hitmarker**: cuatro trazos diagonales alrededor del centro, con fuerza 1→0. Se dispara con:
  - `BulletHit` cuyo `target` sea una entidad de persona (`Pedestrian`/`RocketboxPed`) y que llegue
    dentro de los 0.35 s posteriores a un `ShotFired` propio. `zone > 2.0` = cabeza (`Headshot`);
    si no, `Normal`. Paredes, fachadas, coches, cajas y props no dan hitmarker.
  - `Punched`: `floored = true` = `Heavy` (derribo); si no, `Normal`. No necesita atribución de
    disparo.
  - Duración: `Normal` 0.20 s (blanco), `Headshot` 0.24 s (dorado), `Heavy` 0.26 s (rojo).
  - Funciona también desde cadera: la cruz no se pinta, pero el hitmarker y el tick sí.
- **Tick**: `tick_samples(kind)` genera un clic de dos parciales con caída exponencial, a 44.1 kHz:
  - `Normal`: 1750 Hz + 2610 Hz, decaimiento 95, mezcla 0.30, duración 0.055 s.
  - `Headshot`: 2350 Hz + 3520 Hz, decaimiento 82, mezcla 0.38, duración 0.070 s.
  - `Heavy`: 1180 Hz + 1770 Hz, decaimiento 70, mezcla 0.42, duración 0.080 s.
  - Límite de un tick cada 28 ms (`HIT_SOUND_RATE_LIMIT_S`). El volumen sale de `SoundBank`
    (`HIT_TICK_GAIN = 0.55`; si no hay banco, 0.4). Con banco, el tick se reproduce como
    `MuffledClip` con el corte de conmoción actual y `OneShotBaseSpeed`, de modo que respeta el
    filtro paso bajo y el tono de Feel (`audio_pitch_scale`).

### 2.5 Controles, ajustes y pruebas

| Entrada | Efecto |
| --- | --- |
| Clic derecho o `R` / `LT` (mando) | Apuntar (ADS); la mira solo se ve así |
| Clic izquierdo / `RT` (mando) | Disparar: abre el hueco y, si acierta a una persona, marca hitmarker + tick |
| `1`–`4` / `5` | Armas: lanzamisiles, rifle, pistola, francotirador / manos vacías. En mando: cruceta izquierda/derecha cicla armas poseídas y abajo deja las manos vacías (sin visor) |
| Rueda / `D-Pad` arriba-abajo | Zoom de cámara en cadera; con el francotirador apuntando, zoom del visor (la cruceta da un escalón por pulsación) |
| `X` a pie / `R3` (mando) | Cambiar de hombro al apuntar (izquierdo ↔ derecho) |
| `O` | Siguiente color de la paleta (aviso en pantalla) |
| `N` | Siguiente modo: Dinámica → Clásica fija → Híbrida → Solo punto |
| Ajustes del menú | Color de la mira, borde oscuro y comportamiento (teclado o ratón) |

Persistencia en `ajustes.json`:

```json
{
  "crosshair_color": "light_blue",
  "crosshair_outline": true,
  "crosshair_style": "dynamic"
}
```

`crosshair_color` acepta la clave o nombre (`light_blue`, `WHITE`, ...) o una posición 0–7;
`crosshair_style` acepta `dynamic`, `classic_static`, `hybrid` o `dot_only`. Los valores ausentes o
inválidos usan los de fábrica; los ficheros antiguos no se rompen. `OC_HIDE_HUD=1` oculta el HUD y
la mira (útil para capturas).

Pruebas:

```sh
cargo test --release -p city_crosshair
cargo test --release -p city_app --lib crosshair
OC_PRUEBA=crosshair OC_TITULO=0 ./target/release/open-city
```

`OC_PRUEBA=crosshair` comprueba en el juego real: oculta en cadera, visible apuntando en reposo,
ráfaga de rifle con hueco abierto, recuperación al soltar, hitmarker + tick desde cadera, cabeza
dorada apuntando y cámara libre tapando la mira. Deja `logs/crosshair.txt` y
`logs/crosshair-*.png`.

---

### 2.6 Mira de francotirador (`WeaponKind::Sniper`)

- **Arma**: `WeaponKind::Sniper` (tecla `4`; `5` deja las manos vacías). Cargador de 5, recarga
  2,2 s, cadencia 1,1 s, bala rápida (600 m/s, gravedad 0,8) y 72 de daño; reutiliza el modelo
  `rifle` de Quaternius con poses/grips calcados del rifle. Dispersión base 0,04°, sonido propio
  `Clip::Sniper`, icono `assets/ui/sniper.png`, 4 huecos en `Ammo` (compatibilidad al leer saves de
  3 huecos, con el francotirador vacío) y compra en la armería (900 $ con 15 balas; 150 $ por 10).
  `WeaponKind::scope_spec()` devuelve `Some(ScopeSpec { shot_damage: bullet_damage().unwrap_or(72.0),
  ..Default::default() })` solo para el francotirador: el daño del arma escala la patada.
- **Reglas puras** (`city_feel::scope`, 17 tests): `ScopeSpec` (FOV amplio 50°, estrecho 22°,
  radios 0,23/0,432, pluma 0,20, viñeta 1,0, paso de zoom 0,12, kick de iris 0,12, kick de cruz
  0,75, muelle de cruz 240/16, `shot_damage = 72`, `heavy=false`), `ScopeState` (iris, opacidad de
  viñeta, zoom, escala de cruz, *eyebox* y muelles) y `ScopeFrame` (estado visible, radios,
  opacidad, eyebox, defocus, iris, escala de cruz, `zoom_norm`, `target_fov_deg`, `hide_body`).
  Funciones: `step_harmonic_spring` (analítica exacta), `exp_interp_to`, `target_fov`, `step_zoom`,
  `look_sensitivity_scale` (`tan(cur/2)/tan(ref/2)` acotado), `should_be_scoped`,
  `trigger_shot_kick`, `step_scope`, `MAX_ZOOM_LENS_AREA = 0,33` y
  `lens_radius_for_area(area, aspect)`: a máximo zoom la lente ocupa el 33 % de la superficie de
  pantalla en cualquier aspecto (radio `r` con `π·(r·portrait_fit)²/aspect = area`, ≈0,432 a 16:9,
  ≈0,374 a 4:3, ≈0,495 a 21:9). `ScopeView.active` es la condición lógica de apuntado;
  `ScopeView.frame.active` es que el visor esté visible (aún cerrándose).
- **Retroceso escalado con el daño**: `damage_scale(d) = clamp(d/72, 0,25, 2,5)` (1 si `d` no es
  finito o ≤ 0), `recoil_gain(d) = 1,6 · damage_scale` y
  `recoil_recovery(d) = 1 + 0,5 · damage_scale`. `trigger_shot_kick` multiplica los impulsos de
  iris, zoom, cruz y *eyebox* por `recoil_gain` (topes de velocidad subidos para no recortar el
  golpe) y `step_scope` alarga los muelles de la cruz (`rigidez/f²`, `amortiguación/f`) y del
  *eyebox* por `recoil_recovery` (a 72: impulso 1,6× y recuperación 1,5×; a 144: 3,2× y 2,0×; la
  apertura y el zoom normales no se hacen más lentos).
- **Shader y material** (`city_render/src/rifle_scope.{rs,wesl}`): `RifleScope` es un
  `FullscreenMaterial` con uniforms `a = (center.x, center.y, aspect, inner_radius)`,
  `b = (outer_radius, vignette_opacity, eyebox_x, eyebox_y)` y
  `c = (signed_defocus, iris, cross_scale, lite)`. Dibuja bisel negro, pupila/iris con resorte
  (entra desde fuera de la pantalla cerrando hasta la lente, igual que sale pero al revés),
  tubo, lente con distorsión y aberración cromática, retícula negra dinámica y cruz roja central;
  se ordena después de `FeelPostFx` y antes de `tonemapping`. En calidad Baja usa el modo `lite`
  (menos muestras de blur).
- **Plugin** (`gameplay/protagonista/src/scope.rs`): `ScopePlugin` lee `Aiming`, `GripState`, `Driving`,
  `CameraMode`, menú/pausa y la rueda; con el francotirador apuntando en tercera persona a pie
  activa `ScopeView`, aplica la rueda al zoom variable (9 pasos de 0,12 hasta 1,0), dispara la
  patada con `ShotFired` y avanza los muelles. `update_scope` va después de `weapon::update_aiming`
  y antes de `player::third_person_camera`; `sync_scope` (PostUpdate) actualiza `RifleScope` in
  situ mientras la mira está abierta (solo lo inserta si falta o lo quita al cerrarse, sin
  reinsertarlo cada fotograma de zoom). Al cambiar de arma o salir de la vista local hace un
  reset duro.
- **Cámara y cuerpo** (`player.rs`): con `ScopeView.active` el FOV de la cámara pasa a
  `ScopeView.target_fov_rad` (50°→22°), la distancia es 1,8 y el hombro es el izquierdo/arriba
  (−0,75, 0,525) por defecto (espejado con `X`/`R3`, ver `FEEL.md`); el giro del ratón o del
  stick derecho se multiplica por `look_sensitivity_scale(fov, wide_fov)`; la rueda o el D-Pad
  no tocan el zoom de cadera; y `frame.hide_body` oculta `PlayerVisualRoot` mientras el iris
  siga abierto. La mira CS se oculta
  con `ScopeView.active || frame.active`, la viñeta ADS de Feel (0,28) se anula mientras
  `ScopeView.active` y el desenfoque de personaje también. La `MainCamera` ve las capas 0 y 1.
- **HUD oculta con la mira abierta**: `gameplay/protagonista/src/scope.rs` define el marcador
  `HudRoot` y `hide_hud_when_scoped` (PostUpdate): las raíces estáticas que marca
  `crates/city_app/src/hud.rs` (velo de daño, hora/estrellas, dinero/arma/munición,
  vida/chaleco/minimapa, velocidad/ayuda) pasan a `Visibility::Hidden` mientras
  `ScopeView.active || frame.hide_body` y vuelven a `Inherited` cuando el visor se cierra del
  todo. La HUD dinámica añade `!scoped` (misma condición) en `radio.rs::show_panel`,
  `missions.rs::show`, `pursuit.rs::show_bar` y `player.rs::show_notices`; la mira CS ya se
  oculta con `ScopeView.active || frame.active`. `OC_PRUEBA=scope` comprueba que las raíces
  `HudRoot` están todas ocultas con la mira abierta y restauradas al cerrar.

## 3. Cómo se conectan Feel y la mira

- **Apuntado (ADS)**: `weapon.rs` y `player.rs` mueven el peso del arma, la cámara (FOV,
  distancia y hombro), el desenfoque y la viñeta con el mismo `FloatSpring` crítico
  (`AIM_SPRING_HZ = 2.4`, `AIM_SPRING_DAMPING = 1.0`; `FOV_SPRING_HZ/DAMPING` son alias de esas
  constantes): una sola transición suave y monótona, sin escalones ni sobreimpulso. La cámara ADS
  normal pasa a distancia 1,8 m, hombro izquierdo/arriba (−0,75, 0,525) por defecto y FOV 0,68
  rad (~39°); `X` a pie o `R3` en mando lo espejan a (+0,75, 0,525) con el mismo `FloatSpring` y
  guardan el lado en `hombro_derecho`. El lanzamisiles mantiene 3,05 m y 0,90 rad con el hombro
  espejado (−0,85, 0,18). El zoom de la mira
  conserva sus muelles propios. `Aiming.0` es la señal que enciende la mira y el apuntado de
  la cámara a la vez. En tercera persona el personaje se ve desenfocado mientras apunta
  (`CharacterBlur`, ver el bloque de desenfoque más abajo).
- **Disparos y aciertos**: un `ShotFired` abre el hueco de la mira y, a la vez, dispara el cue de
  Feel (retroceso, sacudida, FOV, haptics). En el francotirador, `sniper_shot_feedback(damage)`
  escala trauma, retroceso de cámara y FOV con el daño de la bala (referencia 72: 0,44, 0,072 rad
  y −3,8°; dispersión lateral por `sniper_damage_scale`), y `WeaponKind::scope_spec()` pasa ese
  mismo daño a `ScopeSpec::shot_damage` para escalar la patada de la mira. Un `BulletHit` sobre
  una persona alimenta el hitstop breve de Feel y el hitmarker/tick de la mira; no se pisan
  porque cada uno lee su propio mensaje.
  El criterio de "persona" para el hitmarker es el mismo tipo de entidad que usa el juego para
  daño a peatones (`Pedestrian`/`RocketboxPed`).
- **Audio compartido**: el tick de la mira pasa por `SoundBank` y usa los mismos getters que Feel
  (`feel_pitch()` y `cutoff_handle()`) y los mismos componentes (`MuffledClip`,
  `OneShotBaseSpeed`), así que durante un hitstop o una conmoción el tick suena más grave y
  apagado, y se aclara al recuperarse.
- **Ajustes y pausa**: el menú pausa el juego y oculta la mira; los ajustes de la mira
  (`settings.rs`) se guardan junto al resto en `ajustes.json`, sin tocar la configuración de Feel.
- **Viñeta ADS**: `GripState::aim_weight()` (muelle 2,4 Hz/1,0) alimenta
  `FeelRuntime::set_ads_hold_modulation` con `ADS_VIGNETTE_STRENGTH = 0,28`; se desvanece sola al
  soltar y se anula mientras `ScopeView.active` está activo. `step_feel` corre después de
  `weapon::update_aiming` y `scope::update_scope`.
- **Viñeta de agachado**: `player::Crouching { on, weight }` (C a pie; 1,2 m/s, sin salto,
  cámara −0,45 m, clip `crouch`, se levanta al conducir o salir de tercera persona) →
  `sync_stance_vignette` (después de `player::step_crouch`) escribe
  `StanceVignette(weight * CROUCH_VIGNETTE)` con `CROUCH_VIGNETTE = 0,08` →
  `FeelRuntime::set_stance_vignette`, que se suma a las demás viñetas. `step_crouch` suaviza el
  peso a 6 Hz (~0,4 s) y lo escribe en `MoveBlend.crouch`.
- **Viñeta de velocidad en coche**: `driving_speed_vignette(speed_ms, max_speed_ms)` en
  `collect_driving_cues` (0 por debajo del 35 % de la velocidad máxima, smoothstep hasta 0,38 al
  95 %; escala con la máxima: misma fracción da la misma viñeta y a igualdad de km/h un coche más
  rápido da menos). Se suaviza a 2,5 Hz (`DrivingCueTimers`) y se pasa cada fotograma a
  `FeelRuntime::set_speed_vignette`; sin coche baja a 0 y se suma a las demás viñetas.
- **FOV dinámico a pie**: `speed_fov_boost_rad(speed_ms, base_fov_rad)` (0 por debajo de 1,8 m/s,
  smoothstep hasta `FOV_SPEED_BOOST_RAD` a 5,0 m/s, solo horizontal; escala con el FOV base:
  8° a 60°, 12° a 90°, factor acotado 0,5..=2×) se suma al FOV base en `third_person_camera` si
  no se apunta ni se usa la mira. El FOV base sale del ajuste `Settings.fov` (60..=110° en pasos
  de 5°, por defecto 60°, Ajustes → Campo de visión (FOV), clave `"fov"` y `OC_FOV`). El muelle
  crítico (`FOV_SPRING_HZ = 2,4`, amortiguación `1,0`, sin rebote) lo suaviza. Agacharse añade
  un offset propio (`crouch_fov_offset_rad`, −4° a 60° escalado con el FOV base) con su muelle
  crítico (`CROUCH_FOV_SPRING_HZ = 1,8`, amortiguación `1,0`) antes del muelle final de FOV y
  fuera del visor de la mira. Conducir no cambia (`DriveCamera` y la clásica mantienen su FOV).
- **Sprint con compromiso**: `Sprint` (armado `0,18 s`, compromiso `0,28 s`, subida `0,55 s`,
  bajada `0,45 s`, smoothstep) escribe su peso en `MoveBlend.run`; `city_physics::character`
  mezcla con `speed_scale_blended` (`lerp(andar, correr, smoothstep(run))` y luego agachado). Se
  cancela al soltar movimiento, agacharse, apuntar, conducir o salir de tercera persona.
- **Desenfoque del personaje al apuntar**: `crates/city_render/src/character_blur.{rs,wesl}`
  (nodo de post-proceso tras `FeelPostFx` y antes de `tonemapping`, `CharacterBlur` en la cámara,
  máscara de silueta, espiral áurea de 4/8/12 taps según calidad Baja/Media/Alta, radio 10/12/14 px
  a 1080p y desaturado/oscurizado proporcional a `strength`) + `gameplay/protagonista/src/ads_blur.rs`
  (`AdsMaskCamera` en capa 1 a media resolución que copia `Transform`/`Projection` de la
  `MainCamera`, `CharacterBlurMask`, capas 0/1 y materiales forward de las mallas del jugador y
  `step_ads_blur` con `blur_strength` = `aim_weight` salvo francotirador/mira/conducción/cadera;
  a fuerza ≤ 0,01 se quita el componente y la máscara queda inactiva).
- **Blur radial al aterrizar**: en `collect_driving_cues`, `harsh = ((impact − 3,5) / 8,5).clamp(0,1)`
  con `impact = (-min_vy).clamp(1,5, 12,0)` lanza un `RadialBlur` de `0,30 · harsh` durante 0,3 s
  (0 en aterrizajes suaves, 0,30 al máximo), si `Sacudida` y Feel están activos.
- **Pruebas independientes**: `OC_PRUEBA=feel`, `OC_PRUEBA=crosshair` y `OC_PRUEBA=scope` se pueden
  ejecutar por separado; dejan log y capturas en `logs/` (la de `scope` incluye
  `logs/showcase-*.png` de mira, ADS, agachado y blur de aterrizaje; la de `crosshair` deja cadera
  nítida y ADS con el personaje desenfocado).

---

## 4. Referencia rápida

| Qué | Dónde |
| --- | --- |
| Núcleo puro de Feel | `gameplay/sensaciones/src/{lib,runtime,spring,curves,feedbacks,haptics,blast,drive_cam,scope}.rs` |
| Documentación de Feel | `FEEL.md` |
| Integración Bevy de Feel | `gameplay/protagonista/src/feel.rs`, `player.rs`, `crates/city_render/src/feel_postfx.{rs,wesl}` |
| Desenfoque del personaje | `crates/city_render/src/character_blur.{rs,wesl}`, `gameplay/protagonista/src/ads_blur.rs` |
| Movimiento con `MoveBlend` | `crates/city_physics/src/character.rs`, `gameplay/protagonista/src/player.rs` |
| Núcleo puro de la mira | `gameplay/mira/src/{lib,style,colors,spread,resolve,hit,tests}.rs` |
| Documentación de la mira | `MIRA.md` |
| Shader de la mira | `crates/city_render/src/reticle.{rs,wesl}` |
| Plugin de la mira | `gameplay/protagonista/src/crosshair.rs` |
| Prueba de la mira | `crates/city_app/src/prueba_crosshair.rs` |
| Núcleo de la mira del francotirador | `gameplay/sensaciones/src/scope.rs` |
| Shader y material del visor | `crates/city_render/src/rifle_scope.{rs,wesl}` |
| Plugin de la mira del francotirador | `gameplay/protagonista/src/scope.rs` |
| Prueba del francotirador | `crates/city_app/src/prueba_scope.rs` |
| Ajustes | `crates/city_app/src/settings.rs`, `ajustes.json` (`camara_accion`, `camara_accion_intensidad`) |

Verificación global del workspace (en la rama new-feel-fixes): `cargo test --release --workspace
--locked` en verde; `OC_PRUEBA=feel OC_TITULO=0`, `OC_PRUEBA=crosshair OC_TITULO=0` y
`OC_PRUEBA=scope OC_TITULO=0` terminan con `RESULTADO: 0 fallos`.
