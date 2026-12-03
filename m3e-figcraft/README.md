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

产物在 `dist/`：`figcraft-plugin.json` 与 `m3e_figcraft.wasm`（约 570 KB）。
FigCraft 里 **Plugins ▸ Development ▸ Import plugin from manifest…** 选 `dist/figcraft-plugin.json`。

**别导入仓库根目录的 `figcraft-plugin.json`**：它旁边没有 `.wasm`，FigCraft 会报
「没有 WebAssembly 模块」。清单里的 `main` 是相对清单的，模块只在 `dist/` 里跟它放在一起。

要求：Rust 稳定版。`wasm32-unknown-unknown` 目标缺失时 `build.ps1` 会用 `rustup target add`
自动装上（离线时装不上会给出提示）。Windows 上没有 Visual Studio 的 C++ 工具时，脚本会自动用
`stable-x86_64-pc-windows-gnu` 宿主工具链跑测试（serde 的 derive 需要链接器），并且不依赖
`~/.cargo/bin` 已经在 `PATH` 里。

## 用

1. m3e Canvas 里画几屏，**Share ▸ Copy link**；
2. FigCraft 里 **Plugins ▸ M3E Canvas ▸ 导入分享链接…**，粘贴链接；
3. 选放到新页面还是当前页面，要不要顺带建配色变量，要不要缩放；
4. **导入**。不满意就 **Edit ▸ Undo**（整次导入是一步）。
5. 在 FigCraft 里改（双击部件的文字层改字、拖屏幕、拉高条或卡），然后
   **Plugins ▸ M3E Canvas ▸ 导出分享链接…**：拿到的链接粘回画布、交给 m3e 的 MCP，或发给同事。

链接框也认**项目 JSON**：把 `.m3e.json` 的内容整段粘进去就行。FigCraft 给插件的文本参数上限
10,000 字符，小文件直接粘；更大的文件先用 `tools/make-link.ps1` 压成链接——12 屏 / 108 部件的
27 KB JSON 压出来只有 2,209 字符。

想直接从磁盘**选文件**，用配套脚本（插件没有文件系统权限，弹不出「打开」对话框，这一步由脚本补上）：

```powershell
tools\import-json.bat        # 双击，或：
powershell -ExecutionPolicy Bypass -File tools/import-json.ps1
# 也可以直接给路径：
powershell -ExecutionPolicy Bypass -File tools/import-json.ps1 samples/pantry.m3e.json
```

它会打开系统的文件选择框，读完把文件压成 `#docz=` 链接并**复制到剪贴板**；回到 FigCraft，
在「导入分享链接…」或「打开导入面板…」里 Ctrl+V、点导入即可。

**粘文件路径没用**：`C:\…\pantry.m3e.json` 只是一串文字，插件读不到磁盘；输入框要的是链接或
JSON 的**内容**。粘路径时插件会直接提示这一点。

| 命令 | 做什么 |
|---|---|
| 导入分享链接… | 读链接，重建所有屏幕；把整份草图存进页面的 `pluginData`；`action` 变成原型交互 |
| 导出分享链接… | 把页面上的改动写回草图，产出 `#docz=` 链接（可选：重画底板、另存 JSON） |
| 生成 M3 组件库… | 在新页上按类摆好 **36 种部件的组件**（有变体的合成组件变体），之后从 Assets 拖实例用 |
| 插入部件… | 选部件 / 变体 / 文字 / 图标，在当前视口中心放一个（表单版） |
| M3 部件面板… | 侧栏面板：同样的选择，点「插入」就放一个 |
| 链接里有什么？ | 只读报告：屏幕、部件数、kind 分布、配色、主题、画不出的图标 |
| 配色转成变量… | 配色的 21 个 role 建成颜色变量集合 `M3E <配色名>` |
| 打开导入面板… | 侧栏面板：链接框 + 选项 + 导入 / 导出链接 / 检查 / 关闭；出错时保留面板并显示原因，导出的链接作为可复制字段出现 |

## 在 FigCraft 里直接画：M3 预设

插件不只做导入导出，还把 m3e 的 36 种部件做成了 FigCraft 能直接用的预设。

**建一套组件**：`生成 M3 组件库…` 在新页 `M3 Kit` 上按类摆好 36 个组件，名字是
`M3/<类>/<部件>`（`M3/操作/按钮`）；有变体的（filled / tonal / elevated / outlined / text）
合成**组件变体**，在 Assets 面板里改一下变体属性就能切。之后：

- **同一个文件**：从左侧 Assets 拖组件实例到画布，改文字、换变体、覆盖尺寸；
- **别的文件**：把这个文件存成 `.figcraft`，在 Assets ▸ Libraries 里 **Publish** 一次，
  别的文件 **Add** 这个库，就能跨文件拖；改主组件，所有实例跟着变。

**随手插一个**：`M3 部件面板…` 打开侧栏面板，选部件、变体、文字、图标、配色，点 **插入**
就在当前视口中心放一个（选中、一次撤销步）；`插入部件…` 是同一件事的表单版，
适合跑脚本或记快捷键。配色按 m3e 的 7 个 preset 生成，可选暗色。

**拖拽的边界**：FigCraft 没有 m3e 那种自绘的部件面板，插件也监听不到画布上的拖放。
"拖"来自**组件实例**（Assets），面板走的是"点一下放到视口"；前者负责可维护的预设，
后者负责手快。

## 动效：m3e 的 action → 原型交互

m3e 的动效是预览时的运行时（涟漪、按压缩放、弹簧圆角、屏幕过渡），数据里只留下
`action` / `actions` 和 `theme.motion`。导入时插件把 taps 变成 FigCraft 的**原型交互**，
点 **Present** 就能像 m3e 预览那样点着走：

| m3e | FigCraft |
|---|---|
| `slide` / `slideLeft` / `slideUp` / `slideDown` | `push` + 方向（420 ms） |
| `fade` | `dissolve`（300 ms） |
| `expand` | `smartAnimate` |
| `none` | `instant` |
| 缓动 `cubic-bezier(0.2, 0, 0, 1)` | `customBezier` |
| `motion: "expressive"`（SPRING 360/26/1） | `customSpring` |
| `to: "back"` | `back` + 反向 `push` |
| `to: "link"` | `openUrl` |

`to: "menu"` 是部件自己的菜单，不建交互。**做不了**的是运行时的那层：涟漪、loading 的逐帧
morph、弹簧跟随——插件没有时钟/定时器，也没有建关键帧轨道的 API；能做到的是**状态之间**的动画。

无头也能跑：

```powershell
figcraft-cli run script.jsonl --out design.figcraft
# {"command":"plugin.import","params":{"path":"m3e-figcraft/dist"}}
# {"command":"plugin.run","params":{"id":"io.github.m3e.figcraft-import","command":"import","params":{"link":"…"}}}
# {"command":"plugin.run","params":{"id":"io.github.m3e.figcraft-import","command":"export","params":{}}}
```

脚本/CLI 传参用界面上的中文值（清单里的下拉选项就是这些）：
`"place":"新页面"`、`"kind":"按钮"`、`"variant":"色调"`、`"palette":"紫色"`。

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
- 「配色转成变量」 只建变量集合，不把已有图层的填色绑上去（绑上去要逐层改写，调用量翻倍）。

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
