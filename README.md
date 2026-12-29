<div align="center">
  <img src="src-tauri/icons/128x128.png" width="96" height="96" alt="NiceIME 图标" />
  <h1>NiceIME</h1>
  <p><strong>把中文输入，安放得恰到好处。</strong></p>
  <p>基于 Rime 引擎的 Linux 中文全拼输入法配置中心<br/>12 套新中式候选窗主题 · 模糊音 · Lua 联想 · 一键部署 · 多引擎切换<br/>Tauri 2 · Rust · React 19 · TypeScript</p>
</div>

<p align="center">
  <a href="./LICENSE"><img src="https://img.shields.io/badge/license-MIT-0f766e?style=flat-square" alt="License" /></a>
  <img src="https://img.shields.io/badge/version-1.0.5-0f766e?style=flat-square" alt="Version" />
  <img src="https://img.shields.io/badge/platform-Linux%20x86__64%20%7C%20aarch64-1f2937?style=flat-square&logo=linux&logoColor=white" alt="Platform" />
  <img src="https://img.shields.io/badge/Tauri-2.x-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Tauri 2" />
  <img src="https://img.shields.io/badge/Rust-2021-DEA584?style=flat-square&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/React-19-61DAFB?style=flat-square&logo=react&logoColor=black" alt="React 19" />
</p>

![NiceIME 状态概览](docs/screenshots/overview.png)

**NiceIME** 是一个基于 **Tauri 2 + Rust** 构建的中文全拼输入法配置中心，底层直接使用 **fcitx Rime 引擎**（Fcitx 5 Rime / IBus Rime / Fcitx 4 Rime）。它把原本需要手工编辑 YAML、安装系统软件包、切换输入法框架的流程整合进一个图形界面：

- **12 套新中式与高级感候选窗皮肤**：晨雾、松烟、蔗黄、青瓷、樱霞、墨灰、月白、黛蓝、绛檀、霜华、玄金、茶白，支持深浅主题跟随、字号、圆角、阴影与行内预编辑，换肤即时热重载；
- 一键部署 Rime 运行依赖并显示六阶段进度与实时日志；
- 配置 9 组模糊音、Lua 联想输入、词库与输入行为，改完自动编译生效；
- 在 Fcitx 5、IBus、Fcitx 4 之间一键切换并管理默认引擎；
- 个性化应用界面皮肤、页面提示与系统托盘图标；
- 一键干净卸载，自动恢复 NiceIME 改动过的原有配置，可选移除部署时安装的依赖包。

> 仓库内所有配置统一使用 `niceime` 命名空间（`~/.config/niceime`、`niceime_pinyin` 方案、`niceime-*` 主题），不会修改或依赖其它输入法配置。已有的引擎配置、`.xinputrc`、`classicui.conf`、`profile` 均采用**保留式合并**，并在首次修改前备份为 `*.niceime.bak`。

---

## ✨ 核心特性

