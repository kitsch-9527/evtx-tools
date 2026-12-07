# Windows 上的离线 EVTX 导出性能

## 如何比较 Windows 原生导出

原生基线使用 PowerShell 7 的 `Get-WinEvent -Path ... -Oldest` 读取本地日志，访问每条记录的 `Message` 以触发 Windows 消息渲染，再用 `Export-Csv` 写出记录号、事件 ID、提供程序、消息和本地事件时间。evtx-tools 使用 release 构建、同一 EVTX 和来自该 Windows 环境的英文消息库，按默认四线程配置写出完整事件 CSV。二者都完成“从离线日志导出带消息的 CSV”这一任务。Windows 事件查看器的交互延迟、单独的 Windows API 调用和 SQLite 索引构建属于其他工作负载。

## 实测结果

Windows Server 2025（build 26100）、4 个逻辑处理器、PowerShell 7.6.10。两个样本均为 Service Control Manager 事件。消息库从 runner 上采集，限定该提供程序和英语资源。每组预热后测量七轮，表中为端到端耗时中位数。

| 输入 | 记录数 | Get-WinEvent | evtx-tools | 原生耗时 / Rust 耗时 | 消息文本相同 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 公开 7036 样本 | 6 | 3.84 ms | 22.22 ms | 0.17× | 6/6 |
| runner 的 System 通道 SCM 快照 | 552 | 105.87 ms | 31.53 ms | 3.36× | 545/552 |

在 552 条记录的快照上，evtx-tools 的导出耗时降低 **70.2%**，原生与 Rust 分别写出 73,061 和 229,526 字节。公开小样本上，已启动的 PowerShell 会话导出更快。两个样本均通过逐行时间、事件 ID 和提供程序检查；两端记录号在这两份导出日志中全部不同，Rust 读取 EVTX 记录头中的编号。较大样本有 7 条消息文本未匹配。上述比值描述这两种 CSV 导出流程，不能外推到其他提供程序、冷缓存或 GB 级日志。

公开样本可用 `python ci/prepare-fixture.py` 获取。较大样本取自当次 runner，可用以下命令在自己的 Windows 主机采集同类快照。具体事件数随主机变化。逐轮耗时、输出大小和两个输入的 SHA-256 见 [Windows 基准运行记录](https://github.com/kitsch-9527/evtx-tools/actions/runs/47793127528/job/146540108543)。

```powershell
wevtutil epl System system-scm.evtx "/q:*[System[Provider[@Name='Service Control Manager']]]"
.\msgdb-dump.exe --providers "Service Control Manager" --lang 1033 --out-dir .\messages
```

## 复测

在英文 Windows 环境中打开 PowerShell 7，从仓库根目录运行。将示例中的文件名替换为自己的日志和配套消息库。

```powershell
cargo build --locked --release
.\scripts\benchmark-windows.ps1 -Log .\System.evtx -MessageDb .\messages.db -Rounds 7
```

脚本先各跑一轮预热，核对两份输出的记录数，并逐行核对事件时间（微秒）、事件 ID 和提供程序。另行统计相同的记录号，以及去除尾部空白后完全相同的非空消息数。随后交替执行两个导出命令，输出每轮毫秒数和两份 CSV 的字节数。计时包含打开输入、渲染和写盘。PowerShell 会话已启动；Rust 每次启动新进程并打开消息库。消息库采集、release 编译和结果核对均在计时之外。[基准脚本](../scripts/benchmark-windows.ps1)

用各组耗时的中位数计算。加速倍数等于原生耗时除以 evtx-tools 耗时；耗时降幅等于 1 减去 evtx-tools 耗时除以原生耗时。小文件主要反映每次调用的固定成本。比较生产吞吐时，应对实际通道与大小分别测试，并记录输入摘要、消息匹配数、输出大小、存储设备与缓存状态。
