# evtx-tools 开发说明

环境准备、验证命令与贡献约定见[贡献指南](CONTRIBUTING.md)。模块边界见[架构](docs/ARCHITECTURE.md)，用户命令见[使用说明](README.md)。

## 架构与约束

### 管道架构
```
EVTX → parser → extract_fields → sequence_number 赋值
  → substitute(%1 %2 + %%N)
  → events 主表 + 路由场景表 + 统计表
```

### Producer-Writer 分离
- **Producer**（主线程）：顺序迭代 EVTX，并行消息替换，按 20K batch 发送
- **Writer**（后台线程）：接收 batch，写 events 表、路由事件到场景表、更新统计
- 通过 `mpsc::sync_channel<Vec<ParsedEvent>>(4)` 通信

### 路由过滤（AND 跨字段，OR 同字段）
```
event_ids → channels → provider_like → message_like
```
- `event_ids` 最快（整数比较，extract_fields 后即可判断）
- `message_like` 最慢（需等待 substitute 完成）

### 统计表（Rust 端 HashMap 聚合）
- 各 `stat_*` 表，在 writer 线程中逐事件 feed
- `finalize()` 时单事务写入，零全表扫描
- `stat_event_id_hourly` 含 `min/max_sequence_number` → 时间跳变检测

### 命名约定
- Rust 函数：`snake_case`
- CLI 长选项：`kebab-case`（`--profile`, `--rules-dir`, `--no-stats`）
- 统计表：`stat_*`
- 场景表：规则 `table` 字段指定

### 错误处理
- 全项目使用 `Result<T, String>`（统一 `evtx_tools_core::Result`）
- `eprintln!` 输出警告，不中断解析
- CLI 入口 `main()` 捕获 error → exit 1

### 测试要求
- 所有新增功能必须带测试
- 核心逻辑优先用纯函数 + 单元测试
- SQLite 操作用 `Connection::open_in_memory()` 测试

## 验证

```bash
# Lua 1:1 对照验证
evtx-tools parse Security.evtx --msg-db xxx.db -o output --rules-dir data/lua-test-rules
sqlite3 output "SELECT COUNT(*) FROM lua_4624_4625;"
sqlite3 data/reference-dataset/reference.db "SELECT COUNT(*) FROM aevtx_4624_4625;"

# 时间跳变检测
sqlite3 output "
  SELECT a.hour_bucket, a.max_sequence_number, b.hour_bucket, b.min_sequence_number
  FROM stat_event_id_hourly a JOIN stat_event_id_hourly b
    ON a.event_id = b.event_id AND a.hour_bucket < b.hour_bucket
    AND a.max_sequence_number > b.min_sequence_number
  WHERE a.event_id = 4624;
"
```