| 模块 | 能力 |
| --- | --- |
| 一键部署 | 自动识别 Debian 系 / RedHat 系发行版，通过 `pkexec` + `apt-get` / `dnf` / `yum` 安装缺失的 Rime 依赖；六阶段进度条与实时日志，批量安装失败时逐个重试；RedHat 系会尽力启用 EPEL 与 CRB |
| 自动生效 | 设置修改后约 0.5 秒自动保存草稿；涉及 Rime 的改动停止调整约 2 秒后自动写入并重新编译方案，弹出结果提示；**皮肤、字号、圆角与阴影修改后自动写入并经 DBus 热重载 Fcitx 5，无需手动点击应用或重启** |
| 模糊音 | 9 组独立开关：平翘舌 `zh/ch/sh ↔ z/c/s`、`n ↔ l`、`f ↔ h`、`r → l`、`an ↔ ang`、`en ↔ eng`、`in ↔ ing`、`ian ↔ iang`、`uan ↔ uang`；提供「不启用 / 轻度 / 常用 / 完整 / 自定义」预设，自动生成 Rime `speller/algebra` derive 规则并实时预览 |
| 联想输入 | 基于 `librime-lua` 的 Lua 处理器 + 翻译器：内置 57 个常用上文、149 条静态联想词，通过 Rime `UserDb "niceime_predict"` 自学习；可调联想候选数（1–9）、轮数（1–4）与是否学习。关闭联想时生成方案完全移除 Lua 组件与快捷键；缺少 Lua 插件时自动退化为无联想方案 |
| 输入法皮肤 | 12 套候选窗主题：晨雾、松烟、蔗黄、青瓷、樱霞、墨灰、月白（macOS 通透风）、黛蓝、绛檀、霜华、玄金、茶白；可设置横排 / 竖排、行内预编辑、预编辑样式、候选字体、字号（10–28 px）、候选框圆角（0–8 px）与候选框阴影；运行时生成九宫格 `panel.png` 与同心圆角 `highlight.png`，同步 IBus Rime 样式提示，界面内实时预览 |
| 系统引擎 | 检测 Fcitx 5 / IBus / Fcitx 4 的安装、运行、版本与 NiceIME 方案编译状态；一键切换默认引擎（`im-config -n`，失败回退改写 `~/.xinputrc`），写入 `environment.d` 与 XDG 自启动项，合并 `profile` 并重启目标框架 |
| 个性化 | 应用界面皮肤可跟随候选窗主题或单独固定（12 套配色）；页面底部提示可统一开关；托盘图标可在「框架默认」与「NiceIME 徽标」之间切换（覆盖 `fcitx-rime` / `ibus-rime` 图标） |
| 干净卸载 | 「无情卸载」只删除 `niceime` 命名空间与 NiceIME 写过的文件：清除 Rime 方案 / 词库 / Lua 脚本 / 编译产物、`niceime-*` 主题、自启动项、环境变量与配置；有备份的原有文件先恢复再删除；可选移除部署时安装的依赖包 |
| 发行版兼容 | Debian / Ubuntu / Linux Mint / Deepin / Kali 等 Debian 系；Fedora / RHEL / CentOS / Rocky / AlmaLinux / Oracle Linux 等 RedHat 系；不依赖特定桌面环境，GNOME / KDE / Xfce / Wayland / X11 均可运行 |

---

## 🎨 皮肤主题

输入法候选窗是 NiceIME 最用心打磨的部分：内置 **12 套**新中式与高级感主题（7 套浅色 + 5 套深色），同一套配色同时驱动 Fcitx 5 `theme.conf`、IBus 样式提示与应用内实时预览；切换主题、字号、圆角或阴影后经 DBus 热重载，候选窗即刻换装。

<p align="center">
  <img src="docs/themes/showcase.png" alt="NiceIME 12 套候选窗主题总览" width="100%" />
</p>

| 浅色 · 晨雾 | 深色 · 松烟 | 浅色 · 蔗黄 |
| --- | --- | --- |
| <img src="docs/themes/chenwu.png" alt="晨雾主题" width="100%" /><br/>**晨雾** · 米白纸感 · 柿红点睛 | <img src="docs/themes/songyan.png" alt="松烟主题" width="100%" /><br/>**松烟** · 深墨绿底 · 暖金高亮 | <img src="docs/themes/zhehuang.png" alt="蔗黄主题" width="100%" /><br/>**蔗黄** · 暖蔗糖色 · 琥珀高亮 |

| 浅色 · 青瓷 | 浅色 · 樱霞 | 深色 · 墨灰 |
| --- | --- | --- |
| <img src="docs/themes/qingci.png" alt="青瓷主题" width="100%" /><br/>**青瓷** · 雨过天青 · 温润如玉 | <img src="docs/themes/yingxia.png" alt="樱霞主题" width="100%" /><br/>**樱霞** · 浅樱粉调 · 温柔酒红 | <img src="docs/themes/mohui.png" alt="墨灰主题" width="100%" /><br/>**墨灰** · 极简黑白 · 纸墨分明 |

| 浅色 · 月白 | 深色 · 黛蓝 | 深色 · 绛檀 |
| --- | --- | --- |
| <img src="docs/themes/yuebai.png" alt="月白主题" width="100%" /><br/>**月白** · macOS 通透风 · 晴空蓝高亮 | <img src="docs/themes/dailan.png" alt="黛蓝主题" width="100%" /><br/>**黛蓝** · 深邃黛蓝 · 香槟金高亮 | <img src="docs/themes/jiangtan.png" alt="绛檀主题" width="100%" /><br/>**绛檀** · 暗绛檀木 · 暖绯高亮 |

| 浅色 · 霜华 | 深色 · 玄金 | 浅色 · 茶白 |
| --- | --- | --- |
| <img src="docs/themes/shuanghua.png" alt="霜华主题" width="100%" /><br/>**霜华** · 冷调霜紫 · 藤萝高亮 | <img src="docs/themes/xuanjin.png" alt="玄金主题" width="100%" /><br/>**玄金** · 玄黑鎏金 · 沉静奢华 | <img src="docs/themes/chabai.png" alt="茶白主题" width="100%" /><br/>**茶白** · 温润奶咖 · 焦糖点睛 |

