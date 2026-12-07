# 阅读事件记录时会遇到的术语

| 术语 | 在 evtx-tools 中的含义 |
| --- | --- |
| EVTX | Windows 事件日志文件。文件按块保存记录，记录包含系统字段和事件负载。 |
| Provider 与 Channel | 前者标识产生事件的提供程序，后者表示记录所在的日志通道，例如 System。 |
| Event ID 与 Record ID | Event ID 在提供程序上下文中标识事件类型，同类事件可以反复出现。Record ID 标识日志中的一次记录。 |
| 消息变体 | 同一提供程序与 Event ID 的不同版本或描述符组合可以使用不同模板。 |
| 消息库 | msgdb-dump 在 Windows 上收集资源后生成的 SQLite 文件，供离线解析时查询模板、语言和参数映射。 |
| 事件库 | parse 写出的 SQLite 快照，包含解析后的记录，可按配置附带统计和场景表。 |
| Profile | CLI 随包提供的 YAML 场景规则，例如 security。匹配条件和输出列由规则定义。 |
| 处理序号 | sequence_number 表示解析顺序。按时间排序和按序号排序可以回答不同问题，例如日志时钟是否曾回拨。 |

以服务状态变化为例，多个记录可以共享提供程序 Service Control Manager 和 Event ID 7036。每次变化有各自的记录号、时间和参数。离线渲染需要将该次事件的参数填入对应语言的消息模板。项目的[双语样本](../README.md)演示了如何从日志和消息库得到两种语言的事件文本。

查找模块入口见[架构](ARCHITECTURE.md)，跟踪一次运行见[数据流](DATA-FLOW.md)，核对产物见[事件库查询](schemas/events.md)。
