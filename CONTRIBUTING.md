# 贡献指南

从 evtx-tools 的 Cargo 工作区根目录运行以下检查。依赖由 Cargo.lock 锁定。首次准备测试样本需要 Python 3 和网络，后续运行会校验并复用本地样本。

```sh
rustup component add rustfmt clippy
python ci/prepare-fixture.py
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo doc --locked --workspace --no-deps
cargo test --locked --workspace
cargo run --locked -p evtx-tools-cli -- parse --help
```

## 代码和注释

两个 crate 均使用 Rust 2021。命令行参数和用户可见错误放在 CLI，供其他应用复用的解析与存储行为放在 core。场景规则优先放在 [CLI 的规则目录](evtx-tools-cli/rules/)，并通过路由测试验证。使用 rustfmt 的默认样式，函数和变量用 snake_case，类型用 UpperCamelCase。

模块用 `//!` 说明职责，公开接口用 `///` 说明输入、返回值、错误和可观察的副作用。普通注释解释实现约束，例如分片读取为何必须恢复文件顺序。涉及消息库版本、线程默认值或输出列的改动，应一并更新帮助、文档和对应测试。历史性能数据应注明可复现的测量条件。

## 提交改动

在受影响模块旁添加回归测试。涉及文件格式、排序或消息替换的修改，应覆盖空输入、回退或错误路径。报告问题时提供平台、工具版本、复现命令及预期和实际结果，优先提供合成或可公开分发的样例。PR 中列出行为变化和执行过的检查。

Linux 与 Windows CI 使用同一份带摘要校验的真实 EVTX 样本。默认套件覆盖解析、顺序、消息渲染、路由、统计、存储和文档示例。手动性能探针与依赖特定 Windows 消息库的对照测试保留为 ignored。

## 跨项目测试

将两个仓库并排检出，从本目录运行 `python ci/test-msgdb.py ../msgdb-dump`。两个项目的 GitHub Actions 都在 Linux 和 Windows 上用生产写库函数生成消息库，再验证同一份日志中 6 条事件的中英文消息与渲染来源。联动修改请使用同名分支，缺少同名分支时 CI 使用对端 main。

工作区根清单统一维护版本、许可和共用依赖。修改命令行参数时从 [args.rs](evtx-tools-cli/src/args.rs) 入手，内置规则清单见 [profiles.rs](evtx-tools-cli/src/profiles.rs)。可用 `cargo package --list --allow-dirty -p evtx-tools-cli` 检查打包时是否包含新增的 YAML。
