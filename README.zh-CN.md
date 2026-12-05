<p align="center">
  <img src="assets/showcase/readme-hero.png" alt="Kadro — 面向 AI 智能体的纯 Rust 无头 Figma 与架构图引擎" width="100%" />
</p>

<h1 align="center">Kadro</h1>

<p align="center">
  <strong>面向 AI 智能体与开发者的纯 Rust 无头 Figma、自动布局、架构图、矢量图表与视觉质量检查引擎 —— 单一二进制集成 CLI、实时预览工作室与 5 工具 MCP 服务器。</strong>
</p>

<p align="center">
  <a href="https://sinfinal.github.io/kadro/"><img src="https://img.shields.io/badge/▶_在线体验-纯_Rust_WASM_演练场-6366f1?style=for-the-badge" alt="打开在线 WASM 演练场" /></a>
</p>

<p align="center">
  <a href="README.md">English</a> · <strong>简体中文</strong> · <a href="https://sinfinal.github.io/kadro/">在线 WASM 演练场</a> · <a href="docs/dsl-reference.md">DSL 语法手册</a> · <a href="docs/lint-rules.md">12 项视觉检查规则</a> · <a href="docs/mcp-guide.md">MCP 接入指南</a> · <a href="docs/benchmarks.md">性能基准</a>
</p>

---

## 为什么做 Kadro？

AI 编程助手（Claude Code、Codex、OpenCode、Cursor、Antigravity、Gemini CLI）每天都在帮开发者画**系统架构图、README 头图、OG 社交卡片、数据仪表盘、折线/柱状/雷达图表、移动端原型、代码卡片与 PPT/PDF 汇报**，但目前只有三种痛苦方案：

1. **手写原生 `<svg>`**：模型缺乏字体度量信息，盲猜像素坐标导致文字溢出、卡片重叠、箭头穿模、对比度不可读，还动辄消耗 2,000+ Token。
2. **安装 Puppeteer / Playwright + Chromium**：引入 480 MB+ 浏览器依赖、1.4 秒冷启动、Docker 镜像臃肿、系统字体漂移。
3. **桥接 Figma Desktop 插件**：强依赖本地打开桌面端、受限 API 额度、无法在无头 CI 流水线中确定性运行。

**Kadro 用一个零外部依赖的纯 Rust 二进制彻底替代上述三者：**

- **极致精简的声明式 `.kdr` 语言**：比原生 SVG 体积小 **4.1× – 11.8×**，支持变量、配色函数、可复用 `component` 组件（含 `slot` 插槽）、有界 `for` 循环、多画板，并原生兼容 JSON、YAML 与 **Mermaid 流程图/时序图一键升级导入**。
- **真实 Flexbox & CSS Grid 自动布局引擎**：基于 `taffy` 与内置缓存 O(1) 字体度量（内置开源 OFL **IBM Plex Sans** 与 **JetBrains Mono**，并在检测到中文/CJK 时自动按需回退系统字体），跨 Windows / macOS / Linux 渲染完全一致。
- **智能避障连线路由器**：支持直角避障正交路由（自动绕开中间节点并圆角处理）、平滑贝塞尔曲线、手绘 Excalidraw 白板模式（`sketch=true`），支持箭头、菱形、圆点与数据库 ERD 乌鸦脚。
- **8 种纯矢量图表 + 代码高亮 + 设备窗框**：内置柱状图、横向对比图、折线图、面积图、环形图、迷你趋势线、雷达图、热力图；内置 8 语言语法高亮代码块、macOS / 终端 / 浏览器 / iPhone 窗框与斑马纹数据表。
- **12 项确定性视觉质量检查 + `--fix` 自动修复**：0 机器学习权重、`< 2 ms` 检测文字溢出、画布裁切、兄弟节点重叠、箭头穿模、过小字号、紧凑内边距、缺失引用与 **WCAG 2.1 AA 对比度违规**（自动在 HSL 空间二分查找保色相合规配色！）。
- **多格式一键导出**：严格 SVG 1.1、Retina 1×/2×/3× 高清 PNG（纯 Rust `resvg` + `tiny-skia`）、**多页纯矢量 PDF**（`svg2pdf`）、**React + Tailwind v4 TSX 组件**、独立交互 HTML 与 **W3C Design Tokens JSON**。
- **SSIM 像素级 + 语义布局回归对比（`kadro diff`）**：输出 SSIM 相似度、变化像素占比、高亮差异热力图与节点位移报告。
- **超精简 5 工具 MCP 服务器（`kadro mcp`，总 Schema < 950 Token）**：支持单轮融合渲染/修复/导出，以及有状态事务式 `patch` / `undo` / `redo` / `snapshot`。
- **内置零依赖实时预览工作室（`kadro serve`）**：浏览器分屏编辑 `.kdr`、文件保存热重载、12 套主题一键切换、边框/WCAG/Lint 可视化叠层与一键下载 SVG/PNG/PDF/TSX。

