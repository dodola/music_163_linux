# 网易云音乐 Tauri 应用

基于 Tauri 框架的网易云音乐桌面应用，更加轻量、高性能，支持全局快捷键控制和自定义配置。

## 功能特性

- 🎵 封装网易云音乐网页版为独立桌面应用
- 🚀 高性能、低内存占用（基于 Rust + Tauri）
- ⌨️ 全局快捷键控制音乐播放（下一首/上一首/播放暂停/音量调节）
- 🎨 可视化快捷键自定义界面
- 💾 快捷键配置持久化保存
- 🔄 支持恢复默认快捷键设置
- 🌍 跨平台支持（macOS, Windows, Linux）

## 前置要求

- **Node.js** (推荐 LTS 版本)
- **Rust** (请参考 [Tauri 官方文档](https://tauri.app/v1/guides/getting-started/prerequisites) 安装 Rust 开发环境)
- **系统依赖** (Linux 用户需要安装 webkit2gtk 等依赖)

## 安装依赖

```bash
npm install
```

## 运行应用

开发模式（支持热重载）：

```bash
npm run tauri dev
```

## 构建应用

打包为生产环境应用：

```bash
npm run tauri build
```

## 快捷键功能

### 默认快捷键

| 操作 | Windows/Linux | macOS |
|------|--------------|-------|
| 下一首 | `Ctrl+Right` | `Command+Right` |
| 上一首 | `Ctrl+Left` | `Command+Left` |
| 播放/暂停 | 未设置 | 未设置 |
| 音量增加 | 未设置 | 未设置 |
| 音量减少 | 未设置 | 未设置 |

> 💡 提示：播放/暂停和音量调整快捷键默认未设置，你可以在设置中自定义配置。

### 自定义快捷键

1. 打开应用后，点击菜单栏 **File** > **Settings**
2. 在设置窗口中点击要修改的快捷键输入框
3. 按下你想要设置的快捷键组合
4. 点击 **保存** 按钮
5. 设置即时生效（或需重启应用）

## 项目结构

```
.
├── src/
│   ├── renderer.js             # 渲染进程（注入到网易云页面）
│   ├── settings-preload.js     # 设置窗口预加载脚本
│   ├── settings-renderer.js    # 设置窗口渲染进程
│   └── settings.html           # 设置界面
├── src-tauri/
│   ├── src/
│   │   └── lib.rs              # Rust 后端逻辑（主进程、快捷键管理、菜单）
│   ├── capabilities/           # 权限配置
│   ├── icons/                  # 应用图标
│   ├── tauri.conf.json         # Tauri 配置文件
│   └── Cargo.toml              # Rust 依赖配置
├── docs/
├── package.json
└── README.md
```

## 技术栈

- **Tauri 2.0** - 构建更小、更快、更安全的桌面应用
- **Rust** - 后端逻辑实现
- **JavaScript** - 前端交互与脚本注入
- **tauri-plugin-store** - 持久化配置存储
- **tauri-plugin-global-shortcut** - 全局快捷键支持

## 开发说明

### 添加新的快捷键操作

1. 在 `src-tauri/src/lib.rs` 的 `setup` 和 `with_handler` 中处理新的快捷键逻辑。
2. 在 `src-tauri/src/lib.rs` 的 `get_shortcuts` 和 `reset_shortcuts` 中添加默认配置。
3. 在 `src/renderer.js` 中实现具体的 DOM 操作控制逻辑。
4. 在 `src/settings.html` 中添加对应的设置项。

## 许可证

MIT
