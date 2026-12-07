# evtx-tools

把 Windows 事件日志（EVTX）解析为 SQLite 数据库或 CSV 文件。在 Linux 和 Windows 上可离线处理日志，按语言渲染事件消息，并通过内置或自定义 YAML 规则筛选场景。

## 从源码运行

构建需要 Rust stable 及本机 C/C++ 工具链。解析需要一份由 [msgdb-dump](https://github.com/kitsch-9527/msgdb-dump) 生成的单文件消息库，当前支持 schema_version 9。先用 info 确认版本和提供程序数量。

```sh
git clone https://github.com/kitsch-9527/evtx-tools.git
cd evtx-tools
cargo build --release --locked
cargo run --release --locked -- info messages.db
cargo run --release --locked -- parse Security.evtx --msg-db messages.db -o events.db
```

写入 SQLite 时会重建事件表。请为每次分析指定独立的输出文件。要生成英文 CSV 并保留原始 XML，可以运行：

```sh
cargo run --release --locked -- parse Security.evtx --msg-db messages.db --lang en-US --with-xml --format csv -o events.csv
```

同时导出两种格式时，`--format both -o report` 会生成 `report.db` 和 `report.csv`。

使用 `--profile security` 启用内置规则，可重复传入不同 profile。使用 `--rules-dir` 加载自定义规则。默认语言为 zh-CN，默认工作线程数为 4。所有参数可通过 `cargo run -- parse --help` 查看。

## 项目导航

| 路径 | 内容 |
| --- | --- |
| [evtx-tools-cli](evtx-tools-cli/src/main.rs) | 命令行参数、消息库选择和规则加载 |
| [evtx-tools-core](evtx-tools-core/src/lib.rs) | EVTX 解析、消息渲染、统计和输出存储 |
| [rules](rules/) | 编译时嵌入的场景规则 |
| [docs](docs/) | [架构](docs/ARCHITECTURE.md)、[数据流](docs/DATA-FLOW.md)和[已知限制](docs/KNOWN-LIMITATIONS.md) |
| [ci](ci/) | 可在本地复现的 CI 测试准备步骤 |
| [scripts](scripts/) | Windows 开发脚本 |

开发与测试见[贡献指南](CONTRIBUTING.md)。发布准备与验收见[开源整理计划](docs/OPEN-SOURCE-PLAN.md)。

## 许可

本项目采用 [MIT 许可证](LICENSE)。
