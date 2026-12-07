# 查询 events.db

parse 的 SQLite 输出是一份事件快照。每行对应一条成功解析的记录。使用 sequence_number 还原处理顺序，使用 event_time 查看事件时间。可选属性可能为 NULL；raw_xml 仅在启用 --with-xml 时填充。

```sql
SELECT event_record_id, event_time, provider_name, event_id, message, render_via
FROM events
ORDER BY sequence_number
LIMIT 20;

SELECT render_via, COUNT(*) AS records
FROM events
GROUP BY render_via;

SELECT value FROM meta WHERE key = 'msgdb_fingerprint';
```

render_via 用于区分消息变体匹配、回退、直接文本和生成结果。msgdb_fingerprint 描述本次运行使用的消息库，可用于核对两份报告的来源。需要获取当前数据库的完整列清单时，执行 `PRAGMA table_info(events);`。建表与索引的定义见 [sqlite.rs](../../evtx-tools-core/src/storage/sqlite.rs)，CSV 表头见 [csv.rs](../../evtx-tools-core/src/storage/csv.rs)。

| render_via | 如何解释 message |
| --- | --- |
| `variant` | 按事件描述符匹配到消息资源 |
| `variant_qualifier` | 经典事件通过 Qualifier 与事件 ID 的组合键命中资源 |
| `win32_eid_fallback`、`win32_zero_fallback` | 采用 Win32 错误码文本，需结合提供程序与原始字段判断 |
| `data_text` | 来自事件负载内的文本 |
| `generated` | 工具根据事件字段合成的描述 |
| `na` | 无可用消息，输出占位值 |

对比两次解析时，可从 `msgdb_fingerprint` 的 JSON 中取出 `sha256` 和 `render_lang`，分别核对消息库文件内容与请求的语言。指纹还包含本地消息库路径，分享事件库时请留意该字段。
