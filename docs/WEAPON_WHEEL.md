# Rueda de armas (`wheel`)

Rueda radial nativa: un `UiMaterial` WGSL (`assets/ui/weapon_wheel.wesl`),
nodos de Bevy y textos nativos. No usa Chromium ni detiene el tiempo: toda la
animación va con `Time<Real>` y `FloatSpring` (`city_feel`), así que es segura
en multijugador. Compila con la feature opcional `wheel`:

```bash
cargo run -p city_app --features wheel
```

## Controles

| Acción | Tecla / mando |
| --- | --- |
| Abrir la rueda | `Tab` (toque corto = modo toggle; mantener y soltar = equipar al soltar) o `Select` (mando) |
| Elegir arquetipo | Mover el cursor alrededor del centro, o stick izquierdo (zona muerta radial) |
| Confirmar | Clic izquierdo fuera del círculo central, `Tab`, o `A` / `Start` del mando. Dentro del círculo central solo se usan los accesorios: el clic izquierdo sobre una ranura cicla ese accesorio y en el resto del centro no elige arma |
| Cancelar | `Esc` o `B` del mando |
| Ciclar armas de un arquetipo | Rueda del ratón o `Q` / `E` |
| Ciclar accesorio | Clic derecho sobre la ranura, o `D-Pad` arriba/abajo con la ranura enfocada |
| Navegar las ranuras de accesorios | Cursor sobre la cruz, o `D-Pad` izquierda/derecha |

## Arquetipos

El catálogo es una tabla (`ARCHETYPES`) de 8 entradas: Pistolas, Automáticas,
Precisión, Explosivas, Escopetas (vacío), Cuerpo a cuerpo (vacío), Especial
(vacío) y Manos vacías. La geometría de la rueda se reparte sola según cuántos
arquetipos haya (hasta 16): si mañana se añaden 9, 10 o 12, no hay que tocar
índices ni uniforms. Los huecos vacíos salen tenues y discontinuos y muestran
`VACÍO · PRÓXIMAMENTE` sin error. Los arquetipos con varias armas muestran
indicadores `• • •`.

## Accesorios

Lógica pura en `gameplay/protagonista/src/attachments.rs` (`AttachmentSlot`,
`AttachmentId`, `AttachmentSpec`, `AttachmentMods`, `WeaponLoadout`). En v1 se
cambian **Mirilla** y **Cargador**; Boca y Empuñadura ya están en el modelo.

- **Mirilla:** Estándar, Punto rojo/Holo (ADS más rápido y visión despejada,
  menos zoom) y Visor 4×/8× (zoom largo y precisión, ADS más lento y menor FOV).
- **Cargador:** Estándar, Ampliado (+50% capacidad, recarga más lenta), Rápido
  (recarga más rápida, −25% capacidad) y Alta velocidad (más daño y velocidad
  de bala, menos balas y más retroceso).
- **Boca:** Silenciador y Compensador, listos en el modelo de datos.
- Al cambiar el cargador, las balas que sobran de la nueva capacidad vuelven a
  la reserva: no se pierden ni se duplican.
- Los accesorios se aplican de verdad a `weapon.rs` y `scope.rs` (capacidad,
  recarga, daño, velocidad de bala, retroceso, velocidad de ADS y FOV).
- La cruz central enseña la comparativa compacta `+` / `−` frente al accesorio
  actual, y las micro-barras de Daño, Cadencia, Precisión y Manejo se animan
  con `FloatSpring` al previsualizar.

## Aspecto

La rueda usa una paleta amarillo/dorado sobre fondo oscuro: anillo, sectores,
hub, barras, textos, bordes, iconos vectoriales, líneas de accesorios y
resaltados van en `#FFD23F` y tonos oro, igual que el shader
`assets/ui/weapon_wheel.wesl` y el overlay del showcase. Los deltas conservan
su lectura: `+` en amarillo claro y `−` en ámbar anaranjado.

En lo alto del círculo central, a las 12, va el emblema del toro de Osborne:
silueta negra (`assets/ui/toro_osborne.png`, PNG con alfa) sobre una placa
dorada, centrada horizontalmente encima del nombre y las stats del arma, sin
tapar etiquetas de sectores ni la fila de accesorios. Escala con `vmin`, entra
con la misma curva/muelle que las ranuras y respeta `reduced_motion`.

## Tamaño e información

La rueda ocupa el 90 % de la dimensión menor de la pantalla (`vmin`): corona
exterior de 90vmin, banda de sectores de 60 a 90vmin y círculo central de
58vmin. Tipografía, bordes y separaciones escalan con `vmin`. Cada sector
muestra el nombre del arquetipo, el arma, cargador/reserva e indicadores
`• • •`/estado. El centro enseña el toro de Osborne, arma, arquetipo, recarga,
las cuatro barras de stats con valor numérico y delta `+`/`−` en vivo, y las
cuatro ranuras de accesorios en cruz con el accesorio activo y sus ventajas y
desventajas explícitas (o la comparativa al previsualizar el siguiente).

## Movimiento y 2.5D

Al abrir, un `FloatSpring` (11 Hz, ζ 0.72 al abrir y 0.95 al cerrar) lleva la
escala de 0.05 a 1 con un ligero sobreimpulso, mientras una `BakedCurve`
(`OvershootSnap`) escalona etiquetas y ranuras ~40–60 ms después del anillo.
Dos muelles (`tilt_x`, `tilt_y`, 14.5 Hz, ζ 0.78) inclinan el hundimiento 2.5D
hacia el cursor o hacia el centro del sector activo. La proyección
`project_25d` es la misma en Rust y en WGSL, así que el shader, las etiquetas y
la cruz nunca se desalinean. Con `reduced_motion` en los ajustes (o
`OC_REDUCED_MOTION=1`) se desactiva el hundimiento y la sacudida.

## Audio

`sound.rs` añade tres clips sintetizados: `WheelTick` al cambiar de sector,
`WheelClack` al cambiar un accesorio (más agudo para la mirilla, más grave para
el cargador) y `WheelDenied` al intentar equipar un arma bloqueada.

## Guardado

`savegame.rs` guarda el `WeaponLoadout` por arma. Las partidas antiguas sin ese
campo cargan con los accesorios de fábrica.

## Depuración y pruebas

- `OC_ARMAS=1`: todas las armas y balas de sobra.
- `OC_WEAPON_WHEEL=1`: abre la rueda al arrancar.
- `OC_WEAPON_WHEEL_DEMO=1`: anima la rueda sola (selección y previsualización).
- `OC_REDUCED_MOTION=1`: arranca sin hundimiento ni sacudida.

```bash
cargo test -p city_app --features wheel --lib weapon_wheel
cargo test -p gameplay --lib
```