> 主题切换、候选框圆角（0–8 px）、候选框阴影、候选字体与字号（10–28 px）、横排 / 竖排与行内预编辑均可在「皮肤外观」页调整并实时预览；预览图由 `scripts/gen-theme-previews.py` 直接解析 [skin.rs](crates/niceime-core/src/skin.rs) 的配色生成。

---

## 📸 界面截图

> 以下截图均取自 **NiceIME v1.0.5 的真实运行窗口**（Linux / GNOME / Fcitx 5，1182 × 762），未做界面合成。

| 拼音与词库 | 皮肤外观 |
| --- | --- |
| <img src="docs/screenshots/pinyin.png" alt="拼音与词库" width="100%" /> | <img src="docs/screenshots/skin.png" alt="皮肤外观" width="100%" /> |
| **输入引擎** | **部署引擎** |
| <img src="docs/screenshots/engine.png" alt="输入引擎" width="100%" /> | <img src="docs/screenshots/deploy.png" alt="部署引擎" width="100%" /> |
| **个性化** | **无情卸载** |
| <img src="docs/screenshots/personalize.png" alt="个性化" width="100%" /> | <img src="docs/screenshots/uninstall.png" alt="无情卸载" width="100%" /> |
| **使用教程** | **温馨提示** |
| <img src="docs/screenshots/tutorial.png" alt="使用教程" width="100%" /> | <img src="docs/screenshots/tips.png" alt="温馨提示" width="100%" /> |

---

## 🚀 快速开始

### 方式一：安装构建产物（推荐）

```bash
# Debian / Ubuntu / Linux Mint / Deepin / Kali
sudo apt install ./target/release/bundle/deb/NiceIME_1.0.5_amd64.deb

# Fedora / RHEL / Rocky / AlmaLinux（需先安装 rpm-build 并执行 npm run tauri:build）
sudo dnf install ./target/release/bundle/rpm/NiceIME-1.0.5-1.x86_64.rpm
```

从应用菜单启动 **NiceIME**，或在终端执行 `niceime`。首次打开后直接点击右上角「一键部署」即可。

### 方式二：从源码运行 / 构建

```bash
# 1. 安装运行时依赖（可选，应用内「一键部署」也会自动安装）
./scripts/install-deps.sh

# 2. 安装 Tauri 2 构建与打包依赖
./scripts/install-deps.sh --build-deps

# 3. 安装前端依赖并构建
npm install
npm run build

# 4. 开发模式运行（Vite + Tauri 窗口，非 Tauri 环境使用内置 mock 后端）
npm run tauri:dev

# 5. 打包
npm run tauri:build:deb     # 仅生成 .deb
npm run tauri:build         # 同时生成 .deb 与 .rpm（需要本机有 rpmbuild）
```

`scripts/install-deps.sh` 支持 `--dry-run` 预览命令、`--with-fcitx4` 额外安装 Fcitx 4 Rime。Debian 系构建依赖来自 Tauri 2 官方要求（`libwebkit2gtk-4.1-dev`、`libxdo-dev`、`libssl-dev`、`libayatana-appindicator3-dev`、`librsvg2-dev`、`patchelf` 等），RedHat 系对应 `webkit2gtk4.1-devel`、`libappindicator-gtk3-devel`、`librsvg2-devel`、`openssl-devel`、`patchelf`。

### 首次使用

1. 启动 NiceIME，点击右上角 **一键部署**，等待六个阶段完成；
2. 按需进入「拼音与词库」「皮肤外观」「个性化」调整设置，修改会自动生效；
3. 如切换了默认输入引擎，建议点击右上角 **注销重登** 或手动注销并重新登录，让环境变量对所有应用生效；
4. `Ctrl + Space` 切换输入法，选择「NiceIME 全拼」即可开始打字。

---

## 🧭 使用指南

### 1. 状态概览与使用教程

- **状态概览**展示当前生效引擎、运行依赖就绪数（8 项）、候选窗皮肤、联想开关与方案编译状态，提供「重新部署」「查看部署步骤」等快捷入口。
- 内置 **打字练习**：直接点击练习纸输入拼音，候选窗会按当前皮肤、模糊音、联想与每页候选数实时呈现，并可点击「上屏」「删词」实际体验。
- 页面底部的三张快捷卡片可直达模糊音、联想输入与候选窗皮肤设置。
- **使用教程**提供五步上手流程；**温馨提示**列出常见注意事项。

