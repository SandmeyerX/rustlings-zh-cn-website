# Issue #1 设计：练习页支持切换英文原版

> 日期：2026-12-31
> Issue：[#1 [website]练习页支持切换英文原版](https://github.com/SandmeyerX/rustlings-zh-cn-website/issues/1)
> 分支：`feat/i18n-exercises`

## 背景

站点原为单一中文（root locale，内容在 `/`）。目标：同时提供英文原版练习页，语言下拉可切换；根路径按浏览器语言跳转。

## 决策

### 1. URL 结构：双前缀 + 语言检测跳转页

- `defaultLocale: 'zh-cn'`，locales `zh-cn` / `en`，均带 URL 前缀（`/zh-cn/`、`/en/`）。
- 旧 URL 破坏可接受：部署站重新构建部署解决。
- 新增 `src/pages/index.astro`：内联 JS 按 `navigator.language` 跳转（`zh*` → `/zh-cn/`，其余 → `/en/`，用 `location.replace`）；正文保留两个手动链接作无 JS 兜底。Astro i18n 路由不对根页面加 locale 前缀（官方文档 prefixDefaultLocale 一节明确 home URL 例外），可直接挂 `/`。
- 新增 `src/pages/404.astro`：根 404 为极简导航页（双语链接）。Starlight 内置 `/404` 路由会与之冲突，故配置 `disable404Route: true` 禁用之（同时消掉 "Entry docs 404 was not found" 警告）；locale 内 404（`/zh-cn/404/`、`/en/404/`）保留 ferris hero 设计。
- 浏览器语言自动路由非 Astro/Starlight 原生能力（静态站点不做 Accept-Language 协商），由跳转页实现。

### 2. src-builder：一次运行生成双语

- locale 映射固定在代码中：
  - `zh-cn` ← `RUSTLINGS_DIR`（环境变量，默认 `../rustlings-zh-cn`）
  - `en` ← `EN_RUSTLINGS_DIR`（环境变量，默认 `../rustlings`）
- 一次 `cargo run --bin builder` 顺序生成两种语言，无 CLI 参数。
- 用户可见字符串集中在每 locale 一份 `Labels` 结构（徽章、Tab、提示兜底、提示折叠标题）；`template.mdx` / `ex_template.mdx` 保持单套，中文改为占位符，模板语言中立。
- `Info::parse_file` 与练习构造显式接收源目录；代码块标题按各自源目录剥前缀。
- 提示文本做 MDX 转义：反引号代码段之外的 `{`/`}`/`<` 转为 HTML 实体。两个源仓库的提示都含未加反引号的 `{`（如 `StructLike { named_field: bool }`），会被 MDX 当作 JS 表达式导致构建失败。
- `BUILD_DIR` 语义重定义为「Starlight 内容根目录」（默认 `src/content/docs`），输出 `<BUILD_DIR>/<locale>/exercises/<group>.mdx`。
- 陈旧清理（吸收 TODO_ci 1.3）：每 locale 生成完毕后删除该 locale exercises 目录中本次未生成的顶层 `.mdx`（不递归、不碰其他文件）。

### 3. 英文内容

- `en/guides/get-started.mdx`：按 zh 版结构重写为英文，链接换上游原版（rust-lang/rustlings、doc.rust-lang.org/book、doc.rust-lang.org/rust-by-example/）。
- `en/404.mdx`：译为英文；`en/reference/rust-book-map.mdx` 语言中立，不动。
- zh 版 404 梗文案保留中文；两个 404 的「返回首页」直链各自 locale 首页。
- `zh-cn/index.mdx`「阅读文档」卡片链接修复为 `/zh-cn/guides/get-started`。

## 已验证事实

- 两源仓库兼容：各 95 练习、26 分组，`dir` 值完全一致，info.toml 字段同构；每分组均有 README（27/27）。
- Starlight 侧边栏 `autogenerate` 按 locale 解析目录（`utils/navigation.js`：`localeDir = locale + "/" + directory`），侧边栏配置无需改。
- Astro i18n 路由不对 `src/pages/index.astro` 这类根页面加 locale 前缀。
- 语言下拉自动跨语言互链同名 slug（两仓分组名一致）。

## CI 与配套改动

- `deploy-infinityfree.yml`：新增 checkout rust-lang/rustlings → `_deps/rustlings`；builder 步骤 env 加 `EN_RUSTLINGS_DIR`，`BUILD_DIR` 改指 `src/content/docs`；仍一次 cargo run。
- `.gitignore`：忽略 `src/content/docs/zh-cn/exercises/`、`src/content/docs/en/exercises/`。
- `package.json`：加 `"gen": "cargo run --quiet --bin builder"`。

## 提交计划

1. `docs:` 本设计文档
2. `feat(site):` i18n 配置 + 内容重组 + 英文内容 + 链接修复 + 跳转/404 页
3. `feat(builder):` 一次运行生成中英双语练习页 + 测试
4. `chore:` CI workflow、.gitignore、gen 脚本、README、TODO

## 验证清单

- `cargo fmt --check && cargo test`
- `npm run gen`：两语言各 26 组页面
- `npm run build`：dist 含 `/zh-cn/exercises/…`、`/en/exercises/…`、根 `index.html`、`404.html`
- dist 检查：语言下拉互链、侧边栏双语练习、无 404 坏链；查清 "collection i18n" 警告