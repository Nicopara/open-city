// Convento de Santa Clara de Molina de Aragón — montaje de la versión high poly en Baku (paso 4b).
// La geometría (vértices y caras por material) la calcula convento_geometria.py en
// trabajo/molina_de_aragon/convento_high_geo.json. Este script crea las mallas y materiales
// en la escena de Baku (Blender 5.3 headless). Uso:
//   ba --session gta_convento script --root /home/potato/gta-espana open-city/tools/ciudades/molina_de_aragon/convento_high.js
const geo = JSON.parse(fs.read('/home/potato/gta-espana/trabajo/molina_de_aragon/convento_high_geo.json'));

await ba.session.reset({});

function material(name, rgb, rough) {
  const m = D.materials.new(name);
  m.use_nodes = true;
  const bsdf = m.node_tree.nodes.get('Principled BSDF');
  bsdf.inputs.get('Base Color').default_value = [rgb[0], rgb[1], rgb[2], 1.0];
  bsdf.inputs.get('Roughness').default_value = rough;
  return m;
}

const mats = {
  piedra: material('piedra', [0.80, 0.72, 0.56], 0.85),
  teja: material('teja', [0.62, 0.32, 0.22], 0.80),
  madera: material('madera', [0.36, 0.23, 0.12], 0.70),
  ventana: material('ventana', [0.08, 0.09, 0.11], 0.35),
};

let tris = 0;
const made = [];
for (const [name, data] of Object.entries(geo.mats)) {
  // geo viene en coordenadas del juego (x este, altura, z sur). En Blender (Z arriba) se monta
  // como (x, -z, altura) para que export.glb escriba glTF con y = altura y z = sur.
  const verts = data[0].map((v) => [v[0], -v[2], v[1]]);
  const faces = data[1];
  if (!verts.length) continue;
  const me = D.meshes.new('convento_' + name);
  me.from_pydata(verts, [], faces);
  me.update();
  me.materials.append(mats[name]);
  const ob = D.objects.new('convento_' + name, me);
  C.scene.collection.objects.link(ob);
  tris += faces.reduce((s, f) => s + (f.length - 2), 0);
  made.push([name, verts.length, faces.length]);
}

return { objetos: made, triangulos: tris };
