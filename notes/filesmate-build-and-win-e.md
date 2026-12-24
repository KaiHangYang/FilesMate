# FilesMate 本地编译、部署与 Win+E 配置笔记

## 1. 安全与隐私审查结论

- **仓库来源**：`https://github.com/DieDust/FilesMate.git`（审查基线 commit：`8740029`）
- **遥测 / 数据收集**：未发现第三方统计、上报或遥测（telemetry / Sentry / PostHog 等）代码。
- **网络请求**：
  - 自动更新检查请求 GitHub Releases API（及 `gh-proxy.org`、`ghfast.top` 镜像），镜像清单有内置 Ed25519 公钥签名校验，安装包校验 SHA-256，下载强制 HTTPS。
  - `crates/transfer` 用于用户主动使用的 LocalSend、WebDrop、WebDAV、SFTP 传输。
- **凭据与服务**：
  - `CryptProtectData` / `CryptUnprotectData`（Windows DPAPI）仅用于加密用户保存的 WebDAV/SFTP 密码。
  - `filesmate-ntfs-service.exe` 是只读读取 NTFS USN 日志的索引服务，需用户单独授权安装。
- **预编译二进制**：仓库内唯一的预编译文件是 `installer\runtime\filesmate-mf-waveform-worker.exe`（音频波形预览），其 SHA-256 与 `installer\runtime\preview-support.json` 一致。不拷贝也能正常使用主程序。
- **隐私提示**：本地配置、索引及诊断日志会包含文件路径信息，对外分享日志前注意检查。

---

## 2. 本地编译

### 环境要点
- **Rust 工具链**：工程使用 `edition = "2024"`，需要 **Rust 1.85.0+**。
- **Visual Studio / Windows SDK**：
  - 本机 VS Community 2022 位于 `D:\Programs\VisualStudio\Microsoft Visual Studio\2022\Community`。
  - Windows 10/11 SDK 位于 `D:\Windows Kits\10\`（注册表 `KitsRoot10`）。
  - `vendor\gpui\build.rs` 编译着色器需要 `fxc.exe`，`crates\desktop\build.rs` 编译图标资源需要 `rc.exe`。因为 SDK 不在默认的 `C:\Program Files (x86)\Windows Kits\10\`，直接用普通 PowerShell 跑 `cargo build` 会报 `Failed to find fxc.exe`。

### 官方编译参数
对照 `.github/workflows/package-windows.yml`，主程序必须带上以下 features（否则会出现 `cannot find lertaro_query in fm_application`）：

```powershell
cargo build --locked --release -p filesmate-rust --bin filesmate-rust --features native-search-default,experimental-compact-hot-display,c-folder-cover-v4
```

### 使用编译脚本
工程根目录已提供 `build-release.bat`，会自动完成：
1. 从注册表读取 `KitsRoot10`，查找最新同时包含 `fxc.exe` 和 `rc.exe` 的 `10.*\x64` 目录。
2. 设置 `GPUI_FXC_PATH` 并把 SDK `x64` 目录加入 `PATH`。
3. 如当前 shell 没有 `cl.exe`，自动调用 D 盘的 `vcvars64.bat`。
4. 按官方 `--features` 参数执行 `cargo build --release`。

运行方式：
```powershell
.\build-release.bat
```

---

## 3. 移动到安装目录

不需要拷贝整个 `target\release\`，只需要复制以下 `.exe` 文件：

| 文件名 | 作用 | 是否需要 |
| --- | --- | --- |
| `filesmate-rust.exe` | 主程序 | **必需** |
| `fm-shell-menu-host.exe` | Windows 原生右键菜单宿主 | 建议 |
| `filesmate-preview-worker.exe` | 文件预览工作进程 | 建议 |
| `filesmate-office-preview.exe` | Office/WPS 文档预览 | 可选 |
| `filesmate-index-worker.exe` | 文件名索引工作进程 | 可选 |
| `filesmate-ntfs-service.exe` | NTFS 日志索引服务（需单独授权安装） | 可选 |

复制命令（示例目标目录 `D:\Programs\FileMates`）：
```powershell
$dest = "D:\Programs\FileMates"
New-Item -ItemType Directory -Force -Path $dest | Out-Null
Copy-Item -Path "E:\Projects\Self\FilesMate\target\release\filesmate-*.exe", "E:\Projects\Self\FilesMate\target\release\fm-shell-menu-host.exe" -Destination $dest -Force
```

### 注意事项
- **移动/删除前**：先完全退出 FilesMate；如果之前授权安装过 NTFS 服务，需先在旧目录执行 `.\filesmate-ntfs-service.exe --uninstall`。
- **释放磁盘空间**：确认新目录可正常使用后，源码目录可运行 `cargo clean` 清理 `target\` 编译缓存。

---

## 4. 配置 `Win + E` 唤起 FilesMate

### 原因
FilesMate 设置“默认资源管理器”修改的是当前用户的目录关联注册表：
- `HKCU\Software\Classes\Directory\shell`
- `HKCU\Software\Classes\Folder\shell`

这只对双击文件夹、外部程序打开目录生效。`Win + E` 由 Windows `explorer.exe` 硬编码接管，需要用键盘重映射工具拦截。

### 推荐方案：PowerToys 键盘管理器
1. 打开 **PowerToys → 键盘管理器（Keyboard Manager）→ 重映射快捷键**。
2. 扳机键选择 **`Win + E`**，勾选「允许组合键」。
3. 操作选择 **「打开应用」**，按如下填写：
   - **程序路径**：`D:\Programs\FileMates\filesmate-rust.exe`
   - **参数（可选）**：
     - 留空：激活/恢复已有主窗口（无 `--show` 参数，默认就是单实例激活）。
     - `--open ::{20D04FE0-3AEA-1069-A2D8-08002B30309D}`：每次打开/切换到“此电脑”。
   - **运行身份**：`正常`（不要以管理员身份运行，否则普通权限的 PowerToys 可能无法拉起前台窗口）。
   - **如果已在运行中**：**`启动另一个`（不要选 `显示窗口`）**
     - *原因*：选 `显示窗口` 时 PowerToys 自己找不到隐藏到托盘或自绘的 GPUI 窗口；选 `启动另一个` 会再次触发 `filesmate-rust.exe`，由 FilesMate 自身的单实例激活逻辑（`LaunchTarget::Activate`）把原窗口恢复并拉到前台，临时进程随即退出。
   - **窗口可见性**：`正常`
4. 点击 **保存**。

### 备选方案：AutoHotkey v2
如果不想用 PowerToys，也可安装 AutoHotkey v2，创建 `filesmate-win-e.ahk` 并放入 `shell:startup`：

```autohotkey
#Requires AutoHotkey v2.0
#e::Run "D:\Programs\FileMates\filesmate-rust.exe"
```
