# ethornell-rs-bgi

**Ethornell / BURIKO General Interpreter（BGI）引擎的社区分支**，用于让 BGI 视觉小说在 Android 上运行。

> **这不是原版引擎，也不是官方分支。**
> - 上游项目：[xmoezzz/ethornell-rs](https://github.com/xmoezzz/ethornell-rs)（MPL-2.0）——BGI 引擎的 Rust 重实现；
> - BGI 原引擎由 **BURIKO（Buriko General Interpreter / Ethornell）** 开发；
> - 本仓库是对上述重实现的社区分支，保留上游全部版权与许可证声明，修改文件仍按 **MPL-2.0** 提供。

## 这个分支解决什么

上游 ethornell-rs 以桌面端为主。本分支补上 Android 宿主与 BGI 1.678 的兼容性，
目的是让 **[YukiHub](https://github.com/xm486/YukiHub) 的 BGI 入口能够完整运行《巧可甜恋》系列**，
尤其是《巧可甜恋3》（Amairo Chocolata 3，BGI 1.678）——它在 Android 上会卡在
“标题 → 选择分支 → 进入剧本”这一步。

## 本分支相对上游的修改

### Android 宿主

- 新增 C ABI `ethornell_android_*`（init / create / step / input / pause / surface /
  detach / event / diagnostics），由 Java 宿主驱动帧循环；
- 音频经 oboe/cpal，触摸与键盘输入按 Windows VK 语义映射；
- 看门狗阶段、最近原生调用、引擎日志落盘（写入宿主指定的用户根目录）。

### 存储策略（`ethornell-app::file_policy`）

- Android 上游戏目录只读：存档、配置、诊断写入用户私有覆盖层（`bgi-user/`）；
- 大小写不敏感的目录索引，未命中的文件查询不触盘（FUSE 上存档槽扫描不再逐项 `openat`）；
- 写/重命名/删除/建目录后精确失效；相对描述符访问，避免符号链接逃逸。

### BGI 1.678 兼容修复

- **脚本函数表**：按游戏实际打开的 `RecordTableOpen(1832, 8)` 学习 slot，不再假设 1.622 的地址
  1768（本作 1768 是无关标志位），并提供引擎自建表兜底；
- **脚本索引**：函数描述符的 `script_index` 改为按注册顺序生成（旧全局地址在本作无效）；
- **跨脚本函数调用**：`RecordTableFetch` 支持在相同记录长度的表之间按名字查找；
- **双位图转场**：`GraphConfigureSpriteDualBitmap` 允许 4:3 画布（1920×1440）与 16:9 窗口截图
  （1920×1080）尺寸不同，缩放次图后继续，而不是让脚本致命退出；
- **剧本播放**：影子 BCS 解释器可由 VM 解码后的 `.bcs` 载入驱动，库脚本保持可寻址，
  以便 `resolve`/`call` 进入。

## 与 YukiHub 的关系

YukiHub 使用本分支构建 `libethornell_mobile.so`，其 JNI 桥（`ethornell_bridge.c`）属于
YukiHub 自身代码（GPL-3.0），只通过公开的 `ethornell_android_*` C ABI 与本库交互。
本分支不包含任何游戏数据。

## 致谢（本分支新增）

以下感谢是本分支补充的，上游 README 未包含，也不代表上游作者参与或认可本分支：

- 感谢 **[ethornell-rs](https://github.com/xmoezzz/ethornell-rs)** 的作者：本分支的全部兼容性工作
  都建立在其 Rust 重实现、C ABI 与宿主框架之上；
- 感谢 **BURIKO** 设计并提供了 Ethornell / BGI 这一脚本与图形体系；
- 感谢提供日志、复现与测试反馈的玩家。

## 构建

```sh
# 桌面端
cargo build --release

# Android（aarch64）
cargo build --release -p ethornell-mobile --target aarch64-linux-android
```

Android 构建需要 NDK 工具链（clang / llvm-ar）以及
`CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER` 环境变量。
仓库不包含 `target/` 构建产物、游戏数据与本机路径信息。

## 目录结构

```
crates/ethornell-app       宿主运行时、图形、文件策略
crates/ethornell-vm        脚本 VM 与原生调用分发
crates/ethornell-script    BP/BCS 脚本解析与反编译
crates/ethornell-mobile    Android C ABI / 移动端入口
crates/ethornell-cli       命令行工具（归档、反编译、资源导出）
crates/ethornell-render    渲染后端
crates/ethornell-audio     音频
src/                       桌面/上游主程序与 ADR 文档
platform/                  Android ABI 头文件与文档
```

## 许可证

继承上游 **MPL-2.0**（见 `LICENSE`，未修改）。本分支修改的文件继续以 MPL-2.0 提供，
上游版权声明保持不变。
