# m3e-figcraft

把 [m3e Canvas](https://lnkiai.github.io/m3e-canvas/) 画好的 Material 3 Expressive 草图，重建进
[FigCraft](https://getartcraft.com/apps/figcraft) 里——**一块屏幕一个 Frame，一个部件一个 Frame**，
M3 的圆角、尺寸和整份配色都跟着过来；改完再把改动写回那份草图，拿回一条画布能打开的链接。
一次导入或一次导出都是一个撤销步。

```
导入   share link ──► 解码 ──► Doc ──► 图层树 ──► node.create（每屏一次）──► 图片、变量、选中
导出   FigCraft 图层 ──► 按 pluginData 标记读回 ──► 改写 Doc ──► deflate+base64url ──► share link
```

## 装

```powershell
powershell -ExecutionPolicy Bypass -File build.ps1 -Test
```

产物在 `dist/`：`figcraft-plugin.json` 与 `m3e_figcraft.wasm`（约 540 KB）。
FigCraft 里 **Plugins ▸ Development ▸ Import plugin from manifest…** 选 `dist/figcraft-plugin.json`。

要求：Rust 稳定版 + `wasm32-unknown-unknown` 目标。Windows 上没有 Visual Studio 的 C++ 工具时，
`build.ps1` 会自动用 `stable-x86_64-pc-windows-gnu` 宿主工具链（serde 的 derive 需要链接器）。

## 用

1. m3e Canvas 里画几屏，**Share ▸ Copy link**；
2. FigCraft 里 **Plugins ▸ M3E Canvas ▸ Import a share link…**，粘贴链接；
3. 选放到新页面还是当前页面，要不要顺带建配色变量，要不要缩放；
4. **Import**。不满意就 **Edit ▸ Undo**（整次导入是一步）。
5. 在 FigCraft 里改（双击部件的文字层改字、拖屏幕、拉高条或卡），然后
   **Plugins ▸ M3E Canvas ▸ Export a share link…**：拿到的链接粘回画布、交给 m3e 的 MCP，或发给同事。

| 命令 | 做什么 |
|---|---|
| Import a share link… | 读链接，重建所有屏幕；把整份草图存进页面的 `pluginData` |
| Export a share link… | 把页面上的改动写回草图，产出 `#docz=` 链接（可选：重画底板、另存 JSON） |
| What's in this link? | 只读报告：屏幕、部件数、kind 分布、配色、主题、画不出的图标 |
| Colours as variables… | 配色的 21 个 role 建成颜色变量集合 `M3E <配色名>` |
| Open the importer… | 侧栏面板：链接框 + 选项 + Import / Export link / Check / Close；出错时保留面板并显示原因，导出的链接作为可复制字段出现 |

无头也能跑：

```powershell
figcraft-cli run script.jsonl --out design.figcraft
# {"command":"plugin.import","params":{"path":"m3e-figcraft/dist"}}
# {"command":"plugin.run","params":{"id":"io.github.m3e.figcraft-import","command":"import","params":{"link":"…"}}}
# {"command":"plugin.run","params":{"id":"io.github.m3e.figcraft-import","command":"export","params":{}}}
```

## 它怎么读这份设计

- **share link**：`#docz=` 是 `deflate-raw` + 无填充 base64url 的文档 JSON；`#doc=` 是百分号编码的明文，
  两者都认，粘整条链接、只粘片段、或直接粘项目 JSON 都行（`src/link.rs`）。
- **模型**：`Doc / Frame / Group / Item` 宽松反序列化，字段全可选，旧版本存的文件也能读；序列化时
  省略空字段，因为画布的 `isProject` 会把 `null` 判成非法（`src/model.rs`）。
- **配色**：复刻 canvas 的 `paletteOf` 与 `schemeFromSeed`——7 个 preset、自定义种子色、暗色、
  三档对比度，都是同一套 CIE L\* tone 算法（`src/palette.rs`）。
- **几何**：复刻 `sizeOf` / `layoutOf` / `runCorners` / 按钮五档插值 / glyph advance 宽度估算
  （`src/metrics.rs`）。没有 DOM 时文字宽度只能估，误差几个百分点，所以部件 frame 不裁剪。
- **图层**：每个 kind 出一棵 FigCraft 图层树；能表达成 M3 auto layout 的（button、chip、listItem…）
  用 auto layout，条、卡、选择器这类有固定 keyline 的按实测坐标摆（`src/render.rs`）。
- **图标**：Material Symbols 是字体，FigCraft 没有；插件用 24 格手绘路径，按子路径拆层、按实测 ink
  盒缩放（`src/icons.rs`）。未知图标画成圆角占位，并列进报告。

## 它怎么写回去

三层 `pluginData` 标记就是索引：页面存整份草图（`m3e.doc`）、屏幕存 `Frame.id`、部件存 `Item.id`
与 kind。导出时逐层 `node.get` 读回，按 id 改写：

| 改动 | 写回哪里 | 规则 |
|---|---|---|
| 文字层（label/title/headline/text/message） | `Item.label` | 只改本来就有 label 的 kind |
| 第二行（supporting） | `Item.supporting` | 只改本来就带 supporting 的部件 |
| 部件尺寸 | `Item.size` / `Item.size2` | **只写作者设过的**：没设 `size` 的按钮保持跟文字一样宽 |
| 屏幕位置/尺寸/滚动长度 | `Frame.x` / `y` / `w` / `h` / `length` | 412×892 视为手机默认值不写 |

写不回去的（在这里新增的图层、被拖出原 run 的部件）列进返回的 `notes`，不静默丢弃。

## 约束与边界

- 沙箱里没有 WASI、网络和文件：输入只能粘贴，输出只能落在文档里（`saveFile` 也只是把文件交给
  FigCraft 的保存对话框）；一次 run 上限 1e9 fuel、64 MB 内存。
- 网页 Share 会剥掉非 http(s) 的图片数据，所以链接里通常没有像素；图片只在粘项目 JSON（带 data URL）时铺。
- 插件参数里的 `text` 最多 10,000 个字符，压缩后的链接约每屏 180 字符；12 屏用过 196M fuel（预算 1e9），
  所以大约 50 屏以内一次导入没问题，更大的设计请拆开。
- 导出比导入贵（要把部件逐个读回）：3 屏 34 部件约 640 次宿主调用、265M fuel。
- 导出只认导入过的页面：没有 `m3e.doc` 时它会说明「这页没有可写回的草图」。
- `Colours as variables` 只建变量集合，不把已有图层的填色绑上去（绑上去要逐层改写，调用量翻倍）。

## 目录

```
src/abi.rs      FigCraft 插件 ABI（figcraft 模块的导入函数，含 save_file）
src/link.rs     share link / JSON → Doc
src/export.rs   图层读回 → 改写 Doc → 重编码链接
src/model.rs    m3e 的 Doc / Frame / Group / Item
src/palette.rs  M3 配色方案（preset + 种子色生成）
src/metrics.rs  尺寸、布点、圆角、文字宽度估算
src/render.rs   kind → 图层树
src/icons.rs    图标矢量
src/kit.rs      node.create 参数树构造器
src/lib.rs      命令、面板、导入与导出流程
```
