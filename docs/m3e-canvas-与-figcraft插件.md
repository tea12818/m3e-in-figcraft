# M3E Canvas 解读与 FigCraft 插件实现

> 本文件说明三件事：**m3e Canvas 是什么**、**它怎么把设计存成一份数据**、**这份数据如何变成 FigCraft 插件里的一层一层的图层**。
> 项目的逐文件解读在 [`m3e-canvas-解读.md`](m3e-canvas-解读.md)（约 1.25 万字，含数据模型、配色、渲染、Share link、Prompt、MCP 的细节）。
> 插件本体在 [`../m3e-figcraft/`](../m3e-figcraft)，产物在 [`../m3e-figcraft/dist/`](../m3e-figcraft/dist)。

---

## 一、被解读的项目：m3e Canvas

**一句话**：一个纯前端、纯静态的 Material 3 Expressive「草图板」——把手机/桌面屏幕上的 M3 部件拼起来，点着走一遍流程，再把整份设计转成一段给 AI 编码工具（Claude Code / Codex / Gemini CLI / Cursor）的提示词。

| 项 | 内容 |
|---|---|
| 来源 | <https://github.com/lnkiai/m3e-canvas>，MIT |
| 技术栈 | Next.js 16.4.6（静态导出）、React 19.3.1、TypeScript 7、Tailwind 4、motion 14、Vitest 5 |
| 运行方式 | `npm install && npm run dev`；`npm run build` 输出纯静态 `out/`，可挂在任意静态站点 |
| 数据存放 | 全部在浏览器（IndexedDB / localStorage）；分享靠 URL fragment，不上传任何东西 |
| 关键目录 | `lib/`（模型、配色、提示词、整理、宽度估算）、`components/`（部件渲染与编辑器）、`app/`、`packages/mcp/`（MCP server） |

### 1. 数据模型：一份 Doc 就是整张画板

`lib/tokens.ts` 定义了全部结构（约 2800 行，模型的单一真相）：

```ts
type Doc = {
  frames: Frame[];        // 屏幕（手机 412×892 / 桌面 1280×800）
  groups: Group[];        // 部件的「连续段」：同一轴上按 GAP=3 排开的一串部件
  paletteKey: string;     // 7 个内置配色之一，或 "custom"
  customPalette?: Palette;// 自己调出来的配色
  frame: "blank" | "phone";
  platform?: "android" | "web";
  title: string; brief: string;
  theme?: Theme;          // dark / contrast / shape / font / motion
};

type Group = { id; x; y; axis: "x" | "y"; items: Item[]; free?; pos? };
type Item  = { id; kind: Kind; label; icon; icon2?; variant; size?; size2?;
               tabs?; selected?; checked?; value?; fill?; src?; layout?; count?; … };
```

- **`Kind` 共 36 种**：button、iconButton、fab、extendedFab、splitButton、fabMenu、chip、topAppBar、bottomNav、navRail、toolbar、tabs、searchBar、card、listItem、box、bottomSheet、dialog、snackbar、textField、select、switch、checkbox、radio、slider、datePicker、timePicker、text、image、carousel、camera、map、divider、loadingIndicator、linearProgress、circularProgress。
- **尺寸推导**：`KIND_SPEC` 给出每种 kind 的固有宽高、圆角、是否有 variant/label/supporting/icon、连接规则；`sizeOf(it, widths)` 再按 `size` / `size2` 覆盖。文字类部件（button、chip、text…）的宽度由 `lib/widths.ts` 用一张 glyph advance 表**估**出来（无 DOM 时，MCP 与插件都靠它）。
- **布点**：`layoutOf(g, widths)` 把 `Group` 沿 `axis` 逐个排开、间距 `GAP=3`；`free` 组用 `pos` 记录自由偏移。`frameOfGroup` 用「段的中心落在哪个 Frame」判定归属。
- **磁吸与圆角**：相邻同类部件会「融合」成一条 run，`runCorners()` 让两端圆大、中间圆小（外 28 / 内 8，按 `scaleR()` 随形状主题缩放）。

### 2. 配色：一个种子色生成整套 M3 方案

