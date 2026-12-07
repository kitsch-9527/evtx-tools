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