### 2. 部署引擎

点击顶部「一键部署」执行完整流程（首次使用或重装系统后执行一次即可）：

| 阶段 | 进度范围 | 内容 |
| --- | --- | --- |
| 环境检测 | 0–8% | 识别发行版家族、桌面会话、包管理器与已有引擎；读取 `/etc/os-release`，定位共享 Rime 数据 |
| 安装依赖 | 8–38% | 通过 `pkexec` 提权安装缺失包；RedHat 系先尽力启用 EPEL 与 CRB；批量失败时逐个重试 |
| 写入 Rime 配置 | 38–52% | 在所有已安装引擎的 Rime 目录写入方案、扩展词库、Lua 脚本与合并后的 `default.custom.yaml` |
| 编译方案与词库 | 52–82% | 调用 `rime_deployer --build` 编译目标引擎的 `niceime_pinyin` 方案与词库，生成 `table.bin`、`reverse.bin`、`prism.bin` 等产物 |
| 应用皮肤 | 82–92% | 写入 Fcitx 5 主题（`theme.conf` + 圆角 / 阴影 `panel.png` + `highlight.png`）、`classicui.conf`、Fcitx 5 全局行内预编辑开关与 IBus Rime 样式提示 |
| 启用输入法 | 92–100% | 必要时写入默认引擎配置（`im-config` / `environment.d` / 自启动项），合并 `profile` 中的 `DefaultIM=rime`，并通知运行中的 Fcitx 5 重新加载皮肤与字体 |

部署过程中可查看实时日志、当前阶段和总进度；安装软件包时系统会弹出授权窗口，请输入管理员密码。完成后会记录本次耗时。

### 3. 拼音与词库

- **模糊音**：选择预设或单独勾选 9 组开关，右侧实时预览模糊候选效果与即将写入的 `derive` 规则；预设包括「不启用」「轻度」「常用」「完整」与自动识别的「自定义」。
- **联想输入**：开关、联想候选数量（1–9）、联想轮数（1–4）与是否使用个人词库自学习。联想基于 `librime-lua` 运行，缺少 Lua 插件时会自动禁用并在概览中提示。
- **输入行为**：整句输入、字词补全、用户词典、简体输出、中文标点、每页候选数（3–9）。
- **自动应用**：修改约 0.5 秒后自动保存草稿；涉及 Rime 的配置在停止调整约 2 秒后会自动写入 Rime 并重新编译方案（不安装软件包），完成时弹出「设置已自动应用到 Rime」提示，无需手动点击应用。首次部署前的修改会在部署时一并写入。

### 4. 皮肤外观

从 12 套主题（晨雾、松烟、蔗黄、青瓷、樱霞、墨灰、月白、黛蓝、绛檀、霜华、玄金、茶白，预览见上文「皮肤主题」）中选择主主题与深色主题，支持：

- **跟随系统深浅色**，或固定使用指定主题；
- 候选窗 **横排 / 竖排**、**行内预编辑**与预编辑样式（候选内高亮 / 随候选显示）；
- 候选字体（内置常见中文字体列表，也可手动输入自定义字体名）、候选字号（10–28 px）、**候选框圆角（0–8 px）**、**候选框阴影（开 / 关）**；
- 点击任意主题或拖动滑杆即可在页面内实时预览；皮肤、字号、圆角与阴影修改约 0.5 秒后自动保存并应用。

外观修改会写入以下文件，并立即通过 DBus 调用 Fcitx 5 的 `org.fcitx.Fcitx.Controller1.ReloadAddonConfig("classicui")`（优先 `gdbus`，依次回退 `dbus-send` / `busctl`；均不可用时才用 `fcitx5 -d --replace` 重启）让当前候选窗即时刷新：

