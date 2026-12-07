//! Command-line interface shared by the dispatcher and subcommands.

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "evtx-tools",
    version,
    about = "EVTX event parser and analysis tool"
)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Command,
}

#[derive(Subcommand)]
pub(crate) enum Command {
    /// Parse .evtx file(s) into events.db or events.csv
    Parse(ParseArgs),
    /// Show metadata about a messages.db file
    Info(InfoArgs),
}

#[derive(Clone, Copy, clap::ValueEnum)]
pub(crate) enum OutputFormat {
    Db,
    Csv,
    Both,
}

#[derive(clap::Args)]
pub(crate) struct ParseArgs {
    /// Path to the .evtx file
    pub(crate) input: std::path::PathBuf,
    /// Output file path. With --format both, replace its extension with .db and .csv.
    #[arg(short = 'o', long)]
    pub(crate) output: std::path::PathBuf,
    /// File format for the parsed events.
    #[arg(long, value_enum, default_value = "db")]
    pub(crate) format: OutputFormat,
    /// Directory containing hotech-msg-*.db files for auto-detection
    #[arg(long)]
    pub(crate) msg_dir: Option<std::path::PathBuf>,
    /// Explicit path to a messages.db file
    #[arg(long)]
    pub(crate) msg_db: Option<std::path::PathBuf>,
    /// Include raw XML output (default: false)
    #[arg(long)]
    pub(crate) with_xml: bool,
    /// Number of worker threads (4 = measured sweet spot; 0 = use all cores).
    /// R38 后 12 核上全核池与 rayon 池过订阅反而慢 ~12%，故默认取甜点 4。
    #[arg(long, default_value_t = 4)]
    pub(crate) threads: usize,
    /// Chunk-level parallel parsing (R40; 0 = off, the default serial path).
    /// Splits the file into its native 64 KiB chunks and parses them on N
    /// worker threads, reassembling records in strict file order.
    #[arg(long, default_value_t = 0)]
    pub(crate) shard: usize,
    /// Message language code (e.g. "zh-CN", "en-US"). Falls back to en-US
    /// when the requested language is not available for a given event.
    #[arg(long, default_value = "zh-CN")]
    pub(crate) lang: String,
    /// Built-in analysis profiles to apply (security, persistence, system, remote, process, powershell, mssql, web)
    #[arg(long)]
    pub(crate) profile: Vec<String>,
    /// Directory containing custom rule YAML files
    #[arg(long)]
    pub(crate) rules_dir: Option<std::path::PathBuf>,
    /// Skip statistics table generation
    #[arg(long)]
    pub(crate) no_stats: bool,
    /// R47: defer extended index builds out of the parse critical path —
    /// finalize creates only the viewer-core indexes (record_id/event_time);
    /// call `ensure_events_indexes` later (or re-run without this flag on a
    /// snapshot-semantics output) to build the rest.
    #[arg(long)]
    pub(crate) defer_indexes: bool,
}

#[derive(clap::Args)]
pub(crate) struct InfoArgs {
    /// Path to a messages.db file
    pub(crate) db: std::path::PathBuf,
    /// Optional provider name filter
    #[arg(long)]
    pub(crate) provider: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::{Cli, Command};
    use clap::Parser;

    /// R39：默认 --threads 从 0（全核）改为 4。12 核实测 t0 比 t4 慢 12%
    /// （evtx crate 解压池与 rayon 抽取/渲染池过订阅，perf-report.md §8）。
    /// 经典归类：协同线程池过订阅 → 右移默认池大小到实测甜点。
    #[test]
    fn test_default_threads_is_four() {
        let cli = Cli::parse_from(["evtx-tools", "parse", "-o", "out.csv", "in.evtx"]);
        match cli.command {
            Command::Parse(args) => assert_eq!(args.threads, 4, "默认线程应为实测甜点 4"),
            _ => panic!("expected parse subcommand"),
        }
    }

    /// 显式 --threads 0 仍保留"用全部核心"语义（用户显式覆盖不受默认值影响）。
    #[test]
    fn test_explicit_threads_zero_still_allowed() {
        let cli = Cli::parse_from([
            "evtx-tools",
            "parse",
            "-o",
            "out.csv",
            "--threads",
            "0",
            "in.evtx",
        ]);
        match cli.command {
            Command::Parse(args) => assert_eq!(args.threads, 0),
            _ => panic!("expected parse subcommand"),
        }
    }

    /// R40-C③：--shard N 分片并行开关，默认 0（关闭）=默认路径行为零变化。
    #[test]
    fn test_shard_defaults_to_zero_and_accepts_n() {
        let cli = Cli::parse_from(["evtx-tools", "parse", "-o", "out.csv", "in.evtx"]);
        match cli.command {
            Command::Parse(args) => assert_eq!(args.shard, 0, "默认必须关闭分片"),
            _ => panic!("expected parse subcommand"),
        }
        let cli = Cli::parse_from([
            "evtx-tools",
            "parse",
            "-o",
            "out.csv",
            "--shard",
            "4",
            "in.evtx",
        ]);
        match cli.command {
            Command::Parse(args) => assert_eq!(args.shard, 4),
            _ => panic!("expected parse subcommand"),
        }
    }

    /// R47：--defer-indexes 默认关（行为不变），显式开启走延迟 finalize。
    #[test]
    fn test_defer_indexes_defaults_false_and_accepts_flag() {
        let cli = Cli::parse_from(["evtx-tools", "parse", "-o", "out.db", "in.evtx"]);
        match cli.command {
            Command::Parse(args) => assert!(!args.defer_indexes, "默认必须全量 finalize"),
            _ => panic!("expected parse subcommand"),
        }
        let cli = Cli::parse_from([
            "evtx-tools",
            "parse",
            "-o",
            "out.db",
            "--defer-indexes",
            "in.evtx",
        ]);
        match cli.command {
            Command::Parse(args) => assert!(args.defer_indexes),
            _ => panic!("expected parse subcommand"),
        }
    }
}
