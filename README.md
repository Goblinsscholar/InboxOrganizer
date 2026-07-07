# InboxOrganizer

> **Do One Thing Well** — 一键整理你的 Inbox 临时文件夹。

InboxOrganizer 是一个极简的 Windows 命令行工具，专注于**整理指定目录下的文件**。

它**不是**文件管理器，也**不是**资源整理软件，更不会扫描整个磁盘。它唯一做的事就是：把你塞满杂物的 Inbox 目录，按文件类型分类到对应的子目录中。

---

## 使用场景

Windows 用户的桌面或下载目录（`Inbox`）往往会堆积大量文件：

```
Inbox/
├── photo.png
├── paper.pdf
├── video.mp4
├── archive.zip
├── song.mp3
├── main.rs
└── notes.txt
```

右键 → **整理 Inbox** → 自动整理为：

```
Inbox/
├── Images/
│   └── photo.png
├── Documents/
│   ├── paper.pdf
│   └── notes.txt
├── Videos/
│   └── video.mp4
├── Archives/
│   └── archive.zip
├── Audio/
│   └── song.mp3
├── Code/
│   └── main.rs
└── Others/
```

---

## 设计理念

- **无 GUI** — 没有任何界面
- **无后台常驻** — 用完即退
- **无托盘图标**
- **无安装程序** — 纯绿色软件
- **无复杂配置**
- **单文件 EXE** — 一个 exe 走天下

---

## 安装

### 1. 下载/编译

**下载 Release：**
从 [Releases](../../releases) 页面下载 `InboxOrganizer.exe`，放到任意目录。

**或自行编译：**
```bash
cargo build --release
```
将 `target/release/InboxOrganizer.exe` 复制到任意目录。

### 2. 安装右键菜单

以**管理员身份**运行 `install.bat`：

```
右键 install.bat → "以管理员身份运行"
```

安装后，在任意文件夹上右键，菜单中出现 **"整理 Inbox"**。

![右键菜单示例](screenshots/context-menu.png)

### 3. 使用

1. 打开你的 Inbox 文件夹
2. 在文件夹空白处（或文件夹本身）右键
3. 点击 **"整理 Inbox"**
4. 等待自动整理完成，程序自动退出

---

## 卸载

以**管理员身份**运行 `uninstall.bat`，即可删除右键菜单。

---

## 分类规则

默认分类规则定义在 `config/extensions.json` 中，你可以自由编辑。

| 分类 | 扩展名 |
|------|--------|
| **Images** | `jpg`, `jpeg`, `png`, `gif`, `bmp`, `webp`, `svg`, `ico`, `tiff`, `tif` |
| **Documents** | `pdf`, `doc`, `docx`, `ppt`, `pptx`, `xls`, `xlsx`, `txt`, `md`, `csv`, `rtf` |
| **Videos** | `mp4`, `avi`, `mkv`, `mov`, `wmv`, `flv`, `webm` |
| **Archives** | `zip`, `rar`, `7z`, `tar`, `gz`, `bz2`, `xz` |
| **Audio** | `mp3`, `wav`, `flac`, `aac`, `ogg`, `wma` |
| **Code** | `rs`, `py`, `js`, `ts`, `go`, `c`, `cpp`, `h`, `hpp`, `java`, `css`, `html`, `sh`, `bat`, `ps1`, `json`, `xml`, `yaml`, `yml`, `toml` |
| **Others** | 未匹配的所有文件 |

示例 `config/extensions.json`：

```json
{
  "Images": ["jpg", "png", "gif", "webp"],
  "Documents": ["pdf", "doc", "docx", "xlsx"]
}
```

---

## 命令行用法

```bash
InboxOrganizer.exe "<目录路径>"
```

例如：
```bash
InboxOrganizer.exe "C:\Users\Me\Downloads"
```

### 输出示例

```
Scanning...

  Move:
    photo.png
    → Images

  Move:
    paper.pdf
    → Documents

Done. 15 files processed.
```

---

## 项目结构

```
InboxOrganizer/
├── src/
│   ├── main.rs          # 入口：参数解析、日志、Debug/Release 模式
│   ├── config.rs         # 配置加载：JSON 解析 + 内置 fallback
│   ├── classifier.rs     # 文件分类：扩展名 → 分类
│   ├── organizer.rs      # 整理编排：遍历、移动、回调
│   └── utils.rs          # 工具函数：安全移动、自动重命名
├── config/
│   └── extensions.json   # 分类规则配置
├── install.bat           # 右键菜单安装脚本
├── uninstall.bat         # 右键菜单卸载脚本
├── Cargo.toml
└── README.md
```

---

## 技术栈

- [Rust](https://www.rust-lang.org/) — 单文件 EXE，启动快，无运行时依赖
- 依赖 crate：`serde` + `serde_json`（仅用于 JSON 解析）

---

## 开发

```bash
# 运行测试
cargo test

# 编译 Release
cargo build --release

# 运行（Debug 模式，结束后等待按键）
cargo run -- "."

# 运行（Release 模式，结束后自动退出）
cargo run --release -- "."
```

---

## License

MIT License

Copyright (c) 2026

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