- `~/.local/share/fcitx5/themes/niceime-<id>/theme.conf`
- `~/.local/share/fcitx5/themes/niceime-<id>/panel.png`（运行时生成的九宫格 RGBA PNG：圆角、描边与柔化阴影；不依赖 librsvg / SVG 支持）
- `~/.local/share/fcitx5/themes/niceime-<id>/highlight.png`（选中候选词的圆角高亮背景：与候选框同心，内圆角 = 外圆角 − 4 px，最大 4 px；面板与高亮之间留白 4 px）
- `~/.config/fcitx5/conf/classicui.conf`（仅更新根级相关键，保留注释与未知键，首次修改前备份）
- `~/.config/fcitx5/config`（更新 `[Behavior] PreeditEnabledByDefault`：开启行内预编辑时拼音直接显示在应用输入框，关闭后显示在候选窗顶部；保留其余键与注释）
- `~/.config/ibus/rime/ibus_rime.yaml`（IBus 仅生效排列、预编辑与配色方案；样式提示在下次重启 IBus 或注销重登后生效）

> Fcitx 5 的 `fcitx5-remote -r` 在 5.1.x 中只重载全局配置，不会重读 `classicui.conf` 与主题；因此 NiceIME 自动换肤直接调用 Classic UI addon 的 DBus 重载接口。应用内预览由浏览器字体渲染，最终候选窗效果以 Fcitx 5 / IBus 实际显示为准。

### 5. 个性化

- **应用皮肤**：应用界面可跟随输入法候选窗皮肤实时同步，或从 12 套主题中单独固定一套，只影响配置台界面。
- **页面提示**：控制「拼音与词库」「皮肤外观」底部悬浮说明条；可单独点击 × 关闭，重新开启会恢复所有已关闭的提示。
- **系统托盘图标**：在「中州韵默认」与「NiceIME 徽标」之间切换。切换徽标会向 `~/.local/share/icons/hicolor/<size>/apps/` 写入 `fcitx-rime`、`org.fcitx.Fcitx5.fcitx-rime` 与 `ibus-rime` 的 16–64 px 覆盖图标并刷新图标缓存，然后重启正在运行的输入法框架；切回默认即删除覆盖。部分桌面（如 GNOME 托盘扩展）会缓存旧图标，切换后若状态栏未变化，请重启框架或注销重登。

### 6. 输入引擎

卡片展示 Fcitx 5、IBus、Fcitx 4 的安装、运行、版本、可执行文件、Rime 用户目录与 NiceIME 方案编译状态。切换到非当前引擎时需要在卡片内二次确认：

1. 通过 `im-config -n <engine>` 写入默认框架，校验 `~/.xinputrc` 中的 `run_im`；若 `im-config` 不可用或失败，则备份原文件后直接写入 `~/.xinputrc`；
2. 写入 `~/.config/environment.d/80-niceime.conf`（`XMODIFIERS`、`GTK_IM_MODULE`、`QT_IM_MODULE`、`SDL_IM_MODULE`）；
3. 写入 `~/.config/autostart/niceime-ime-<engine>.desktop`，清理旧的 `niceime-ime-*.desktop` 并处理冲突自启动项的屏蔽；
4. 将 NiceIME 方案写入目标引擎目录并编译，合并目标引擎 `profile`（保留其它输入法分组，确保 `Groups/0 DefaultIM=rime` 且包含 `rime`）；
5. 重启目标框架（`fcitx5-remote -r` / `ibus restart` + `ibus engine rime` / `fcitx-remote -r`，必要时拉起守护进程）。

「重启引擎」按钮用于在配置变化后通知当前框架重新加载。切换默认引擎后建议**注销并重新登录**，使环境变量对所有图形应用生效。顶部「注销重登」按钮在支持的桌面（`gnome-session-quit` 可用）可直接触发注销。

> **Fcitx 4** 仅支持已安装的旧系统，NiceIME 不会自动安装 Fcitx 4；如需使用请先执行 `./scripts/install-deps.sh --with-fcitx4`（RedHat 系仓库通常已不再提供 Fcitx 4）。

### 7. 无情卸载

「无情卸载」默认只清理 NiceIME 自己的文件，重装并「一键部署」即可恢复；当前配置（皮肤、模糊音、词库设置）会全部清除：

- 删除 Rime 目录里 `niceime_*` 的方案、词库、Lua 脚本与编译产物；
- 删除 Fcitx 5 的 `niceime-*` 候选窗主题目录与托盘图标覆盖；
- 恢复 NiceIME 修改过的 `classicui.conf`、Fcitx 5 `config`、`profile`、`~/.xinputrc` 等原有文件（来自 `*.niceime.bak` 备份）；
- 删除 NiceIME 写入的自启动项、`environment.d` 环境变量与 D-Bus 激活屏蔽文件；
- 删除 `~/.config/niceime` 全部配置与状态，以及应用自身的缓存数据；
- 不会触碰其它输入法的方案、词库、用户词典或任何不含 NiceIME 标记的用户文件。

