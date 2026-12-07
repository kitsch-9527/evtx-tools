# 开源整理与发布计划

## 参考项目与取舍

| 上游实践 | 在 evtx-tools 中的落实 |
| --- | --- |
| [ripgrep](https://github.com/BurntSushi/ripgrep) 将 crates、CI、脚本与测试分开组织 | 保留已有 CLI / core 工作区边界，将公共测试样本准备放入 ci/，让本地和托管测试共用入口 |
| [fd](https://github.com/sharkdp/fd) 在 README 提供面向用户的用法，在根目录提供贡献指南 | README 从构建、检查消息库到首次解析，CONTRIBUTING.md 单独记录代码风格和测试命令，docs/ 保留设计细节 |

## 阶段与验收

| 阶段 | 工作与验收依据 | 状态 |
| --- | --- | --- |
| 使用入口 | README 中的包名、参数默认值、消息库版本与 CLI 对齐；根目录可找到贡献指南 | 已整理 |
| 目录与代码 | 保留现有 crate 路径和规则引用；用 rustfmt 建立格式基线，用模块与接口注释记录行为约束 | 已建立基线 |
| 可复现测试 | Python 按固定上游提交与 SHA-256 准备 EVTX；使用锁文件运行 workspace 单测、文档测试及 CLI 帮助 | Linux 本地通过 |
| 托管验证 | 项目根目录的 .github/workflows/evtx-tools.yml 在 push、PR 或手动触发时运行 Linux 和 Windows 矩阵 | 待首次托管运行 |
| 下次版本发布 | 维护者确认 MIT 版权署名并补齐 LICENSE 正文，复核规则、历史文档及第三方材料来源；从干净检出复验，再打版本标签 | 待维护者确认 |

项目仓库为 [kitsch-9527/evtx-tools](https://github.com/kitsch-9527/evtx-tools)。Cargo 工作区与 GitHub Actions 均以该仓库根目录为起点。公开源码以版本控制中的项目文件为准，排除本地日志、消息库、输出数据库和工作副本。样本按需从上游下载，构建产物与发布包均无需包含样本。

## 质量门槛

格式检查、Clippy 错误、样本摘要不符、测试失败或 CLI 启动失败均会使 CI 失败。CI 固定 Rust 1.92.0，并以 `-D warnings` 检查所有目标。性能探针和依赖外部消息库的对照测试应在准备相应数据的环境单独运行。