> **本文档中的所有配图均由 `kadro` 自身零浏览器直接渲染生成。**

---

## 视觉效果一览

<p align="center">
  <img src="assets/showcase/zh-cn-architecture.png" alt="Kadro 中文与中英文混排架构图实拍" width="100%" />
  <br/><sub><b>原生中文 / CJK 混排渲染</b> —— 自动按需回退系统 CJK 字体、遵循中文避头标点换行（Kinsoku Shori）、KPI 折线卡片与可扫描矢量二维码</sub>
</p>

<table>
  <tr>
    <td width="50%"><img src="assets/showcase/architecture.png" alt="系统架构图" /><br/><sub><b>系统架构图</b> —— 自动避障正交路由与悬浮标签</sub></td>
    <td width="50%"><img src="assets/showcase/bento-grid.png" alt="Bento 网格" /><br/><sub><b>Bento 功能网格</b> —— 响应式 CSS Grid 与横向性能对比图</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/showcase/dashboard.png" alt="数据监控面板" /><br/><sub><b>SaaS 可观测仪表盘</b> —— KPI 卡片、面积趋势图、环形图与表格</sub></td>
    <td width="50%"><img src="assets/showcase/chart-gallery.png" alt="8 种纯矢量图表" /><br/><sub><b>8 种纯矢量图表</b> —— 零 Chrome/Matplotlib 直出 SVG/PNG/PDF</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/showcase/roadmap-timeline.png" alt="产品路线图与二维码" /><br/><sub><b>路线图、KPI 卡片与矢量二维码</b> —— <code>timeline</code> + <code>stat</code> + <code>callout</code> + 纯 Rust <code>qr</code></sub></td>
    <td width="50%"><img src="assets/showcase/repo-overview.png" alt="仓库目录树与提示框" /><br/><sub><b>开发者目录树</b> —— 自动引导线、对齐注释与 GitHub 风格提示框</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/showcase/sketch-whiteboard.png" alt="手绘白板模式" /><br/><sub><b>Excalidraw 手绘白板模式</b> —— 确定性随机种子双线手绘笔触</sub></td>
    <td width="50%"><img src="assets/showcase/mobile-ui.png" alt="移动端原型" /><br/><sub><b>移动端与浏览器原型</b> —— 灵动岛机身窗框与状态卡片</sub></td>
  </tr>
</table>

---

## 确定性视觉检查、`--fix` 自动修复与 SSIM 差异对比

<table>
  <tr>
    <td width="33%"><img src="assets/showcase/lint-before.png" alt="修复前（Debug 叠层）" /><br/><sub><b>1. 修复前（<code>--debug</code>）</b>：精准标出 3 处低对比度、过窄内边距与 8px 极小字</sub></td>
    <td width="33%"><img src="assets/showcase/lint-after.png" alt="自动修复后" /><br/><sub><b>2. <code>--fix --strict</code> 自动修复后</b>：保色相提升至 WCAG AA、扩充留白与字号</sub></td>
    <td width="33%"><img src="assets/showcase/lint-diff.png" alt="SSIM 差异热力图" /><br/><sub><b>3. <code>kadro diff</code> 回归热力图</b>：SSIM 分数 + 像素变化高亮 + 布局位移</sub></td>
  </tr>
</table>

---

## 30 秒快速上手