部署时安装的软件包会记录在状态文件中；卸载页可选择「同时移除部署时安装的依赖包」（仅移除记录在案的包，使用包管理器 `remove` 保留配置）。卸载前需打开「我已确认」开关才会启用按钮，完成后可查看删除 / 恢复明细并退出应用。

---

## 📂 写入位置与备份

| 路径 | 内容 |
| --- | --- |
| `~/.config/niceime/settings.json` | 界面配置（模糊音、联想、皮肤、引擎等） |
| `~/.config/niceime/state.json` | 部署状态（配置哈希、编译过的引擎、部署时安装的包列表、上次部署 / 切换时间） |
| `~/.config/niceime/backups/` | 额外备份目录 |
| `~/.local/share/fcitx5/rime/` | Fcitx 5 的 Rime 方案、词库、`lua/` 脚本与 `build/` 产物 |
| `~/.config/ibus/rime/` | IBus 的 Rime 方案与构建产物，以及 `ibus_rime.yaml` |
| `~/.config/fcitx/rime/` | Fcitx 4 的 Rime 目录（仅在已安装 Fcitx 4 时写入） |
| `~/.local/share/fcitx5/themes/niceime-*` | Fcitx 5 候选窗主题（`theme.conf` + `panel.png` + `highlight.png`） |
| `~/.config/fcitx5/conf/classicui.conf` | Fcitx 5 Classic UI 配置（合并更新） |
| `~/.config/fcitx5/config` | Fcitx 5 全局配置（更新行内预编辑键） |
| `~/.config/environment.d/80-niceime.conf` | 输入法环境变量 |
| `~/.config/autostart/niceime-ime-*.desktop` | 输入法框架自启动项 |
| `~/.local/share/icons/hicolor/<size>/apps/` | 可选：NiceIME 托盘图标覆盖文件 |
| `~/.local/share/dbus-1/services/` | NiceIME 写入的 D-Bus 激活屏蔽文件（卸载时清除） |

备份文件统一为同目录下的 `*.niceime.bak`（首次修改前创建，不覆盖已有备份）。

### 生成文件清单

- `~/.config/niceime/` 状态与设置
- Rime 目录：`niceime_pinyin.schema.yaml`、`niceime.dict.yaml`、`niceime.extra.dict.yaml`、`default.custom.yaml`、`user.yaml`、`lua/niceime_predict_{core,processor,translator}.lua`、`lua/niceime_assoc_data.lua`
- `build/`：`niceime_pinyin.schema.yaml`（编译后）、`niceime.table.bin`、`niceime.reverse.bin`、`niceime_pinyin.prism.bin`、`default.yaml` 等

---

## 🏗 项目结构

```
NiceIME/
├── crates/niceime-core/        # 无 Tauri 依赖的核心库（可独立测试）
│   ├── assets/tray/            # 托盘图标素材（16–64 px）
│   └── src/
│       ├── lib.rs              # Overview / Status / 设置读写入口
│       ├── settings.rs         # 设置模型、默认值、归一化与哈希
│       ├── fuzzy.rs            # 9 组模糊音与 Rime derive 规则
│       ├── rime.rs             # 方案 / 词库 / Lua 生成与 rime_deployer 编译
│       ├── skin.rs             # 12 套主题、Fcitx 5 theme.conf / classicui.conf / ibus_rime.yaml
│       ├── panel_png.rs        # 候选框圆角 / 阴影九宫格 PNG、圆角高亮与无依赖 PNG 编码
│       ├── engine.rs           # 引擎探测、profile 合并、im-config / environment.d / autostart
│       ├── deps.rs / distro.rs # 依赖检测、发行版与桌面环境识别
│       ├── deploy.rs           # 一键部署、应用配置、外观热重载、引擎切换、重启引擎
│       ├── tray_icon.rs        # 托盘图标覆盖与恢复
│       ├── uninstall.rs        # 命名空间清理、备份恢复与可选依赖移除
│       └── process.rs / progress.rs / state.rs / fsutil.rs / paths.rs / error.rs
├── src-tauri/                  # Tauri 2 壳：命令注册、状态锁、进度事件
│   ├── src/
│   └── tauri.conf.json         # 窗口与 deb / rpm 打包配置
├── src/                        # React 19 + TypeScript 前端（Vite）
│   ├── App.tsx                 # 状态编排、自动保存、自动应用、任务与进度订阅
│   ├── pages/                  # 教程 / 概览 / 引擎 / 部署 / 拼音 / 皮肤 / 个性化 / 提示 / 卸载（9 页）
│   ├── components/             # 侧栏、进度弹窗、候选窗、打字练习、对话框、图标等
│   ├── lib/                    # api(Tauri/mock)、mock 后端、任务状态机、模糊音、应用主题、UI 偏好
│   └── styles/                 # 新中式编辑台样式（无渐变、支持 reduced-motion）
├── resources/rime/             # Lua 联想脚本、联想词表、扩展词典
├── scripts/                    # install-deps.sh、gen-assoc.mjs、gen-icons.py、gen-theme-previews.py
└── docs/                       # README 界面截图（screenshots/）与皮肤主题预览（themes/）
```

