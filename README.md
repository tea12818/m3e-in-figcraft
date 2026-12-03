# m3e Canvas ⇄ FigCraft

本仓库把 [m3e Canvas](https://github.com/lnkiai/m3e-canvas)（Material 3 Expressive 草图板，Next.js + React）
解读了一遍，并为 [FigCraft](https://github.com/storytold/figcraft)（Rust/egui 的开源设计工具，插件是
WebAssembly + JSON manifest）写了一个**双向**插件：

- **导入**：把 m3e 画好的设计，在 FigCraft 里重建成真正的图层；
- **导出**：把在 FigCraft 里改过的文字、尺寸、屏幕位置写回那份设计，产出画布能直接打开的 share link。

![导入结果（Green 配色，浅色）](docs/images/import-light.png)

## 三块内容

| 目录 | 是什么 |
|---|---|
| [`m3e-canvas-main/`](m3e-canvas-main) | 被解读的 m3e Canvas 源码（MIT，未改动） |
| [`m3e-figcraft/`](m3e-figcraft) | FigCraft 插件（Rust → wasm32），产物在 `m3e-figcraft/dist/` |
| [`docs/`](docs) | 项目解读与插件说明 |

## 文档

- [m3e Canvas 解读](docs/m3e-canvas-解读.md)：数据模型（Doc/Frame/Group/Item、36 种 kind）、
  `sizeOf` / `layoutOf` / 磁吸圆角、配色生成、渲染与交互、Share link 格式、Prompt 生成器、Tidy、MCP。
- [m3e Canvas 解读与 FigCraft 插件实现](docs/m3e-canvas-与-figcraft插件.md)：上面那份的摘要，
  加上插件的完整链路、回程（导出）的字段级规则、数值级映射表、用法、验证结果与已知边界。

## 插件速览

```
share link ──► 解码(deflate+base64url) ──► Doc ──► 配色/几何复刻 ──► 图层树 ──► node.create
                                                                              │
     链接 ──◄─ 重编码(deflate+base64url) ──◄─ 按标记读回图层 ◄── 你在 FigCraft 里改的东西 ◄┘
```

**导入**（`导入分享链接…`）

- 一块屏幕 = 一个 FigCraft Frame，一个部件 = 一个 Frame（M3 圆角、尺寸、role 配色）；
- 一次导入是**一个撤销步**；可选把配色的 21 个 role 建成 FigCraft 颜色变量；
- 页、屏、部件三层都写下 `pluginData` 标记（`m3e.doc` / `m3e.frame` / `m3e.item`），这就是回程的索引；
- 部件的 `action` 同时变成 FigCraft 原型交互（跳转/back/外链，过渡与缓动照画布），**Present** 能点着走；
- 本机的 `.m3e.json` 想选文件：双击 `tools\import-json.bat`（或 `tools/import-json.ps1`），它打开系统文件选择框，把文件压成链接放进剪贴板，回 FigCraft 粘一下即可。

**导出**（`导出分享链接…`）

- 改过的文字（含第二行 supporting）、你亲自设过的尺寸、屏幕位置与滚动长度，按 id 写回那份 sketch；
- 侧栏面板把新链接作为**可复制字段**列出来；勾 `board` 还会用改后的 sketch 重画底板；
- 画不回去的（在这里新增的图层、被拖出原 run 的部件）进 `notes`，不会静默丢弃。

面板（`打开导入面板…`）把两条路放在一起：链接框、放哪儿、图标/变量开关，导入 / **导出链接** / 检查 / 关闭。

**搭界面**（`生成 M3 组件库…` / `M3 部件面板…`）：36 种 m3e 部件能直接变成 FigCraft 的组件
（有变体的合成组件变体，拖实例用、改主组件全库更新），也能从侧栏面板选部件、变体、文字、
图标和配色，点一下放到当前视口中心。

```powershell
cd m3e-figcraft
powershell -ExecutionPolicy Bypass -File build.ps1 -Test
# FigCraft ▸ Plugins ▸ Development ▸ Import plugin from manifest… ▸ m3e-figcraft/dist/figcraft-plugin.json
```

## 样例与自检

- [`samples/pantry.m3e.json`](samples/pantry.m3e.json)：3 屏 / 34 部件，含一张 data URL 图片，覆盖全部命令；
- [`samples/twelve-screens.m3e.json`](samples/twelve-screens.m3e.json)：12 屏 / 108 部件，用来量 1e9 fuel 的余量。

```powershell
# 项目 JSON → 和网页 Share 完全一样的链接
powershell -ExecutionPolicy Bypass -File tools/make-link.ps1 samples/pantry.m3e.json

# 想从磁盘选文件：打开系统文件选择框，压成链接并复制到剪贴板
powershell -ExecutionPolicy Bypass -File tools/import-json.ps1

# 导出结果的两道自检
python tools/check-export.py run.log   # 按画布 lib/project.ts 的规则逐条检查
python tools/round-trip.py run.log     # 把 #docz= 解回来，与 sketch 逐字段比对
```

`figcraft-main/` 是 FigCraft 源码，用来说明插件 API 与命令 id（`docs/plugins.md`、`figcraft-cli commands`）。
