# Rust 构建

## 安装工具

构建工具默认使用最新稳定版。准备好 `rustup` 和 `just` 后，安装 Rust stable 工具链。

```bash
rustup toolchain install stable --profile minimal
```

构建 Linux 可执行文件时，下载适合本机系统和 CPU 的 Zig，解压后将 `zig` 所在目录加入 `PATH`。[Zig 官方下载页](https://ziglang.org/download/)

为 Rust stable 安装两个架构的 musl target，再安装 `cargo-zigbuild`。

```bash
rustup target add --toolchain stable x86_64-unknown-linux-musl aarch64-unknown-linux-musl
cargo +stable install cargo-zigbuild --locked
zig version
cargo-zigbuild --version
```

## 构建与打包

命令在仓库根目录运行，产物也写入该目录。`<binary>` 为 `justfile` 的 `app-name`。

| 命令 | 根目录产物 |
|---|---|
| `just build` / `just release` | 本机 Debug / Release 可执行文件 `<binary>` |
| `just release-linux-amd64` | 静态 musl 可执行文件 `<binary>-linux-amd64` |
| `just release-linux-arm64` | 静态 musl 可执行文件 `<binary>-linux-arm64` |
| `just package` | `<binary>-<version>.tar.gz` |
| `just package-linux-amd64` | `<binary>-<version>-linux-amd64.tar.gz` |
| `just package-linux-arm64` | `<binary>-<version>-linux-arm64.tar.gz` |

Linux 构建在本机执行 `cargo zigbuild`，使用项目的 `Cargo.lock`。打包命令先构建对应的 Release 二进制，再将其作为 `tools/bin/app` 与 `deploy/` 中的脚本一起归档。

## 设置与查看版本

可通过 `app_version` 指定版本，默认值为 `dev`。构建时间默认取当前 UTC 时间。双架构发布可以显式传入同一个时间。

```bash
export app_version=0.1.0
export APP_BUILD_TIMESTAMP="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
just release-linux-amd64
just release-linux-arm64
```

在对应系统上运行产物的 `--version`，可查看版本、Git 分支、完整 commit SHA 和本地时区的构建时间。`-V` 只显示应用名和版本。
