// 真引擎冒烟测试：加载 mos_lens.wasm → 建 960×540 合成 → 文字层应用 mos.lens → 出 3 张图。
//   effectcraft-cli script tools/engine_check.jsx
// 不参与自动构建；由发布方统一运行，输出写到 tests/out/engine/。
var PLUGIN = "D:\\mossls\\mos\\形变\\mos_液态\\mos_透镜\\dist\\zh-zh\\mos_lens.wasm";
var OUT = "D:\\mossls\\mos\\形变\\mos_液态\\mos_透镜\\tests\\out\\engine";
var EFFECT = "mos.lens";

app.run("effect.plugins.load", { path: PLUGIN });

// 引擎没有 mkdir 时由宿主自己建目录；这里尽量试一次，失败也不影响出图。
try {
  var dir = new Folder(OUT);
  if (!dir.exists) dir.create();
} catch (e) {}

var c = app.project.items.addComp("lens_test", 960, 540, 1, 1, 30);
c.layers.addSolid([0.05, 0.11, 0.25], "bg", 960, 540, 1);

var card = c.layers.addSolid([0.85, 0.42, 0.12], "card", 420, 260, 1);
card.property("ADBE Transform Group").property("ADBE Position").setValue([300, 210]);

var title = c.layers.addText("MOS LENS");
title.property("ADBE Transform Group").property("ADBE Position").setValue([480, 320]);
var td = title.property("ADBE Text Properties").property("ADBE Text Document");
var doc = td.value;
doc.fontSize = 96;
doc.fillColor = [1, 0.95, 0.85];
td.setValue(doc);

var res = app.run("effect.apply", { layer: title.id, effect: EFFECT });
writeLn("apply -> " + JSON.stringify(res && res.params ? res.params : res));

function shot(name) {
  var t0 = new Date().getTime();
  var r = app.run("render.saveCurrentPreview", { comp: c.id, path: OUT + "\\" + name + ".png" });
  writeLn(name + " -> " + (new Date().getTime() - t0) + "ms  " + JSON.stringify(r));
}

// 1. 默认参数
app.run("time.set", { time: 0 });
shot("01-default");

// 2. 偏左的强放大镜
app.run("prop.set", { layer: title.id, path: "effects/#1/anchor", value: [0.36, 0.42] });
app.run("prop.set", { layer: title.id, path: "effects/#1/size", value: 42 });
app.run("prop.set", { layer: title.id, path: "effects/#1/amount", value: 165 });
app.run("prop.set", { layer: title.id, path: "effects/#1/dispersion", value: 22 });
shot("02-offcenter-strong");

// 3. 宽压边 + 大羽化，检查外缘软化
app.run("prop.set", { layer: title.id, path: "effects/#1/anchor", value: [0.5, 0.5] });
app.run("prop.set", { layer: title.id, path: "effects/#1/size", value: 68 });
app.run("prop.set", { layer: title.id, path: "effects/#1/amount", value: 110 });
app.run("prop.set", { layer: title.id, path: "effects/#1/edge_width", value: 48 });
app.run("prop.set", { layer: title.id, path: "effects/#1/edge_feather", value: 60 });
app.run("prop.set", { layer: title.id, path: "effects/#1/edge_highlight", value: 110 });
shot("03-soft-wide-edge");

"done";
