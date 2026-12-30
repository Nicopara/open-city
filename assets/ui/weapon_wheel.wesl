// Rueda de armas radial dinámica, con geometría que se reparte sola para
// cualquier número de arquetipos (hasta 16). La proyección 2.5D de hundimiento
// es la misma función pura `project_25d` que en Rust: el shader deshace el
// hundimiento para dibujar los sectores en su sitio exacto y las etiquetas y
// ranuras de Bevy lo aplican hacia delante.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

// x = apertura (muelle), y = sacudida/error (muelle)
@group(1) @binding(0) var<uniform> anim: vec4<f32>;
// x = número de sectores, y = máscara de arquetipos vacíos, z = seleccionado, w = máscara de bloqueados
@group(1) @binding(1) var<uniform> layout_data: vec4<f32>;
// Calor (muelle) de los sectores 0..15, en cuatro vec4
@group(1) @binding(2) var<uniform> hot_a: vec4<f32>;
@group(1) @binding(3) var<uniform> hot_b: vec4<f32>;
@group(1) @binding(4) var<uniform> hot_c: vec4<f32>;
@group(1) @binding(5) var<uniform> hot_d: vec4<f32>;
// x = ángulo del puntero (0 arriba, horario), y = puntero visible
@group(1) @binding(6) var<uniform> cursor: vec4<f32>;
// x, y = vector de inclinación normalizado; z = fuerza del hundimiento 2.5D
@group(1) @binding(7) var<uniform> tilt: vec4<f32>;

const TAU: f32 = 6.28318530718;
const MAX_SLOTS: f32 = 16.0;
// Anillo grande: 60vmin de diámetro interior y 90vmin exterior (1 = media
// dimensión menor de la pantalla). Debe coincidir con Rust.
const R_IN: f32 = 0.60;
const R_OUT: f32 = 0.90;

/// Proyección 2.5D compartida con Rust (`weapon_wheel::project_25d`). El lado
/// apuntado por `t` se hunde (se encoge hacia el centro) y el opuesto se levanta.
fn project_25d(p: vec2<f32>, t: vec2<f32>, strength: f32) -> vec2<f32> {
    let denom = max(1.0 + strength * dot(p, t), 0.25);
    return p / denom;
}

fn outside(v: f32, edge: f32, aa: f32) -> f32 {
    return smoothstep(edge - aa, edge + aa, v);
}

fn wrap_angle(a: f32) -> f32 {
    return a - TAU * floor(a / TAU + 0.5);
}

fn blend_over(base: vec4<f32>, top: vec4<f32>) -> vec4<f32> {
    let a = top.a + base.a * (1.0 - top.a);
    let rgb = (top.rgb * top.a + base.rgb * base.a * (1.0 - top.a)) / max(a, 0.0001);
    return vec4<f32>(rgb, a);
}