`lib/color.ts` 不依赖任何第三方：把种子色转 CIE L\*/LCH，按 Material 各 role 的固定 tone 取色，色度过大就按 ×0.88 迭代压进 sRGB，`schemeFromSeed(seed, {dark, contrast})` 生成 light/medium/high 对比度与暗色。7 个内置 preset（purple/blue/green/coral/amber/teal/mono）是手写值，`paletteOf()` 负责在 preset、自定义、暗色、对比度之间做选择。

### 3. Share link：设计藏在 URL 的 `#` 后面

```
https://lnkiai.github.io/m3e-canvas/#docz=<base64url(deflate-raw(JSON))>
                                    #doc=<percent-encoded JSON>   ← 不能压缩时的降级
```

`shareable()` 只丢掉 `noteHistory` 与非 http(s) 的图片 `src`——所以链接里没有像素数据。**这正是插件读输入的方式**：把整条链接粘进来，插件自己解压、解析、重建。

### 4. 渲染与提示词

`components/Preview.tsx` / `M3Node.tsx` 把每个 Item 画成真正的 M3 部件（配色 role、圆角、涟漪、按压态、滚动 pin、栈式导航）；`lib/prompt.ts`（17.8 万字符）把同一份 Doc 翻译成四语（英/日/中/韩）的 brief——`app/`、MCP server 和「复制提示词」按钮共用它。**也就是说：这份 Doc 既能画，也能读成文字规格。插件走的是第一条路。**

见 [`m3e-canvas-解读.md`](m3e-canvas-解读.md) 第 3–7 节。

---

## 二、为 FigCraft 做的插件：m3e-figcraft

### FigCraft 是什么，插件又是什么

FigCraft 是 Rust（egui）写的开源 Figma 级设计工具；它的**插件是 WebAssembly 模块 + 一个 JSON manifest**，跑在 wasmi 沙箱里（无 WASI、无文件、无网络），只能通过 FigCraft 的命令（`figcraft-cli commands` 列出的同一套 id）操作文档；一次 run 的所有改动是**一个撤销步**。

| manifest 字段 | 本插件取值 |
|---|---|
| `id` / `name` | `io.github.m3e.figcraft-import` / `M3E Canvas` |
| `api` | `7`（面板 2、组件 3、菜单 4、行与 SVG 6、时间 7；本机 0.19.0 运行的正是 API 7） |
| `permissions.access` | `write`（另加 `saveFile: true`，导出时可把 JSON 交给 FigCraft 保存对话框） |
| `permissions.commands` | `page.add` `page.select` `page.list` `node.create` `node.set` `node.get` `node.find` `image.place` `select.set` `edit.delete` `view.zoomSelection` `variable.createCollection` `variable.create` |

四条命令 + 一个面板（**双向**）：

| 命令 | 作用 |
|---|---|
| **导入分享链接…** | 链接 → FigCraft：一块屏幕 = 一个 Frame，一个部件 = 一个 Frame；同时把整份 sketch 存进页面的 `pluginData` |
| **导出分享链接…** | FigCraft → 链接：把页面上的改动写回 sketch，产出画布能直接打开的 `#docz=` 链接（可选：重画底板、另存 JSON） |
| **链接里有什么？** | 只读报告：标题、屏幕尺寸、部件数、kind 分布、配色、主题、插件画不出的图标名 |
| **配色转成变量…** | 把配色的 21 个 role 建成 FigCraft 颜色变量集合（`M3E <配色名>`） |
| **打开导入面板…** | 侧栏面板：链接输入框、放哪儿、图标/变量开关，导入 / **导出链接** / 检查 / 关闭；出错保留面板并显示原因，导出的链接作为可复制字段出现 |

### 输入 → 输出的完整链路

```
share link  ──►  link.rs      ① 剥 #docz= / #doc=，base64url 解码，raw-deflate 解压（miniz_oxide）→ JSON
             ──►  model.rs     ② 宽松反序列化：Doc / Frame / Group / Item（字段全可选，旧文件也能读）
             ──►  palette.rs   ③ 复刻 paletteOf + schemeFromSeed（CIE L* tone、色域裁剪、暗色、三档对比度）
             ──►  metrics.rs   ④ 复刻 sizeOf / layoutOf / 圆角 / 按钮五档插值 / glyph advance 宽度估算
             ──►  render.rs    ⑤ 每个 kind → 一棵 FigCraft 图层树（auto layout 或实测坐标、role 配色）
             ──►  icons.rs     ⑥ 图标画成矢量：24 格手绘路径，按子路径拆层、按实测 ink 缩放
             ──►  kit.rs       ⑦ 组装 node.create 参数树（x/y/width/height/characters/path/props/children）
             ──►  lib.rs       ⑧ 逐屏 node.create → 图片 image.place → 建变量 → 选中并缩放
```

