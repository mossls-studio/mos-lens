# mos_透镜 — EffectCraft 多形状液态玻璃透镜与放大镜

v2.0.0 升级为 **External Effect Helper（外部效果辅助程序）**：新增**圆形 / 椭圆 / 多边形 / 星星 / 心形 / 自定义图层**六种镜片形状，内置按**亮度**或 **Alpha** 提取任意图层轮廓并构建精确 2D 欧氏距离场（EDT）；**中心平面**新增**「中心放大 %」**，可调成无畸变的清晰放大镜效果；**「内过渡羽化 %」**专门控制中心平面到边缘弯曲液态玻璃之间的顺滑过渡，外轮廓始终保持锐利通透。

像素级效果，直接改写图层画面，不写图层的变换属性。

| 项目 | 值 |
| --- | --- |
| 效果 ID | `mos.lens` |
| 显示名 | mos_透镜（英文面板下 `mos_lens`） |
| 分类 | MOS 形变（英文 `MOS Deform`） |
| 版本 | 2.0.0 |
| 作者 | MOSSLS |
| 插件接口 | Plug-in API 2（External Effect Helper v1） |
| 渲染参数 | 28 个界面参数（32 个标量 f64，point/color 展开） |
| 平台 | EffectCraft 桌面版、effectcraft-cli（原生多线程 CPU） |

## 安装与自动加载

由于 `shape = 自定义图层` 需要跨图层选择器 `type: "layer"`，`mos_透镜` 从 v2.0.0 起由独立进程 `effectcraft-helper-mos-lens.exe` 提供。运行一键构建安装脚本：

```powershell
.\build.ps1
```

脚本会自动完成：
1. 编译 `helper/` 发布版至 `dist\effectcraft-helper-mos-lens.exe`；
2. 复制到 `%APPDATA%\EffectCraft\helpers\effectcraft-helper-mos-lens.exe`；
3. 若 `%APPDATA%\EffectCraft\Plug-ins\mos_lens.wasm` 仍存在，自动将其移至 `%APPDATA%\EffectCraft\Plug-ins-disabled\mos_lens.wasm`，避免与旧版 ID 冲突；
4. 安装开机自加载脚本到 `%APPDATA%\EffectCraft\Scripts\Startup\mos-load-helpers.jsx`。

- **重启 EffectCraft**：效果列表「MOS 形变」下会自动出现 **mos_透镜**。
- **已经开着的窗口**：无需重启，直接在菜单点击 **效果 ▸ 扫描效果辅助程序...** 即可立即生效。

## 参数（28 个界面参数 / 32 个 f64，分四组）

### 形态

| # | 参数 | id | 类型 | 默认 | 范围 / 选项 | 说明 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 形状 | `shape` | popup | 圆形 | 圆形 / 椭圆 / 多边形 / 星星 / 心形 / 自定义图层 | 选择程序几何或自定义图层轮廓 |
| 2 | 镜片大小 % | `size` | slider | 60 % | 2 – 100 | 镜片尺寸占画面短边比例（程序形状） |
| 3 | 中心 | `anchor` | point | (0.5, 0.5) | 0 – 1 | 程序形状中心点；自定义图层模式下用于微调中心放大焦点偏移 |
| 4 | 宽高比 % | `aspect` | slider | 100 % | 25 – 400 | 程序形状横纵拉伸比 |
| 5 | 形状旋转 | `shape_angle` | angle | 0° | 0 – 360 | 顺时针旋转程序形状 |
| 6 | 多边形/星角数 | `sides` | slider | 5 | 3 – 12 整数 | 多边形边数或星形尖角数 |
| 7 | 星形内径 % | `star_inner` | slider | 48 % | 15 – 90 | 星形凹谷内径相对外尖半径的比例 |
| 8 | 圆角 % | `roundness` | slider | 12 % | 0 – 100 | 多边形/星形尖角倒圆程度 |
| 9 | 中心平面 % | `center_flat` | slider | 35 % | 0 – 90 | 中间平面放大区占比；0 = 纯凸透镜，> 0 = 平顶液态玻璃 |
| 10 | 中心放大 % | `center_zoom` | slider | 125 % | 50 – 300 | 中心平面的放大镜倍率（100% = 不放大，>100% = 清晰放大，<100% = 广角缩小） |
| 11 | 内过渡羽化 % | `edge_feather` | slider | 35 % | 0 – 100 | 控制中心平面到边缘弯曲液态玻璃之间的 C¹ 过渡宽柔度（不模糊最外沿轮廓） |

### 自定义形状