// Una porción de corona: devuelve (relleno, borde) con antialiasing.
fn ring_sector(r: f32, theta: f32, center: f32, half_ang: f32, r_in: f32, r_out: f32, aa: f32) -> vec2<f32> {
    let d = wrap_angle(theta - center);
    let arc = abs(d) * max(r, 0.001);
    let half_arc = half_ang * max(r, 0.001);
    let fill = (1.0 - outside(r, r_out, aa)) * outside(r, r_in, aa) * (1.0 - outside(arc, half_arc, aa));
    let b_ang = outside(arc, half_arc - 0.006, aa);
    let b_rad = max(outside(r, r_out - 0.006, aa), 1.0 - outside(r, r_in + 0.006, aa));
    let border = fill * max(b_ang, b_rad);
    return vec2<f32>(fill, border);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let short = min(in.size.x, in.size.y);
    let p0 = (in.uv * 2.0 - 1.0) * (in.size / short);
    // Escala 0.05 → 1.0 con el muelle de apertura (ligero sobreimpulso).
    let open_val = max(0.05 + 0.95 * anim.x, 0.0001);
    let p_screen = p0 / open_val;
    // Deshace el hundimiento: mismo `project_25d` con la inclinación opuesta.
    let p = project_25d(p_screen, -tilt.xy, tilt.z);
    let r = length(p);
    let aa = max(0.0022, 1.6 / short);
    let theta = atan2(p.x, -p.y) - anim.y * 0.05;
    let alpha = smoothstep(0.0, 0.35, anim.x);
    if alpha <= 0.001 {
        return vec4<f32>(0.0);
    }

    let slots = clamp(layout_data.x, 1.0, MAX_SLOTS);
    let dv = TAU / slots;
    let half_w = dv * 0.42;
    let empty_mask = u32(layout_data.y);
    let locked_mask = u32(layout_data.w);

    var col = vec4<f32>(0.0);

    // Velo radial suave detrás de la rueda para que se lea sobre la ciudad.
    let halo = (1.0 - outside(r, 0.95, 0.04)) * outside(r, 0.56, 0.05);
    col = blend_over(col, vec4<f32>(0.012, 0.038, 0.058, 0.24 * halo));

    let heat = array<f32, 16>(
        hot_a.x, hot_a.y, hot_a.z, hot_a.w,
        hot_b.x, hot_b.y, hot_b.z, hot_b.w,
        hot_c.x, hot_c.y, hot_c.z, hot_c.w,
        hot_d.x, hot_d.y, hot_d.z, hot_d.w,
    );

    // Sombreado direccional sutil: el lado apuntado queda algo más oscuro.
    var facing = 0.0;
    if r > 0.001 {
        facing = clamp(dot(p / r, tilt.xy), -1.0, 1.0);
    }
    let shade = 1.0 - 0.10 * max(facing, 0.0) + 0.04 * max(-facing, 0.0);

    for (var i: u32 = 0u; i < 16u; i = i + 1u) {
        if f32(i) >= slots {
            break;
        }
        let h = clamp(heat[i], -0.1, 1.2);
        let hot = clamp(heat[i], 0.0, 1.0);
        let r_in = R_IN - hot * 0.02;
        let r_out = R_OUT + hot * 0.035;
        let center = f32(i) * dv;
        let m = ring_sector(r, theta, center, half_w, r_in, r_out, aa);
        if m.x > 0.001 {
            let is_empty = ((empty_mask >> i) & 1u) == 1u;
            let is_locked = ((locked_mask >> i) & 1u) == 1u;
            var fill_col = vec4<f32>(0.018, 0.062, 0.092, 0.62);
            var line_col = vec4<f32>(0.55, 0.90, 1.00, 0.40);
            if is_empty {
                fill_col = vec4<f32>(0.040, 0.055, 0.065, 0.22);
                line_col = vec4<f32>(0.50, 0.60, 0.66, 0.28);
            } else if is_locked {
                fill_col = vec4<f32>(0.035, 0.045, 0.055, 0.56);
                line_col = vec4<f32>(0.45, 0.53, 0.58, 0.34);
            }
            fill_col = mix(fill_col, vec4<f32>(0.29, 0.73, 0.88, 0.74), hot);
            line_col = mix(line_col, vec4<f32>(0.86, 0.98, 1.00, 0.96), hot);
            var border = m.y;
            if is_empty {
                // Borde discontinuo para los huecos vacíos.
                let d = wrap_angle(theta - center);
                let arc = abs(d) * max(r, 0.001);
                let dash = step(0.45, fract(arc * 38.0));
                border *= dash * 0.85;
            }
            col = blend_over(col, vec4<f32>(fill_col.rgb * shade, fill_col.a * m.x));
            col = blend_over(col, vec4<f32>(line_col.rgb * shade, line_col.a * border));
        }
    }

    // Aro tenue en el borde del círculo central (el disco y los textos los dibuja Bevy).
    let hub_ring = 1.0 - outside(abs(r - 0.585), 0.006, aa);
    col = blend_over(col, vec4<f32>(0.55, 0.90, 1.00, 0.28 * hub_ring));

    // Marca del puntero en el aro exterior.
    if cursor.y > 0.5 {
        let d = abs(wrap_angle(theta - cursor.x)) * r;
        let tip = (1.0 - outside(d, 0.050, aa)) * outside(r, 0.90, aa) * (1.0 - outside(r, 0.98, aa));
        col = blend_over(col, vec4<f32>(0.86, 0.98, 1.00, 0.95 * tip));
    }

    col.a = col.a * alpha;
    return col;
}