### 后端命令与事件

| 命令 | 参数 | 说明 |
| --- | --- | --- |
| `get_overview` | – | 读取完整概览（环境、依赖、引擎、设置、状态、主题） |
| `save_settings_cmd` | `{ settings }` | 归一化并保存设置草稿 |
| `apply_settings` | `{ settings }` | 保存并应用配置（重写 Rime 文件、编译、应用皮肤；不安装软件包） |
| `apply_appearance_cmd` | `{ settings }` | 轻量应用外观（主题、字体、字号、圆角、阴影），不编译 Rime，并热重载运行中的 Fcitx 5 |
| `deploy_cmd` | `{ options }` | 一键部署；`options` 可为 `null` 或 `{ installDependencies: true }` |
| `switch_engine_cmd` | `{ engine }` | 切换默认引擎并编译、重启 |
| `restart_engine_cmd` | `{ engine }` | 重启指定 / 当前引擎 |
| `get_status_cmd` | – | 获取部署状态（是否已部署、是否有待应用修改） |
| `get_tray_icon_mode_cmd` | – | 读取当前托盘图标模式（`default` / `niceime`） |
| `set_tray_icon_cmd` | `{ mode }` | 安装或移除 NiceIME 托盘图标覆盖并重启运行中的框架 |
| `uninstall_cmd` | `{ removePackages }` | 清理 NiceIME 全部文件、恢复备份，可选移除部署时安装的包 |
| `logout_session_cmd` | – | 调用 `gnome-session-quit` 注销当前桌面会话 |

后端通过 Tauri 事件 `niceime-progress` 推送进度，载荷字段为 camelCase：`job`（`deploy` / `apply` / `switch`）、`action`（`start` / `stage` / `log` / `finish`）、`percent`、`stage`、`stageLabel`、`status`（`running` / `done` / `failed`）、`message`、`level`、`text`、`timestamp`。同一时间只允许一个阻塞任务运行（`busy` 原子锁 + RAII `JobGuard`），重任务均通过 `spawn_blocking` 在工作线程执行。

---

## 🧪 测试与验证

```bash
# 核心库单元与集成测试（隔离 HOME / sysroot / 伪命令，不会改动真实配置）
npm run test:core

# 前端类型检查与构建
npm run build

# 仅前端开发预览（非 Tauri 环境使用内置 mock 后端，用于调试界面）
npm run dev
```

核心测试共 **70 项**，覆盖设置归一化与旧版本哈希迁移、模糊音规则、12 套主题生成与 INI 合并（含 `classicui.conf` 根键更新与旧 `[InputPanel]` 分组迁移）、圆角 / 阴影与圆角高亮 PNG 生成及像素校验、Fcitx 5 行内预编辑配置合并、外观热重载报告、引擎探测与 profile 合并、`im-config` / 环境变量 / 自启动、Debian 与 RedHat 依赖安装流程（伪 `pkexec` / `apt-get` / `dnf`）、卸载清理与备份恢复、真实 `rime_deployer` 编译与 librime-lua 集成等。

### 隔离环境变量（测试 / 排障用）

| 变量 | 作用 |
| --- | --- |
| `NICEIME_HOME` | 将全部配置、数据、Rime 目录、`.xinputrc` 重定向到指定目录（完全隔离真实用户环境） |
| `NICEIME_SYSROOT` | 覆盖系统库、OpenCC 数据、IBus 组件等系统路径前缀 |
| `NICEIME_OS_RELEASE` | 覆盖 `/etc/os-release` 路径，用于模拟不同发行版 |
| `NICEIME_SHARED_RIME_DIR` | 覆盖共享 Rime 数据目录（如 `/usr/share/rime-data`） |

