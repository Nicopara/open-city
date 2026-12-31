// Iglesia de Villanueva de la Torre — montaje de la versión high poly en Baku (paso 4b).
// La geometría (vértices y caras por material) la calcula iglesia_geometria.py en
// trabajo/sacedon/iglesia_high_geo.json. Uso:
//   ba --session gta_iglesia script --root /home/potato/gta-espana open-city/tools/ciudades/villanueva_de_la_torre/iglesia_high.js
const geo = JSON.parse(fs.read('/home/potato/gta-espana/trabajo/villanueva_de_la_torre/iglesia_high_geo.json'));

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
  piedra: material('piedra', [0.78, 0.70, 0.55], 0.85),
  teja: material('teja', [0.62, 0.32, 0.22], 0.80),
  ventana: material('ventana', [0.08, 0.09, 0.11], 0.35),
};

let tris = 0;
const made = [];
for (const [name, data] of Object.entries(geo.mats)) {
  const verts = data[0].map((v) => [v[0], -v[2], v[1]]);
  const faces = data[1];
  if (!verts.length) continue;
  const me = D.meshes.new('iglesia_' + name);
  me.from_pydata(verts, [], faces);
  me.update();
  me.materials.append(mats[name]);
  const ob = D.objects.new('iglesia_' + name, me);
  C.scene.collection.objects.link(ob);
  tris += faces.reduce((s, f) => s + (f.length - 2), 0);
  made.push([name, verts.length, faces.length]);
}

await ba.session.save({path: '/home/potato/gta-espana/trabajo/villanueva_de_la_torre/iglesia/iglesia_high.blend'});
const still = await ba.render.frame({path: '/home/potato/gta-espana/trabajo/villanueva_de_la_torre/iglesia/iglesia_high_vista.png',
  preset: 'workbench', view: {location: [1275, -690, 25], target: [1339, -742, -8], lens: 35}});
return { objetos: made, triangulos: tris, vista: still.path };
