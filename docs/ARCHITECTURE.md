# 架构

evtx-tools 是一个 Cargo 工作区。CLI 负责解释用户输入，核心库负责解析和写出；使用核心库的程序可直接调用 pipeline::run。运行 `cargo doc --workspace --no-deps --open` 可查看公开 API 和示例。

| 模块 | 职责 |
| --- | --- |
| [CLI](../evtx-tools-cli/src/main.rs) | 定义 info 和 parse 命令；校验输出格式，加载内置 profile 或用户规则 |
| [parser](../evtx-tools-core/src/parser.rs) 与 [shard](../evtx-tools-core/src/shard.rs) | 读取 EVTX 记录和元数据；可选的分片读取按文件顺序交付记录 |
| [pipeline](../evtx-tools-core/src/pipeline.rs) | 协调批处理、消息预热、渲染和输出，并报告进度 |
| [resolver](../evtx-tools-core/src/resolver.rs) 与 [substitute](../evtx-tools-core/src/substitute.rs) | 读取 v9 消息库、选择消息变体并展开参数 |
| [routing](../evtx-tools-core/src/routing.rs) 与 [stats](../evtx-tools-core/src/stats.rs) | 根据 YAML 匹配场景，聚合计数和时间分布 |
| [storage](../evtx-tools-core/src/storage/) | 写入 SQLite 与 CSV，并建立事件查询索引 |

消息库由独立的 Go 项目 msgdb-dump 生成。跨项目兼容性通过实际 SQLite 文件和 CLI 输出验证。处理顺序见[数据流](DATA-FLOW.md)，查询示例见[事件库格式](schemas/events.md)。
