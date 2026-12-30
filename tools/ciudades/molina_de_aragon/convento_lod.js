// Convento de Santa Clara de Molina de Aragón — versiones ligeras (paso 4c): cerca, media (30 %) y lejos (6 %).
// Monta la geometría de convento_high_geo.json en Baku, exporta el GLB completo y dos
// copias con modificador Decimate aplicado al vuelo. Uso:
//   ba --session gta_convento script --root /home/potato/gta-espana open-city/tools/ciudades/molina_de_aragon/convento_lod.js
const geo = JSON.parse(fs.read('/home/potato/gta-espana/trabajo/molina_de_aragon/convento_high_geo.json'));
const OUT = '/home/potato/gta-espana/open-city/ciudades/molina_de_aragon/models/';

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

const base = [];
for (const [name, data] of Object.entries(geo.mats)) {
  const verts = data[0].map((v) => [v[0], -v[2], v[1]]);   // (x, altura, z) → Blender (x, -z, altura)
  const faces = data[1];
  if (!verts.length) continue;
  const me = D.meshes.new('convento_' + name);
  me.from_pydata(verts, [], faces);
  me.update();
  me.materials.append(mats[name]);
  const ob = D.objects.new('convento_' + name, me);
  C.scene.collection.objects.link(ob);
  base.push(ob.name);
}

const out = {};
out.cerca = await ba.export.glb({ path: OUT + 'convento_santa_clara.glb', objects: base });
out.cerca = out.cerca.triangles;

for (const [tag, ratio] of [['media', 0.30], ['lejos', 0.06]]) {
  const copies = [];
  for (const name of base) {
    const src = D.objects.get(name);
    const ob = src.copy();
    ob.data = src.data.copy();
    ob.name = name + '_' + tag;
    C.scene.collection.objects.link(ob);
    const mod = ob.modifiers.new('dec', 'DECIMATE');
    mod.ratio = ratio;
    copies.push(ob.name);
  }
  const r = await ba.export.glb({ path: OUT + 'convento_santa_clara_' + tag + '.glb', objects: copies });
  out[tag] = r.triangles;
  for (const name of copies) {
    const ob = D.objects.get(name);
    D.objects.remove(ob, { do_unlink: true });
  }
}
return out;