### 回程：改动怎么写回 sketch

导入时写三层标记，导出时按标记找回来：

| 层级 | `pluginData` | 内容 |
|---|---|---|
| 页面 | `m3e.doc` / `m3e.base` / `m3e.scale` | 整份 sketch 的原始 JSON、链接前缀（默认画布官网）、导入时的缩放 |
| 屏幕 Frame | `m3e.frame` | 它对应的 `Frame.id`（屏幕备注另存 `m3e.screenNote`） |
| 部件 Frame | `m3e.item` / `m3e.kind` | 它对应的 `Item.id` 与 kind |

导出时逐层读回（`node.get`）→ 按 id 在 sketch 里定位 → 覆盖这些字段：

| 改动 | 写回哪里 | 规则 |
|---|---|---|
| 部件文字（`label` / `title` / `headline` / `text` / `message`） | `Item.label` | 只改作者原本有 `label` 的 kind |
| 第二行文字（`supporting`） | `Item.supporting` | 只有本来就带 supporting 的部件 |
| 部件自身尺寸 | `Item.size` / `Item.size2` | **只写作者设过的**：没设 `size` 的按钮保持「跟文字一样宽」；`size2` 只对高度类 kind 生效 |
| 屏幕位置 / 尺寸 / 滚动长度 | `Frame.x` / `y` / `w` / `h` / `length` | 412×892 视为手机默认值不写；高于 892 写 `length` |

`导出分享链接…` 的返回：

```json
{"link":"https://lnkiai.github.io/m3e-canvas/#docz=…","json":"{…}","screens":3,"parts":34,
 "labels":2,"sizes":3,"redrawn":0,"notes":["…"],"title":"Pantry","base":"…"}
```

- `link` 就是画布 Share ▸ Copy link 会产出的那种链接：文档 → `deflate-raw` → base64url（无填充），
  所以**粘回画布、交给 m3e 的 MCP server、发给同事**都直接用。
- `notes` 列出画布装不下的改动（在这里新增的图层、被拖出原 run 的部件），不会静默丢弃。
- `board: true` 会用改后的 sketch **重画底板**（替换原来的屏幕，一个撤销步），让文件和链接不再各说各话。
- `file: true` 把 JSON 交给 FigCraft 的保存对话框（插件永远拿不到路径）。

三条不变量：**一次 run 一个撤销步**；**链接与 sketch 同源**（页面里存的就是它）；**画布能读**
（`tools/check-export.py` 按 `lib/project.ts` 的校验规则逐条检查，`tools/round-trip.py` 再把
`#docz=` 解回来逐字段比对）。

### 数值级映射（插件实际用的规则）

