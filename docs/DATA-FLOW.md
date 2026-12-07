# 从 Windows 消息资源到事件报告

1. 在 Windows 上运行 msgdb-dump，提取提供程序、消息 DLL 和可用语言资源，生成单文件 v9 SQLite 消息库。可用 evtx-tools info 检查库版本和覆盖的提供程序。
2. 运行 evtx-tools parse。输入为 EVTX 文件和消息库；命令行可通过 --msg-db 选择文件，也可通过 --msg-dir 在目录中发现唯一的 hotech-msg-*.db。
3. 解析器从日志读取记录，提取事件描述符和参数。管道按批次预热所需的消息变体，再结合请求的语言渲染文本。缺少目标语言资源时，解析器可回退到英语。
4. 写出事件数据。sequence_number 保留处理顺序，render_via 记录消息的来源。启用规则时，匹配事件会写入相应场景表；使用 --no-stats 可跳过统计表。
5. 需要比较两次结果时，检查输出库 meta 表中的 msgdb_fingerprint；输入日志相同、消息资源不同，也可能产生不同的文本。

生产端格式定义见 [msgdb-dump 仓库中的 schema 包](https://github.com/kitsch-9527/msgdb-dump)。读取端输出见[事件库格式](schemas/events.md)。
