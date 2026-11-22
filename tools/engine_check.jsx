// 真引擎冒烟测试：加载 mos_lens.wasm → 建合成 → 在预合成层上应用 mos.lens → 出 3 张图。
//   effectcraft-cli script tools/engine_check.jsx
// 用预合成层而不是文字层：折射效果需要一整张不透明画面，稀疏 alpha 会出碎片。
var PLUGIN = "D:\\mossls\\mos\\形变\\mos_液态\\mos_透镜\\dist\\zh-zh\\mos_lens.wasm";
var OUT = "D:\\mossls\\mos\\形变\\mos_液态\\mos_透镜\\tests\\out\\engine";
var EFFECT = "mos.lens";
app.run("effect.plugins.load", { path: PLUGIN });

// 内层：背景 + 文字 + 色块，作为一整张画面
var inner = app.project.items.addComp("lens_plate", 960, 540, 1, 1 / 30, 30);
inner.layers.addSolid([0.05, 0.11, 0.25], "bg", 960, 540, 1);
var card = inner.layers.addSolid([0.85, 0.42, 0.12], "card", 360, 220, 1);
card.property("ADBE Transform Group").property("ADBE Position").setValue([300, 210]);
var title = inner.layers.addText("MOS LENS");
title.property("ADBE Transform Group").property("ADBE Position").setValue([480, 320]);
var td = title.property("ADBE Text Properties").property("ADBE Text Document");
var doc = td.value;
doc.fontSize = 96;
doc.fillColor = [1, 0.95, 0.85];
td.setValue(doc);

// 外层：把内层当一整张画面，效果才能同时作用到背景和文字
var c = app.project.items.addComp("lens_test", 960, 540, 1, 1 / 30, 30);
c.openInViewer();
var plate = c.layers.add(inner);
plate.property("ADBE Transform Group").property("ADBE Position").setValue([480, 270]);

var res = app.run("effect.apply", { layer: plate.id, effect: EFFECT });
writeLn("apply -> " + JSON.stringify(res && res.params ? res.params : res));

var shots = [
  ["01-default", 0, {}],
  ["02-offcenter-strong", 0, { anchor: [336, 243], amount: 190, size: 42, edge_highlight: 140 }],
  ["03-soft-wide-edge", 0, { center_flat: 55, edge_feather: 30, amount: 120, rim: 60 }],
];
for (var i = 0; i < shots.length; i++) {
  var p = shots[i][2];
  for (var k in p) {
    if (Object.prototype.hasOwnProperty.call(p, k)) {
      app.run("prop.set", { layer: plate.id, path: "effects/#1/" + k, value: p[k] });
    }
  }
  app.run("time.set", { time: shots[i][1] });
  var r = app.run("render.saveCurrentPreview", { comp: c.id, path: OUT + "\\" + shots[i][0] + ".png" });
  writeLn(shots[i][0] + " -> " + JSON.stringify(r && r.path ? r.path : r));
}
"done";
