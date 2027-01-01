// Paso 5 — comprobar reimportación de los .glb de Horche (17 cuadrados, iglesia de Nuestra Señora de la Asunción).
// Importa cada .glb en una escena vacía y devuelve tipo de objetos, triángulos, bounds y materiales.
// Uso: ba --session gta_verif script --root /home/potato/gta-espana open-city/tools/ciudades/horche/comprueba_glb.js
const DIR = '/home/potato/gta-espana/open-city/ciudades/horche/models/';
const files = ['casas_d1_2.glb','casas_d1_4.glb','casas_d2_1.glb','casas_d2_2.glb','casas_d2_3.glb','casas_d2_4.glb','casas_d2_5.glb','casas_d3_2.glb','casas_d3_4.glb','casas_d3_5.glb','casas_d4_2.glb','casas_d4_3.glb','casas_d4_4.glb','casas_d5_2.glb','casas_d5_3.glb','casas_d5_4.glb','casas_d5_5.glb','iglesia_horche.glb','iglesia_horche_lejos.glb','iglesia_horche_media.glb'];
const out = {};
for (const f of files) {
  await ba.session.reset({});
  bpy.ops.import_scene.gltf({ filepath: DIR + f });
  const objs = [...D.objects];
  const kinds = {};
  const mats = new Set();
  let tris = 0, verts = 0;
  const mn = [1e9, 1e9, 1e9], mx = [-1e9, -1e9, -1e9];
  for (const o of objs) {
    kinds[o.type] = (kinds[o.type] || 0) + 1;
    if (o.type !== 'MESH') continue;
    tris += o.data.polygons.length;
    verts += o.data.vertices.length;
    for (const m of o.data.materials) if (m) mats.add(m.name);
    for (const c of o.bound_box) {
      const v = [c[0], c[1], c[2]];
      const w = o.matrix_world ? [0, 1, 2].map((i) => o.matrix_world[3][i] + o.matrix_world[0][i] * v[0] + o.matrix_world[1][i] * v[1] + o.matrix_world[2][i] * v[2]) : v;
      for (let i = 0; i < 3; i++) { mn[i] = Math.min(mn[i], w[i]); mx[i] = Math.max(mx[i], w[i]); }
    }
  }
  out[f] = { tipos: kinds, triangulos: tris, vertices: verts, materiales: [...mats].sort(),
             min: mn.map((v) => +v.toFixed(2)), max: mx.map((v) => +v.toFixed(2)) };
}
return out;
