# Release Notes

## v1.1.8

### 日期排序和提交子图

- 修复合并历史中提交时间倒置导致子图乱序、区间查询提前停止而漏掉提交的问题。子图和主提交列表统一按拓扑约束下的提交者时间排序。短线性区间读到停止点就返回。
- 为 [#1](https://github.com/hebin123456/Biturbo/issues/1) 增加排序回归测试，涵盖单起点、多起点、重复起点、必需 HEAD、分页和共享缓存切换，并与真实 `git log --date-order` 对照。感谢 [@cyone123](https://github.com/cyone123) 在 [#2](https://github.com/hebin123456/Biturbo/pull/2) 中提供测试场景。
- 保留 v1.1.7 的分页行为。HEAD 同时作为起点和必需提交时，按整页读到 HEAD。C 接口和内存释放约定不变。

## v1.1.7

### 提交图加载

- 收到重复分支和 HEAD 起点时只遍历一次。首次加载按整页读到必需提交，避免仅因要求显示 HEAD 就取回全部历史。
- 线性历史支持从上一页末尾续读。缓存每个句柄最近一次符合条件的分页结果，缓存缓冲上限为 16 MiB。浅克隆不使用该缓存。
- 修复合并历史中共同祖先出现过早、最后一页恰好填满时误报仍有下一页、指定提交不在原起点列表中时可能遗漏的问题。

### 修订信息和稳定性

- 批量读取标题时复用作者信息。任一提交缺失时清空本批结果并返回错误，防止后续标题与提交号错位。
- 修复容量向上取整可能溢出及中途取消返回错误状态的问题。保留现有 C 接口和内存释放约定。

## v1.1.6

补发完整六平台资产：v1.1.5 的 macOS 两腿使用的 `macos-14` 镜像已被 GitHub
退役（2026-11-02），打 tag 后两个 macOS job 在数秒内被直接取消（无 runner
分配、无步骤），Release 因此缺 `libbiturbo.dylib` / `libbiturbo-x64.dylib`。
本版把两条 macOS 腿切到 `macos-latest`（Apple Silicon），其余与 v1.1.5 相同。

### 修复

- **macOS runner 迁移**：`macos-14` → `macos-latest`。macOS 14 镜像已于
  2026-11-02 正式退役，继续使用该标签的 job 会被立即取消。

### 新增（同 v1.1.5）

- **Windows ARM64 构建**（`aarch64-pc-windows-msvc`）
  - GitHub 原生 Windows ARM64 runner（`windows-11-arm`），与 x64 共用同一套
    MSVC 链路（`/DEF:` 导出 + `dumpbin` 校验），原生跑 `cargo test`。
  - Release 裸资产名 `biturbo-arm64.dll`（与 x64 的 `biturbo.dll` 区分），
    使用时重命名为 `biturbo.dll`；归档 `biturbo-windows-arm64-1.1.6.zip`。

### 平台覆盖

| 平台 | target | runner | 产物 | glibc 基线 |
|------|--------|--------|------|-----------|
| Windows x64 | `x86_64-pc-windows-msvc` | `windows-latest` | `biturbo.dll` | — |
| Windows ARM64 | `aarch64-pc-windows-msvc` | `windows-11-arm` | `biturbo-arm64.dll` | — |
| Linux x64 | `x86_64-unknown-linux-gnu` | `ubuntu-22.04` | `libbiturbo.so` | 2.35 |
| Linux ARM64 | `aarch64-unknown-linux-gnu` | `ubuntu-22.04-arm` | `libbiturbo-arm64.so` | 2.35 |
| macOS ARM64 | `aarch64-apple-darwin` | `macos-latest` | `libbiturbo.dylib` | — |
| macOS x64 | `x86_64-apple-darwin` | `macos-latest`（跨 arch） | `libbiturbo-x64.dylib` | — |

## v1.1.5

本次发布新增 Windows ARM64（`aarch64-pc-windows-msvc`）平台产物。

### 新增

- **Windows ARM64 构建**（`aarch64-pc-windows-msvc`）
  - CI 使用 GitHub 公开仓库免费提供的原生 Windows ARM64 runner
    （`windows-11-arm`），与 Windows x64 共用同一套 MSVC 链路：
    `ilammy/msvc-dev-cmd` 以 `arch: arm64`（`vcvarsall arm64`）注入原生
    ARM64 工具链，`build.rs` 的 `/DEF:biturbo.def` 导出控制与
    `dumpbin /exports` 校验对两条腿完全一致。
  - 原生编译、原生跑 `cargo test`（含 tests/ 下的 FFI 集成测试），不做交叉编译。
  - Release 裸资产名为 `biturbo-arm64.dll`（与 x64 的 `biturbo.dll` 区分，避免
    两个矩阵 job 上传同名资产冲突），使用时重命名为 `biturbo.dll` 即可
    （运行时按库名 `biturbo.dll` 加载）；归档为
    `biturbo-windows-arm64-1.1.5.zip`。

### 平台覆盖

| 平台 | target | runner | 产物 | glibc 基线 |
|------|--------|--------|------|-----------|
| Windows x64 | `x86_64-pc-windows-msvc` | `windows-latest` | `biturbo.dll` | — |
| Windows ARM64 | `aarch64-pc-windows-msvc` | `windows-11-arm` | `biturbo-arm64.dll` | — |
| Linux x64 | `x86_64-unknown-linux-gnu` | `ubuntu-22.04` | `libbiturbo.so` | 2.35 |
| Linux ARM64 | `aarch64-unknown-linux-gnu` | `ubuntu-22.04-arm` | `libbiturbo-arm64.so` | 2.35 |
| macOS ARM64 | `aarch64-apple-darwin` | `macos-14` | `libbiturbo.dylib` | — |
| macOS x64 | `x86_64-apple-darwin` | `macos-14`（跨 arch） | `libbiturbo-x64.dylib` | — |

## v1.1.4

本次发布新增 macOS x64（Intel Mac）平台产物。

### 新增

- **macOS x64 构建**（`x86_64-apple-darwin`）
  - CI 使用 `macos-14`（Apple Silicon）runner 跨 arch 构建：Apple 工具链原生
    支持跨架构（clang `-arch x86_64` / ld64 双 arch 通吃），无需 Intel runner。
  - 三条原生腿的跨 arch 对齐：Rust 侧 rustc 按 target 出 x86_64 代码；cc 腿
    （静态 zlib）由 cc crate 按 TARGET 自动加 `-arch x86_64`；cmake 腿
    （vendored libgit2）显式指定 `CMAKE_OSX_ARCHITECTURES=x86_64`（否则 cmake
    默认按宿主 arm64 编译，链接期 Mach-O 架构不匹配直接失败）。tests 在
    arm64 runner 上经 Rosetta 2 运行 x86_64 测试二进制，等价于一次真实的
    目标架构自检。
  - Release 裸资产名为 `libbiturbo-x64.dylib`（与 ARM64 的 `libbiturbo.dylib`
    区分，避免两个矩阵 job 上传同名资产冲突），使用时重命名为
    `libbiturbo.dylib` 即可（运行时按库名 `libbiturbo.dylib` 加载）；归档为
    `biturbo-macos-x64-1.1.4.zip`。消费方 ForkPlus 的 osx-x64 发布包即依赖
    本资产（csproj 按 `RuntimeIdentifier == 'osx-x64'` 分流拉取）。

### 平台覆盖

| 平台 | target | runner | 产物 | glibc 基线 |
|------|--------|--------|------|-----------|
| Windows x64 | `x86_64-pc-windows-msvc` | `windows-latest` | `biturbo.dll` | — |
| Linux x64 | `x86_64-unknown-linux-gnu` | `ubuntu-22.04` | `libbiturbo.so` | 2.35 |
| Linux ARM64 | `aarch64-unknown-linux-gnu` | `ubuntu-22.04-arm` | `libbiturbo-arm64.so` | 2.35 |
| macOS ARM64 | `aarch64-apple-darwin` | `macos-14` | `libbiturbo.dylib` | — |
| macOS x64 | `x86_64-apple-darwin` | `macos-14`（跨 arch） | `libbiturbo-x64.dylib` | — |

## v1.1.3

本次发布新增 Linux ARM64（aarch64）平台产物。

### 新增

- **Linux ARM64 构建**（`aarch64-unknown-linux-gnu`）
  - CI 使用 GitHub 公开仓库免费提供的原生 ARM64 runner（`ubuntu-22.04-arm`），
    glibc 基线与 Linux x64 一致（2.35），产物在 Ubuntu 22.04 / 24.04 及更新
    发行版上均可加载。
  - 使用原生 ARM64 runner，不做交叉编译。两条 Linux 构建腿均显式改用工具链
    自带的 rust-lld（CI 中通过 RUSTFLAGS 注入 `-B<sysroot>/gcc-ld` +
    `-fuse-ld=lld`）：rustc 链接 cdylib 时会注入自己的 anonymous 版本脚本，
    与 `biturbo.exports.map`（同为 anonymous 脚本）在 GNU ld 下无法共存
    （`anonymous version tag cannot be combined with other version tags`，
    v1.1.1 已知限制）；lld 则按命令行合并两份脚本，且精确符号匹配优先于
    `local: *` 通配，导出列表不受影响。x86_64 上 rustc 默认即 rust-lld，
    aarch64 上默认 GNU ld，显式指定使两腿链路一致，也免受 rustc 默认
    链接器变动影响。
  - Release 裸资产名为 `libbiturbo-arm64.so`（与 x64 的 `libbiturbo.so` 区分，
    避免两个矩阵 job 上传同名资产冲突），使用时重命名为 `libbiturbo.so` 即可
    （运行时按库名 `libbiturbo.so` 加载）；归档为
    `biturbo-linux-arm64-1.1.3.zip`。

### 平台覆盖

| 平台 | target | runner | 产物 | glibc 基线 |
|------|--------|--------|------|-----------|
| Windows x64 | `x86_64-pc-windows-msvc` | `windows-latest` | `biturbo.dll` | — |
| Linux x64 | `x86_64-unknown-linux-gnu` | `ubuntu-22.04` | `libbiturbo.so` | 2.35 |
| Linux ARM64 | `aarch64-unknown-linux-gnu` | `ubuntu-22.04-arm` | `libbiturbo-arm64.so` | 2.35 |
| macOS ARM64 | `aarch64-apple-darwin` | `macos-14` | `libbiturbo.dylib` | — |

CI matrix `fail-fast: false`，单平台失败不影响其他平台构建。

## v1.1.2

本次发布修复 Linux 产物的 glibc 兼容性问题：v1.1.0/v1.1.1 的 `libbiturbo.so`
在 `ubuntu-latest`（24.04, glibc 2.39）上构建，携带 `GLIBC_2.39` 符号版本依赖
（`pidfd_spawnp` / `pidfd_getpid` 等），导致 Ubuntu 22.04（glibc 2.35）及多数
LTS 发行版加载失败：`version 'GLIBC_2.39' not found`。

### 修复

- **Linux x64 构建基线降级**：CI runner 从 `ubuntu-latest` 锁定为 `ubuntu-22.04`
  （glibc 2.35）。glibc 动态链接只向前兼容（新系统可跑老二进制，反之不行），
  在 2.35 基线构建的产物可同时运行在 22.04 / 24.04 / 26.04 及更新的 glibc 发行版上，
  仅在 <2.35 的极老系统上不可用。
- 构建后产物验证基线同步：`objdump -T` 最高符号版本应 ≤ `GLIBC_2.35`。

### 平台覆盖

| 平台 | target | runner | 产物 | glibc 基线 |
|------|--------|--------|------|-----------|
| Windows x64 | `x86_64-pc-windows-msvc` | `windows-latest` | `biturbo.dll` | — |
| Linux x64 | `x86_64-unknown-linux-gnu` | `ubuntu-22.04` | `libbiturbo.so` | 2.35 |
| macOS ARM64 | `aarch64-apple-darwin` | `macos-14` | `libbiturbo.dylib` | — |

CI matrix `fail-fast: false`，单平台失败不影响其他平台构建。

## v1.1.1

本次发布扩展构建矩阵，新增 macOS ARM64（Apple Silicon）原生平台产物。

### 新增

- **macOS ARM64 构建**（`aarch64-apple-darwin`）
  - CI 使用 `macos-14`（Apple Silicon M1）standard runner
  - 产物 `libbiturbo.dylib` 归档为 `biturbo-macos-arm64-1.1.1.zip`
  - 仅构建 ARM64（Apple Silicon，2020 年后 Mac 主流架构），不再构建 x64

### 已知限制

- **Linux ARM64 暂未纳入 CI**：aarch64 binutils 的 `ld` 不允许同时传两个
  `--version-script`（rustc 自动生成一个 + 本仓库 `biturbo.exports.map` 一个），
  触发 `anonymous version tag cannot be combined with other version tags`。
  即便 `biturbo.exports.map` 改为 anonymous 版本脚本仍无法绕过。后续需要改用
  `--dynamic-list` 或 Rust `#[no_mangle]` 默认导出机制才能支持，暂搁置。

### 平台覆盖

| 平台 | target | runner | 产物 |
|------|--------|--------|------|
| Windows x64 | `x86_64-pc-windows-msvc` | `windows-latest` | `biturbo.dll` |
| Linux x64 | `x86_64-unknown-linux-gnu` | `ubuntu-latest` | `libbiturbo.so` |
| macOS ARM64 | `aarch64-apple-darwin` | `macos-14` | `libbiturbo.dylib` |

CI matrix `fail-fast: false`，单平台失败不影响其他平台构建。

## v1.0.2

本次发布围绕"完善 FFI 内存容量语义与行为一致性"展开，重点修复了提交图遍历、引用哈希、语法高亮及配置序列化等问题。

### 修复与改进

- **提交图遍历（`bt_commits.rs`）**
  - 多 tip 提交图遍历从手写的 `BinaryHeap` 拓扑排序改为直接使用 `git2` 的 `revwalk` + `TOPOLOGICAL` 排序，保证遍历顺序的确定性。
  - `bt_get_commit_subgraph` / `bt_get_commit_subgraph_2` 重写为统一的 `get_commit_subgraph_date_order`，采用 `revwalk` + `TIME`（日期序）遍历，并支持 `stop_after` 提前终止。
  - 新增 `alloc_and_copy_slice_with_cap` 与 `next_legacy_capacity`，输出缓冲区的 `oids_cap` / `indexes_cap` 现按 `next_power_of_two` 计算，采用 2 的幂次容量语义。
  - `bt_search_commits` 现支持按 commit 的 SHA-1 十六进制串进行匹配，原先仅匹配提交信息。
  - `bt_get_commits` 在传入 `required_oids` 时不再限制 `max_count`，确保指定提交必被包含。
  - `bt_release_commit_storage` 释放后不再清零调用方字段，避免悬空访问。

- **引用列表（`bt_references.rs`）**
  - 引用哈希算法从 FNV-1a 改为 `DefaultHasher`（SipHash），实现确定性的引用哈希：遍历时过滤 `FETCH_HEAD` / `MERGE_HEAD`，tag 引用自动 peel 到目标对象，symref 用 `0`/`1` 标记。
  - `assign_bytes` / `assign_vector` 现保留 `Vec` 的真实 `capacity`，使输出 `BtBuf.cap` 反映真实容量。
  - `bt_release_references` 释放后不再清零字段。

- **仓库管理配置（`bt_repository_manager.rs`）**
  - `color` 字段支持字符串名称（`Red` / `Orange` / `Yellow` / `Green` / `Blue` / `Violet`）与整数互转，序列化时输出可读名称。
  - `scan_depth` 默认值改为 `5`。
  - 兼容旧版 TOML 中 `repository`（单数）字段名，读取时自动回退。
  - 通过 `skip_serializing_if` 清理默认值输出，使配置文件更简洁。

- **语法高亮（`bt_highlight_syntax.rs`）**
  - 重写语法样式判定逻辑，按语言（C# / Rust / JS-TS）分别返回不同样式：关键字（2）、类型（3）、修饰符（5）、字面量（7），替代原先统一的 keyword/type 判断，实现按语言区分的着色规则。

- **进程输出（`bt_process.rs`）**
  - `bt_spawn_with_output` 的 stdout / stderr 输出缓冲区改用 `next_power_of_two`（最小 16）的容量分配，采用 2 的幂次容量语义；并补齐 stderr 分配失败时回滚 stdout 的内存释放。

- **释放函数统一（`bt_stashes.rs` / `bt_tags.rs`）**
  - 多个 `bt_release_*` 函数不再使用 `ptr::replace` 清零调用方字段，与 v1.0.1 的 `bt_release_vec` 修复保持一致，规避释放后被改写导致的悬空访问。

- **图像解码（`bt_decode_image.rs`）**
  - TGA 解码失败的错误信息改为 `"failed to fill whole buffer"`，统一错误信息格式。

### 测试与文档自动化

- **单元测试覆盖**：新增对核心纯函数的单元测试，从原先仅 `bt_layout_treemap` 一个模块扩展到 9 个模块，覆盖：
  - `BtOid` 字节序/往返（`types.rs`）
  - `hex_nibble` 十六进制解析边界（`bt_oid.rs`）
  - `next_legacy_capacity` / `btoid_to_hex` 容量与格式（`bt_commits.rs`）
  - `legacy_vec_capacity` 进位语义（`bt_process.rs`）
  - `color_to_name` / `color_from_name` 互转与 TOML 序列化往返、旧字段兼容（`bt_repository_manager.rs`）
  - `syntax_style` 多语言样式判定（`bt_highlight_syntax.rs`）
  - `decode_tga_to_bmp` 各类 TGA 编码与异常输入（`bt_decode_image.rs`）
  - `tokenize_chunk_header` / `add_diff_header_path_tokens` diff 分词（`bt_parse_patch.rs`）
  - 所有新增测试为纯函数测试，不依赖外部动态库，随 `cargo test --lib` 在 Build Windows 流水线运行。
- **API 文档自动化**：新增 [`docs.yml`](./.github/workflows/docs.yml) 工作流，推送 `master` 时在 Windows runner 构建 `cargo doc` 并部署到 GitHub Pages，提供在线 API 文档。
- **CI 工作流对齐 ForkPlus**：将原 `release.yml` 重命名为 [`build-windows.yml`](./.github/workflows/build-windows.yml)，统一 `name: Build Windows`，新增 `workflow_dispatch` 手动触发与 `upload-artifact` 步骤；README 头部新增 Build 徽章，便于一眼看到 Windows 构建状态。

## v1.0.1

首个公开发布版本的基础修复，主要解决 FFI 边界的崩溃与内存安全问题。

### 修复

- **Treemap 布局崩溃（`bt_layout_treemap.rs`）**
  - 用 `catch_unwind` 包裹 FFI 入口，防止内部 panic 中止宿主进程。
  - 重写为 `layout_legacy_recursive`，实现标准的 squarify 算法（`total_without_last` / `first_ratio` / `legacy_aspect`），修正了行沿错误边铺开以及节点面积随 `remaining` 缩放导致留缝的两个缺陷。

- **进程回调按行读取（`bt_process.rs`）**
  - `bt_spawn_with_callback` 的 stdout / stderr 读取线程从 4KB 定长 chunk 改为 `read_until(b'\n')` 按行回调，与 `ReadLineCallback` 的语义一致。

- **释放后改写字段（`bt_release_vec.rs`）**
  - 释放 `BtBuf` 后不再改写调用方的 `ptr` / `len` / `cap` 字段，避免在 use-after-free 场景下产生悬空访问。
