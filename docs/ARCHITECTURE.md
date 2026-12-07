# 架构

evtx-tools 是一个 Cargo 工作区。CLI 负责解释用户输入，核心库负责解析和写出；使用核心库的程序可直接调用 pipeline::run。运行 `cargo doc --workspace --no-deps --open` 可查看公开 API 和示例。

| 模块 | 职责 |
| --- | --- |
| [参数](../evtx-tools-cli/src/args.rs)与 [parse 命令](../evtx-tools-cli/src/cmd_parse.rs) | 定义 info 和 parse 命令；校验输出格式，加载内置 profile 或用户规则 |
| [parser](../evtx-tools-core/src/parser.rs) 与 [shard](../evtx-tools-core/src/shard.rs) | 读取 EVTX 记录和元数据；可选的分片读取按文件顺序交付记录 |
| [pipeline](../evtx-tools-core/src/pipeline.rs) | 协调批处理、消息预热、渲染和输出，并报告进度 |
| [resolver](../evtx-tools-core/src/resolver.rs) 与 [substitute](../evtx-tools-core/src/substitute.rs) | 读取 v9 消息库、选择消息变体并展开参数 |
| [routing](../evtx-tools-core/src/routing.rs) 与 [stats](../evtx-tools-core/src/stats.rs) | 根据 YAML 匹配场景，聚合计数和时间分布 |
| [storage](../evtx-tools-core/src/storage/) | 写入 SQLite 与 CSV，并建立事件查询索引 |

消息库由独立的 Go 项目 msgdb-dump 生成。跨项目兼容性通过实际 SQLite 文件和 CLI 输出验证。处理顺序见[数据流](DATA-FLOW.md)，查询示例见[事件库格式](schemas/events.md)。

## 一条记录如何经过管道

```mermaid
flowchart LR
    E[EVTX 文件] --> P[顺序读取或分片重排]
    P --> B[批量提取字段并分配序号]
    M[v9 消息库] --> R[预热变体缓存并渲染]
    B --> R --> Q[有界批次队列]
    Q --> W[写入线程]
    W --> S[SQLite 事件与场景表]
    W --> C[CSV 事件行]
```

记录的文件顺序和事件时间可能不同。生产端按读取顺序从 0 分配 `sequence_number`，按批次交给写入线程。队列最多容纳四个待写批次，写出较慢时生产端会等待。SQLite 写入集中在一个线程，匹配到规则时才建立对应的场景表。CSV 输出只包含事件行。

## 如何还原显示消息

EVTX 记录保存提供程序、事件描述符和参数。Windows 显示的句子还依赖提供程序发布的本地化消息资源。同一提供程序和事件 ID 可以有多个模板，因此解析器还使用版本、级别、操作码、任务、关键字和通道查找候选变体。渲染阶段将事件参数代入模板中的 `%1` 等位置，并解析 `%%N` 参数消息引用。分析结果时可按 [render_via](schemas/events.md) 区分模板命中与各类回退。

## 在应用中复用

宿主通过 [PipelineConfig 与 run](../evtx-tools-core/src/pipeline.rs) 指定输入、消息库、输出和规则。进度回调由写入线程在批次写出后调用，宿主可以通过取消标志请求停止。取消时此前写入的批次可能已经落盘，调用方应以运行结果判断输出是否完整。