> 使用 `NICEIME_HOME` 时，共享 Rime 数据预期位于 `<NICEIME_HOME>/.local/share/niceime/shared-rime`（可软链接到 `/usr/share/rime-data`）。

---

## 🖥 发行版兼容性

| 家族 | 包管理器 | 核心包映射（Debian ↔ RedHat） |
| --- | --- | --- |
| Debian / Ubuntu / Mint / Deepin / Kali 等 | `apt-get` | `librime-bin` ↔ `librime-tools`；`rime-prelude` + `rime-data-luna-pinyin` ↔ `librime`；`librime-plugin-lua` ↔ `librime-lua`；`libopencc-data` ↔ `opencc`；`fcitx5` / `fcitx5-rime` / `ibus` / `ibus-rime` 同名 |
| Fedora / RHEL / CentOS / Rocky / Alma / Oracle Linux 等 | `dnf`（旧版回退 `yum`） | 非 Fedora 系统会先尝试启用 `epel-release`、`dnf-plugins-core` 与 `crb` 仓库，失败不中断 |

- 桌面环境：GNOME、KDE Plasma、Xfce、Cinnamon、MATE、LXQt 等均可；GNOME 默认推荐 IBus（与 GNOME Shell 集成更好），KDE / Wayland 推荐 Fcitx 5。
- 显示协议：X11 与 Wayland 均支持；Wayland 下由 `environment.d` 与桌面环境的输入法配置负责将变量传递给应用。
- 系统要求：Linux x86_64 或 aarch64 桌面系统；运行界面依赖 WebKitGTK 4.1 与 GTK 3；实际输入能力由系统输入法框架提供（`fcitx5-rime` + `librime-bin` + `librime-plugin-lua`，或 `ibus-rime`）。建议安装 `fonts-noto-cjk` 中文字体。
- 从源码构建还需：Rust ≥ 1.77、Node.js ≥ 20、npm。

---

## ⚠️ 已知限制

- **RedHat 系 rpm 打包**需要构建机安装 `rpmbuild`（`rpm-build` 包）；未安装时 `npm run tauri:build` 只能生成 `.deb`，可在已安装 `rpm-build` 的 Fedora / RHEL 机器上执行 `npm run tauri:build -- --bundles rpm`。
- **Fcitx 4** 已停止维护且 RedHat 系新版本仓库不再提供，NiceIME 只检测并支持已安装的 Fcitx 4，不会尝试自动安装（Debian 系可用 `install-deps.sh --with-fcitx4` 手动安装）。
- 依赖安装依赖 `pkexec` 弹出图形授权（无 `pkexec` 时可先运行 `scripts/install-deps.sh` 预装依赖，或在 root 会话中启动）。
- 首次部署 / 切换引擎后，部分桌面环境需要**注销重新登录**才能让所有应用（尤其 Wayland 原生应用与 Flatpak / Snap 应用）识别新的输入法环境变量。
- 应用内的打字练习与皮肤预览为前端模拟渲染，实际候选窗外观由 Fcitx 5 Classic UI / IBus Rime 决定；不同桌面主题或缩放比例下可能存在细微差异。
- 若系统缺少 `librime-lua`，方案仍可正常输入，但联想输入功能会被禁用（界面概览会显示依赖未就绪）。
- Fcitx 5 候选窗的圆角与阴影由生成的 `panel.png` 提供；桌面需要支持窗口透明 / 合成（GNOME、KDE、Xfce 等现代桌面默认支持），否则透明边缘与阴影不会显示。
- 外观自动热重载依赖 `gdbus` / `dbus-send` / `busctl` 之一；极简系统若三者均缺失，会自动回退为 `fcitx5 -d --replace` 进程重启。
- 托盘图标切换会重启正在运行的输入法框架；GNOME 需安装 AppIndicator / 托盘扩展才能在状态栏看到图标，且扩展可能缓存旧图标，必要时注销重登刷新。
- 自动注销按钮依赖 `gnome-session-quit`；不支持的桌面会提示手动注销并重新登录。

---

## 🤝 贡献

欢迎提交 Issue 与 Pull Request。参与开发前建议先运行：

```bash
cargo test --manifest-path crates/niceime-core/Cargo.toml
npm run build
```

请保持核心库 `niceime-core` 不依赖 Tauri，新增配置项时同步更新 `settings.rs`、`types.ts` 与 mock 后端，并补充对应测试。

---

## 📄 许可

[MIT](./LICENSE) © 2026 NiceIME Contributors