| # | 参数 | id | 类型 | 默认 | 说明 |
| --- | --- | --- | --- | --- | --- |
| 12 | 自定义图层 | `custom_layer` | layer | 空 | 当 `形状 = 自定义图层` 时从中提取轮廓 |
| 13 | 提取方式 | `custom_channel` | popup | 亮度 | **亮度**（预乘 Rec.709 亮度）/ **Alpha**（透明通道） |
| 14 | 反转提取 | `custom_invert` | checkbox | 关 | 反转自定义遮罩（`1 - raw`） |
| 15 | 边缘阈值 % | `custom_threshold` | slider | 18 % | 0 – 95 %；决定自定义轮廓的切分阈值 |

### 质感

| # | 参数 | id | 默认 | 说明 |
| --- | --- | --- | --- | --- |
| 16 | 折射强度 % | `amount` | 100 % | 0 – 300 %；边缘弯曲液态玻璃的 Snell 折射位移强度 |
| 17 | 色散 % | `dispersion` | 14 % | 0 – 100 %；边缘弯曲肩部的三通道 R/G/B 色散分离 |
| 18 | 高光 % | `highlight` | 100 % | 0 – 300 %；湿润光泽与高光反射总量 |
| 19 | 边缘高光 % | `edge_highlight` | 75 % | 0 – 300 %；最外沿陡坡环光 |
| 20 | 光照角度 | `light_angle` | 135° | 0° = 右，90° = 上 |
| 21 | 边缘光 % | `rim` | 45 % | 0 – 300 %；菲涅耳掠射反光 |
| 22 | 磨砂 % | `frost` | 0 % | 0 – 100 %；半透明散射磨砂并压低高光 |
| 23 | 镜内模糊 % | `blur` | 0 % | 0 – 100 %；仅镜片内部变虚，镜外保持原样 |
| 24 | 色调 | `tint` | 浅蓝 | `[0.72, 0.88, 1.0, 1.0]`，玻璃透射染色 |
| 25 | 染色 % | `tint_amount` | 0 % | 0 – 100 % |

### 输出

| # | 参数 | id | 默认 | 说明 |
| --- | --- | --- | --- | --- |
| 26 | 采样 | `sampling` | 双线性 | 双线性 / 双三次 / 最近邻 |
| 27 | 边缘 | `edge_mode` | 拉伸边缘 | 拉伸 / 重复 / 镜像 / 透明 |
| 28 | 混合 % | `mix` | 100 % | 0 – 100 % |

## 用法与算法亮点

1. **放大镜中心 + 内过渡羽化**：
   - 中心区域按 `center_zoom` 对屏幕像素以 `(cx_mag, cy_mag)` 为中心做清晰透射放大（中心平面零畸变、无高光遮挡、默认零色散干扰）；
   - `内过渡羽化 %`（`edge_feather`）只调节中心平面（`flat`）进入边缘弯曲玻璃肩部（`u`）的幂次曲线与过渡起点 `flat_lo = flat * (1 - 0.55 * feath)`、`u = t_wide ^ (1 + 1.8 * feath)`：数值高时中心放大平滑渐变为边缘强液态折射，数值为 0 时过渡紧实分明，而**最外沿边界始终保持干净锐利的子像素抗锯齿**，不会整圈发虚。
2. **多种程序形状与熔融倒角**：
   - 圆形 / 椭圆解析求距（精确 `sd_ellipse`）；
   - 多边形 / 星星 / 心形先精确解析计算外轮廓距离 `sdf` 保证尖角和心形边缘锐利，再对内部距离场做轻量高斯平滑（`d_smooth`），消除角平分线硬折痕，弯出熔融液态玻璃效果。
3. **自定义图层 + 线性时间精确 2D 欧氏距离场（EDT）**：
   - 按 `亮度` 或 `Alpha` 阈值提取任意形状后，运行多线程 Felzenszwalb-Huttenlocher 精确 2D 距离变换与平滑，自动识别图形质心作为放大焦点，并生成自然顺滑的液态玻璃边带。
4. **已知限制（参考图层变换）**：
   - 与 `mos_灯光混合`、`mos_雨滴` 一样，EffectCraft 外部 helper 的 `layer_input` 只读取自定义图层自身画面（不含其在合成里的位置/缩放/旋转变换）。若需自定义形状随变换动画移动，请放入与主合成等大的预合成内再作为自定义图层选中。

## 自测命令

```powershell
# 1. 编译并安装
.\build.ps1

# 2. 14 项协议、形状/放大/内羽化/自定义图层与 1080p 性能自检
python tools/test_helper.py

# 3. EffectCraft 真引擎 CLI 渲染验证（先扫描 helpers 再跑 script.run）
$code = Get-Content tools\engine_check.jsx -Raw
@'
{"command":"effect.helpers.scan","params":{}}
'@ + "`n" + (@{command="script.run"; params=@{code=$code; name="engine_check.jsx"}} | ConvertTo-Json -Compress) |
  & "C:\Program Files\EffectCraft\effectcraft-cli.exe" run --commands -
```

## 许可 / License

AGPL-3.0-or-later，见仓库根目录的 `LICENSE`。
