// Paso 5 — comprobar reimportación de los .glb de Humanes (15 cuadrados, iglesia de San Esteban).
// Importa cada .glb en una escena vacía y devuelve tipo de objetos, triángulos, bounds y materiales.
// Uso: ba --session gta_verif script --root /home/potato/gta-espana open-city/tools/ciudades/humanes/comprueba_glb.js
const DIR = '/home/potato/gta-espana/open-city/ciudades/humanes/models/';
const files = ['casas_d10_2.glb','casas_d2_1.glb','casas_d3_4.glb','casas_d4_2.glb','casas_d4_3.glb','casas_d4_4.glb','casas_d5_3.glb','casas_d5_4.glb','casas_d6_2.glb','casas_d6_3.glb','casas_d6_4.glb','casas_d7_2.glb','casas_d8_2.glb','casas_d9_2.glb','casas_d9_3.glb','iglesia_humanes.glb','iglesia_humanes_lejos.glb','iglesia_humanes_media.glb'];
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