| m3e | FigCraft 图层 | 关键数值 |
|---|---|---|
| `Frame` | `frame`（clip） | 412×892 / 1280×800；`length` 更长时做滚动屏；圆角 40/28；填 `bg` 或 `surface` |
| `Group` 里的连续段 | 各自独立 frame，按 `layoutOf` 定位 | 间距 `GAP=3`；两端外圆角、中间内圆角 |
| `button` | frame + auto layout + 图标 + 文字 | 高度按 M3 五档插值（32/40/56/96/136），padding/icon/font 同步插值 |
| `chip` | 同上，leading 侧更窄 | 32/40/56 三档；选中画 `check` |
| `card` | frame + 顶部图片带 + headline + supporting | padding 20，媒体 28% 宽，间距 12/4 |
| `listItem` | frame + 40dp 圆底图标 + 两行文字 + 尾部图标/开关 | 高度 72，圆角 28 |
| `topAppBar` | frame + leading/trailing 图标 + 标题 | 状态栏 24 + 64/112/152 三档，字号 22/24/28 |
| `bottomNav` / `navRail` | frame + 64×32 选中指示 pill + 图标 + 12dp 标签 | 选中 `secondaryContainer` / `onSecondaryContainer` |
| `searchBar` `textField` `select` | frame + 图标 + 文字 + 尾部图标 | 56 高；outlined 用 `outline` 1dp 描边，filled 用 `surfaceContainerHighest` |
| `switch` `checkbox` `radio` `slider` | frame + 轨道/方块/圆环 + 滑块 | 52×32 轨道、18dp 勾选块、20dp 单选、20dp 滑块 |
| `datePicker` `timePicker` | frame + 日历/表盘 + 数字 + 动作 | 328 宽日历、304×472 表盘、256 表盘圆 |
| `linearProgress` `circularProgress` `loadingIndicator` | frame + 轨道 + 活动段（SVG 弧） | 轨道 4dp、按 `value` 截取 |
| `text` | frame + 一个 hug 文字层 | 字号取 `size`（14/16/22/28/32/45/57），bold 700 |
| `image` / `card.src` | frame + `image.place {data, target, mode:"fill"}` | data URL 去前缀，直接铺在盒子的 fills 上（保留圆角） |
| 图标（Material Symbols 名） | 一层或多层 vector | 24 格手绘；按子路径拆分、按 ink 盒缩放；未知名画成圆角占位 |

### 与项目作者的取舍不同之处

- **不猜宽度**：m3e 在编辑器里用 DOM 实测文字宽度，插件没有 DOM，于是照抄 `lib/widths.ts` 的 em 估算表——这也是 m3e 自己的 MCP server 用的办法。
- **不硬套 auto layout**：M3 里能用 auto layout 表达的（button/chip/listItem…）就用，条、卡、选择器这类有固定 keyline 的按实测坐标摆。
- **不画不能画的东西**：插件没有网络，链接里也没有像素；图片只在粘贴的 JSON 带 data URL 时才铺，并把「画不出的图标名」写进 `inspect` 报告而不是静默失败。

---

## 三、怎么用

### 装插件（两种方式）

```powershell
# 1) 构建（Windows；无 Visual Studio 时用 GNU host toolchain）
cd m3e-figcraft
powershell -ExecutionPolicy Bypass -File build.ps1 -Test   # -Test 先跑单元测试

# 2) 在 FigCraft 里导入
#    Plugins ▸ Development ▸ Import plugin from manifest…
#    选 m3e-figcraft/dist/figcraft-plugin.json
```

`dist/` 里只有两样东西：`figcraft-plugin.json` 与 `m3e_figcraft.wasm`（约 570 KB）。
清单的 `main` 是相对清单解析的，所以**要导入的是 `dist/figcraft-plugin.json`**；导入仓库根目录那份
同名清单时旁边没有 wasm，FigCraft 会报「没有 WebAssembly 模块」。构建脚本会把
`wasm32-unknown-unknown` 目标补齐（`rustup target add`），并在 `~/.cargo/bin` 不在 `PATH` 时
自己去找 `cargo` / `rustup`，所以从没装过该目标的机器也能一次跑通。

### 导入一份设计

1. 打开 <https://lnkiai.github.io/m3e-canvas/>，画几屏，右上 **Share ▸ Copy link**；
2. FigCraft 里 **Plugins ▸ M3E Canvas ▸ 导入分享链接…**，粘贴链接；
3. 「放到哪里」选「新页面」（默认，会新建一页 `M3E <标题>`）或「当前页」；
4. 可选：`Add the palette as colour variables`（建 21 个颜色变量）、`Scale`（0.25–4，整份缩放）、`Place the sketch's pictures`；
5. 一次 run 全部落在一个撤销步：不满意就 **Edit ▸ Undo**。

链接框也认**项目 JSON**：把 `.m3e.json` 的内容整段粘进去即可。FigCraft 给插件的 `text` 参数
上限 10,000 字符，小文件直接粘；更大的文件先用 `tools/make-link.ps1` 压成链接——12 屏 / 108 部件
的 27 KB JSON 压出来只有 2,209 字符。

