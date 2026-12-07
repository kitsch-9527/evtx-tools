# evtx-tools

evtx-tools 是一个 Rust 命令行工具。它在 Linux 或 Windows 上读取 EVTX，结合从来源主机导出的消息库还原事件文本，并把记录写成可查询的 SQLite 或 CSV。分析人员可以在离线环境里追查一条事件，同时看到它的原始字段、显示消息和消息来源。

## Windows 导出耗时

**552 条服务控制管理器事件的 CSV 导出耗时降低了 70.2%**。计时覆盖读取离线 EVTX、渲染英文消息和写入 CSV。下表为 Windows Server 2025 上预热后各运行 7 轮的中位数。

| 测试样本 | evtx-tools（4 线程） | PowerShell `Get-WinEvent` + `Export-Csv` | 消息文本一致 |
| --- | ---: | ---: | ---: |
| 552 条服务事件 | **31.53 ms** | 105.87 ms | 545 / 552 |
| 6 条服务事件 | 22.22 ms | **3.84 ms** | 6 / 6 |

552 条样本的加速比为 **3.36×**。在 6 条样本上，已启动的 PowerShell 会话耗时更短，evtx-tools 每轮都需启动进程并打开消息库。两端输出的 CSV 列数不同。逐轮数据、记录号差异及复测命令见[性能说明](docs/PERFORMANCE.md)。

## 从源码运行

构建需要 Rust stable 及本机 C/C++ 工具链。解析需要一份由 [msgdb-dump](https://github.com/kitsch-9527/msgdb-dump) 生成的单文件消息库，当前支持 schema_version 9。在当前源码根目录构建后，用 info 确认版本和提供程序数量。示例中的 messages.db 和 Security.evtx 请替换为自己的文件。

```sh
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

## 一个可复现的例子

测试样本包含 6 条 Service Control Manager 事件，事件 ID 均为 7036。在两个仓库并排检出同一配套版本后，从本仓库运行以下命令。需要 Rust、Go 和 Python 3；首次运行会下载依赖和经过 SHA-256 校验的 EVTX 样本。

```sh
python ci/test-msgdb.py ../msgdb-dump
```

这个例子调用 Go 写库函数生成带中英文模板的临时数据库，再运行 Rust CLI。测试逐条核对 SQLite 中的提供程序、事件 ID、文本和 `render_via`，并检查 CSV 中的消息。模板来自测试夹具，可以在没有 Windows 消息资源的开发机上重现。[联动测试](ci/test-msgdb.py)

## 值得读的实现

- **并行解析如何保留事件顺序？** EVTX 可以按块并行读取。分片读取器按原始块序交付结果，因此用 `sequence_number` 查询时仍能还原文件顺序。[分片实现与顺序测试](evtx-tools-core/src/shard.rs)
- **一条显示消息从哪里来？** 同一事件 ID 可能对应多个版本或语言。解析管道记录实际使用的渲染路径，输出库中的 `render_via` 可用于区分变体命中与回退。[消息解析器](evtx-tools-core/src/resolver.rs) · [事件查询示例](docs/schemas/events.md)

## 项目导航

| 路径 | 内容 |
| --- | --- |
| [evtx-tools-cli](evtx-tools-cli/src/main.rs) | 命令行参数、消息库选择和规则加载 |
| [evtx-tools-core](evtx-tools-core/src/lib.rs) | EVTX 解析、消息渲染、统计和输出存储 |
| [内置规则](evtx-tools-cli/rules/) | 编译时嵌入的场景规则 |
| [docs](docs/) | [领域术语](docs/CONTEXT.md)、[架构](docs/ARCHITECTURE.md)、[数据流](docs/DATA-FLOW.md)和[已知限制](docs/KNOWN-LIMITATIONS.md) |
| [ci](ci/) | 可在本地复现的 CI 测试准备步骤 |
| [scripts](scripts/) | Windows 开发脚本 |

开发与测试见[贡献指南](CONTRIBUTING.md)。发布准备与验收见[开源整理计划](docs/OPEN-SOURCE-PLAN.md)。

## 许可

本项目采用 [MIT 许可证](LICENSE)。