```bash
# 方式一：一行命令免 Rust 安装预编译二进制（自动校验 SHA256）
curl -fsSL https://raw.githubusercontent.com/Sinfinal/kadro/main/scripts/install.sh | sh
# Windows PowerShell:
# irm https://raw.githubusercontent.com/Sinfinal/kadro/main/scripts/install.ps1 | iex

# 方式二：从源码编译安装（需要 Rust 1.85+）
git clone https://github.com/Sinfinal/kadro.git
cd kadro
cargo install --path crates/kadro-cli --locked

# 1. 从 20 套内置模板快速初始化、套用自定义品牌主题（--brand）并导出 SVG / Retina PNG / PDF / 演示模式 HTML / TSX / CSS Tokens
kadro doctor
kadro init incident-postmortem --out postmortem.kdr
kadro fmt postmortem.kdr --write
kadro render postmortem.kdr --brand examples/brand-sunset.json --interactive --fix --strict --svg out.svg --png out.png --pdf out.pdf --html deck.html --tsx Out.tsx --css-tokens tokens.css

# 2. 一行命令横向对比同一场景在多套主题（含暗黑/浅色/蓝图/手绘）下的自动适配效果
kadro themes sprint.kdr --themes obsidian,paper,blueprint,sketch --png theme-comparison.png

# 3. 零 DSL 一键生成 OpenGraph / 发布宣传卡与 Brand Kit 品牌色卡
kadro og --title "Kadro v2.1" --subtitle "纯 Rust 无头矢量设计与视觉质检引擎" --stat "Layout=1.7ms" --qr "https://sinfinal.github.io/kadro/" --png og.png
kadro brand --name "Sunset AI" --base obsidian --accent "#f97316" --out brand.json --css tokens.css --preview brand-guide.png

# 4. 扫描并自动渲染嵌入 Markdown 文档中的 ```kadro 代码块（幂等更新）
kadro md docs/architecture.md --out-dir docs/assets/ --png --fix --strict --write

# 5. 一键升级 Mermaid（4 种语法）与 Graphviz DOT（.dot），或将 CSV/JSON 直出矢量图表
kadro import examples/mermaid-erd.mmd --theme obsidian --out erd.kdr
kadro import examples/graphviz-upgrade.dot --from dot --theme obsidian --out graph.kdr
kadro chart examples/benchmark-data.csv --type bar --title "管线耗时对比" --unit "ms" --png chart.png

# 6. 启动内置本地 Live Studio 2.1、批量品牌渲染或无头热监听
kadro serve sprint.kdr --port 7744
kadro batch examples/ --out-dir dist/ --brand examples/brand-sunset.json --svg --png --fix --strict
kadro watch docs/diagrams/ --out-dir docs/assets/ --brand brand.json --svg --png --fix

# 7. 运行本机真实性能基准
kadro bench --iterations 15
```

<p align="center">
  <img src="assets/showcase/theme-comparison.png" alt="同一场景 4 套主题一键横向对比图" width="100%" />
  <br/><sub><b>多主题一键横向对比图（<code>kadro themes</code>）</b> —— 同一份 <code>.kdr</code> 代码在 <code>obsidian</code>、<code>paper</code>、<code>blueprint</code>、<code>sketch</code> 四种视觉风格下自动完成 WCAG 对比度修复</sub>
</p>

> 仓库内置 **VS Code / Cursor / Windsurf / Antigravity 语法高亮与代码片段插件**（[`editors/vscode-kadro/`](editors/vscode-kadro/README.md)）、**Shell 自动补全**（`kadro completions bash|zsh|fish|powershell`）、**一键品牌规范卡生成**（`kadro brand`）与可复用 **GitHub Action**（`uses: Sinfinal/kadro@v2.1.1`）。

---

## AI 编程智能体 MCP 接入

直接将以下配置加入 Claude Code、Codex、Cursor、OpenCode、Antigravity 或 Windsurf：

```json
{
  "mcpServers": {
    "kadro": {
      "command": "kadro",
      "args": ["mcp"]
    }
  }
}
```

也可以直接将 [`SKILL.md`](SKILL.md) 放入智能体技能目录，或把 [`docs/agent-setup.md`](docs/agent-setup.md) 发给你的编程助手让其自动完成全套安装与配置。

---

## 开源协议

本项目基于 [MIT License](LICENSE) 开源。