想从磁盘**选文件**：插件没有文件系统权限，弹不出「打开」对话框，配套的
`tools/import-json.ps1`（双击 `tools/import-json.bat` 也行）负责这一步——它打开系统文件选择框，
把选中的 JSON 压成链接并复制到剪贴板，回到 FigCraft 里 Ctrl+V 再点导入即可。粘文件路径没用，
输入框要的是链接或 JSON 的内容。

导入还会把部件上的 `action` / `actions` 变成 FigCraft 的**原型交互**：`slide*` → `push` + 方向、
`fade` → `dissolve`、`expand` → `smartAnimate`、`none` → `instant`；时长与缓动照画布
（420 ms、`cubic-bezier(0.2, 0, 0, 1)`，`expressive` 换成 `customSpring` 360/26/1）。
`to: "back"` 用 `back` + 反向 push，`to: "link"` 用 `openUrl`；`to: "menu"` 是部件自己的菜单，
不建交互。之后在 FigCraft 里 **Present** 就能点着走，和 m3e 的预览一个用法。

运行时的那层动效（涟漪、按压缩放、loading 的逐帧 morph、弹簧跟随）插件做不了——它没有时钟和
关键帧 API；能做的只是状态之间的过渡。

侧栏面板（`打开导入面板…`）把同样的选项做成常驻面板：链接粘一次会记住，**检查** 先只看报告，**导入** 再落盘。

### 不开画布，直接在 FigCraft 里搭

插件把 m3e 的 36 种部件也做成了 FigCraft 的预设，两条路：

- **`生成 M3 组件库…`**：在新页 `M3 Kit` 上按类摆好 36 个**组件**，命名
  `M3/<类>/<部件>`；有变体的（filled / tonal / elevated / outlined / text）用
  `component.combineVariants` 合成**组件变体**。之后从 Assets 拖实例进画布，改文字、
  换变体、覆盖尺寸；把这个文件 **Publish** 成库（Assets ▸ Libraries），别的文件
  **Add** 之后就能跨文件拖，改主组件所有实例跟着变。
- **`M3 部件面板…` / `插入部件…`**：选部件、变体、文字、图标、配色（7 个 preset，可暗色），
  在当前视口中心放一个，选中、一次撤销步。面板适合连着摆，表单/命令行适合记快捷键和脚本。

拖拽这件事要说清：FigCraft 没有 m3e 那种自绘部件面板，插件也监听不到画布上的拖放。
**拖**来自组件实例（Assets），**点一下放到视口**来自插件面板；前者是可维护的预设，
后者是手快。两者用的是同一个渲染器（`src/render.rs`），所以摆出来的部件和导入的部件长得一样。

### 编辑后写回画布

1. 在 FigCraft 里改：双击部件的文字层改字、拖屏幕 Frame 换位置、拉高条或卡；
2. **Plugins ▸ M3E Canvas ▸ 导出分享链接…**（或侧栏面板里的 **导出链接**）；
3. 拿到的 `link` 直接粘进画布地址栏的 `#docz=`、发给同事，或交给 m3e 的 MCP server；
   面板会把链接作为一个可复制的字段列出来；
4. 想同时把底板也按改后的 sketch 重画，把 `board` 打勾（`导出分享链接…` 的表单里）；
5. 想留一份 JSON 备份，把 `file` 打勾——FigCraft 自己的保存对话框会问放哪儿。

能写回什么、写到哪一层，见上一节「回程」。不能写回的（在这里新增的图层、被拖出原 run 的部件）
会出现在 `notes` 里。

### 从命令行验证（本仓库实际跑过的路径）

```powershell
# 造一条和网页 Share 完全一样的链接
powershell -ExecutionPolicy Bypass -File tools/make-link.ps1 samples/pantry.m3e.json

# 用 figcraft-cli 无头跑一遍：导入 + 报告 + 出图
figcraft-cli run work/run1.json --out work/pantry.figcraft
figcraft-cli render work/pantry.figcraft --out work/pantry.png --page "M3E Pantry" --scale 1.2
```

---

## 四、验证与已知边界

