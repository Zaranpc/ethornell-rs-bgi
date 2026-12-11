# ethornell-rs（BGI 引擎分支）

本仓库是 [ethornell-rs](https://github.com/xmoezzz/ethornell-rs) 的一个分支。
上游是对 Ethornell / BURIKO General Interpreter（BGI）视觉小说引擎的 Rust 重实现；
本分支在上游基础上加入了 **Android 宿主支持** 与 **BGI 1.678 兼容性修复**，
用于 YukiHub 的 BGI 引擎嵌入。

> 上游项目：<https://github.com/xmoezzz/ethornell-rs>
> 上游许可证：Mozilla Public License 2.0（见 `LICENSE`，未修改）
> 本分支维护者：GitHub `Zaranpc`

## 本分支新增的内容

- **Android 宿主（`ethornell-mobile`）**：C ABI `ethornell_android_*`（init/create/step/
  input/pause/surface/event/diagnostics），由 Java 宿主驱动帧循环，音频经 oboe/cpal。
- **Android 存储策略（`ethornell-app::file_policy`）**：游戏目录只读、存档/配置/诊断
  写入用户私有覆盖层；大小写不敏感的目录索引；写入/重命名/删除后精确失效；
  符号链接安全的相对描述符访问。
- **BGI 1.678 兼容**：
  - 脚本函数表按 `RecordTableOpen(1832, 8)` 学习 slot（不再假设 1.622 的地址），
    并提供引擎自建表兜底；
  - 函数描述符的脚本索引按注册顺序生成；
  - `RecordTableFetch` 支持同规格表之间的跨表查找；
  - `GraphConfigureSpriteDualBitmap` 允许不同尺寸的位图（4:3 画布 vs 16:9 截图），
    缩放次图而不是中断脚本；
  - 影子剧本播放器可由 VM 解码后的 `.bcs` 载入驱动，库脚本保持可寻址。
- **诊断**：看门狗阶段、最近原生调用、引擎日志落盘（写入宿主指定的用户根目录）。

## 构建

```sh
# 桌面端
cargo build --release

# Android（aarch64）
cargo build --release -p ethornell-mobile --target aarch64-linux-android
```

Android 构建需要 NDK 工具链（clang/llvm-ar）与 `CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER`。
仓库不包含 `target/` 构建产物与游戏数据。

## 目录结构

```
crates/ethornell-app       引擎主程序（宿主运行时、图形、文件策略）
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

沿用上游 **MPL-2.0**，未修改 `LICENSE`。修改过的文件仍按 MPL-2.0 提供。
本仓库只包含源码，不含游戏数据、构建产物或本机路径信息。
