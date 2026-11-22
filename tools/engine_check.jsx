// 真引擎冒烟测试：扫描 mos_lens helper → 建 960×540 合成 → 测试圆形放大镜、星形、心形与自定义亮度/Alpha 图层 → 出 5 张图。
// 运行：先在同进程扫描 helpers，再跑本脚本：
//   effectcraft-cli run --commands - （effect.helpers.scan + script.run）
var OUT = "D:\\mossls\\mos\\形变\\mos_液态\\mos_透镜\\tests\\out\\engine";
var EFFECT = "mos.lens";
writeLn("helpers -> " + JSON.stringify(app.run("effect.helpers.list", {})));

// 1. 背景板合成（颜色卡 + 大字，便于观察中心放大镜与边缘折射）
var bgComp = app.project.items.addComp("lens_plate", 960, 540, 1, 1 / 30, 30);
bgComp.layers.addSolid([0.05, 0.11, 0.25], "bg", 960, 540, 1);
var card = bgComp.layers.addSolid([0.85, 0.42, 0.12], "card", 360, 220, 1);
card.property("ADBE Transform Group").property("ADBE Position").setValue([300, 210]);
var accent = bgComp.layers.addSolid([0.14, 0.72, 0.88], "accent", 380, 140, 1);
accent.property("ADBE Transform Group").property("ADBE Position").setValue([670, 380]);
var title = bgComp.layers.addText("MOS LENS");
title.property("ADBE Transform Group").property("ADBE Position").setValue([480, 290]);
var td = title.property("ADBE Text Properties").property("ADBE Text Document");
var doc = td.value;
doc.fontSize = 104;
doc.fillColor = [1, 0.95, 0.85];
td.setValue(doc);

// 2. 自定义亮度贴图合成（黑底 + 白色大字）
var lumaComp = app.project.items.addComp("lens_luma_map", 960, 540, 1, 1 / 30, 30);
lumaComp.layers.addSolid([0.0, 0.0, 0.0], "black_bg", 960, 540, 1);
var lumaTxt = lumaComp.layers.addText("GLASS");
lumaTxt.property("ADBE Transform Group").property("ADBE Position").setValue([480, 290]);
var ltd = lumaTxt.property("ADBE Text Properties").property("ADBE Text Document");
var ldoc = ltd.value;
ldoc.fontSize = 160;
ldoc.fillColor = [1, 1, 1];
ltd.setValue(ldoc);

// 3. 自定义 Alpha 贴图合成（透明底 + 纯白图形块）
var alphaComp = app.project.items.addComp("lens_alpha_map", 960, 540, 1, 1 / 30, 30);
var badge = alphaComp.layers.addSolid([1, 1, 1], "badge", 420, 220, 1);
badge.property("ADBE Transform Group").property("ADBE Position").setValue([480, 270]);
var cap = alphaComp.layers.addSolid([1, 1, 1], "cap", 180, 320, 1);
cap.property("ADBE Transform Group").property("ADBE Position").setValue([480, 270]);

// 4. 主测试合成
var c = app.project.items.addComp("lens_test", 960, 540, 1, 1 / 30, 30);
c.openInViewer();
var lumaLayer = c.layers.add(lumaComp);
lumaLayer.enabled = false;
var alphaLayer = c.layers.add(alphaComp);
alphaLayer.enabled = false;
var plate = c.layers.add(bgComp);

var res = app.run("effect.apply", { layer: plate.id, effect: EFFECT });
writeLn("apply -> " + JSON.stringify(res && res.params ? res.params : res));

var shots = [
  ["lens-01-circle-mag", 0, { shape: 0, size: 62, center_flat: 42, center_zoom: 165, edge_feather: 45, dispersion: 22 }],
  ["lens-02-star", 0, { shape: 3, size: 70, sides: 5, star_inner: 48, roundness: 18, center_flat: 30, center_zoom: 135, edge_feather: 35 }],
  ["lens-03-heart", 0, { shape: 4, size: 70, center_flat: 35, center_zoom: 140, edge_feather: 40, dispersion: 18 }],
  ["lens-04-custom-luma", 0, { shape: 5, custom_layer: lumaLayer.id, custom_channel: 0, custom_threshold: 18, center_flat: 25, center_zoom: 135, edge_feather: 35, dispersion: 30 }],
  ["lens-05-custom-alpha", 0, { shape: 5, custom_layer: alphaLayer.id, custom_channel: 1, custom_threshold: 18, center_flat: 35, center_zoom: 145, edge_feather: 40, dispersion: 25 }],
];
for (var i = 0; i < shots.length; i++) {
  var p = shots[i][2];
  for (var k in p) {
    if (Object.prototype.hasOwnProperty.call(p, k)) {
      app.run("prop.set", { layer: plate.id, path: "effects/#1/" + k, value: p[k] });
    }
  }
  app.run("time.set", { time: shots[i][1] });
  var t0 = new Date().getTime();
  var r = app.run("render.saveCurrentPreview", { comp: c.id, path: OUT + "\\" + shots[i][0] + ".png" });
  writeLn(shots[i][0] + " -> " + (new Date().getTime() - t0) + "ms  " + JSON.stringify(r));
}
"done";