| 项 | 结果 |
|---|---|
| 单元测试 | `cargo test` **26 项全过**（链接解码／重编码、配色生成、尺寸推导、run 圆角、图标 ink 盒、导入树结构、导出只写作者设过的尺寸、面板容错） |
| 端到端（导入） | 3 屏 / 34 部件的 `samples/pantry.m3e.json`：`calls: 104`、`fuel: 67.2M`（上限 1e9）、1 张图片铺进卡片、21 个颜色变量、244 个图层 |
| 端到端（导出） | 同一页改 1 处尺寸后导出：`calls: 638`、`fuel: 265M`、链接 3,194 字符；`check-export.py` 报 **0 个问题**，`round-trip.py` 解回来与 sketch **逐字段相同** |
| 端到端（大样例） | 12 屏 / 108 部件的 `samples/twelve-screens.m3e.json`：`calls: 53`、`fuel: 196.0M`、864 个图层——余量约 5 倍 |
| 底板重画 | `board: true` 后页面仍是 3 屏 / 242 图层，图标与图片都在，且页面里存着的 sketch 换成改后的版本 |
| 渲染核对 | 见 [`images/import-light.png`](images/import-light.png) 与 [`images/import-dark.png`](images/import-dark.png)（暗色 + Purple 配色） |
| 沙箱约束 | 无 WASI/网络/文件；一次 run 上限 1e9 fuel、64 MB 内存、16 MB/字符串、1000 条日志 |

已知边界（都是有意为之，不是缺陷）：

- **卡片/图片的圆角**：图片是按 `image.place` 铺在盒子的 fills 上，圆角由盒子给；顶部图片带只圆上沿，下沿由卡的 clip 收边——这与 M3 的 keyline 一致。
- **图标是手绘的**：Material Symbols 是字体，FigCraft 没有该字体；插件用 24 格手绘近似，未知图标画成圆角占位并记进 `inspect` 的 `iconsWithoutGlyph`。
- **文字宽度是估的**：无 DOM，误差几个百分点；因此部件 frame 不裁剪，长一点也读得到。
- **图片**：网页 Share 会剥掉非 http(s) 的图片数据，所以链接里通常没有像素；只有直接粘项目 JSON（带 data URL）时才会铺图。
- **不绑定变量**：「配色转成变量」 只建变量集合，不把图层的 fill 绑上去——绑上去需要按 id 逐层改写，会把一次 run 的调用量翻倍，且后续改配色会改掉已画好的图。
- **链接长度上限**：FigCraft 给插件的 `text` 参数最多 10,000 个字符。压缩后的链接大约每屏 180 字符，所以 ~50 屏以内没问题；更大的设计请拆成几个项目分别导入（`fuel` 也在此列：12 屏用了 196M，1e9 的预算大约对应 50–60 屏）。
- **导出只认导入过的页面**：页面没有 `m3e.doc` 标记时，`导出分享链接…` 会直接说明「这页没有可写回的 sketch」，不会凭空造文档。
- **导出成本**：一次导出要把页面上的部件逐个读回（3 屏 34 部件约 640 次宿主调用、265M fuel），比导入贵得多；屏幕很多时请分页导出。

---

## 五、目录

```
m3e-canvas-main/            被解读的 m3e Canvas 源码（未改动）
m3e-figcraft/               FigCraft 插件（Rust / wasm32）
  src/{abi,link,export,model,palette,metrics,render,icons,kit,lib}.rs
  figcraft-plugin.json      manifest（api 7）
  build.ps1                 构建 dist/
  dist/                     figcraft-plugin.json + m3e_figcraft.wasm
samples/pantry.m3e.json     三屏样例（含 1 张 data URL 图片）
tools/make-link.ps1         把项目 JSON 变成 share link
tools/import-json.ps1       选一个项目 JSON 文件，压成链接并复制到剪贴板
tools/check-export.py       按画布的 isProject 规则检查导出结果
tools/round-trip.py         把导出的链接解回来，与 sketch 逐字段比对
tools/read-export-log.py    从 figcraft-cli 的日志里读出 export 的返回
docs/m3e-canvas-解读.md      m3e Canvas 逐文件解读（1.25 万字）
docs/m3e-canvas-与-figcraft插件.md  ← 本文件
docs/images/*.png           导入结果渲染图
figcraft-main/              FigCraft 源码（插件 API 与命令的权威参考）
```
