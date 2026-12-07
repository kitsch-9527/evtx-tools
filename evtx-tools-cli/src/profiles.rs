//! Built-in scenario rules shipped with the CLI.

/// Built-in profile YAML definitions, embedded at compile time.
///
/// Each entry is `(profile_name, yaml_content)`. The path is relative to
/// this source file, resolving to `<crate-root>/rules/<name>.yaml`.
pub(crate) const BUILTIN_PROFILES: &[(&str, &str)] = &[
    ("security", include_str!("../rules/security.yaml")),
    ("persistence", include_str!("../rules/persistence.yaml")),
    ("system", include_str!("../rules/system.yaml")),
    ("remote", include_str!("../rules/remote.yaml")),
    ("process", include_str!("../rules/process.yaml")),
    ("powershell", include_str!("../rules/powershell.yaml")),
    ("mssql", include_str!("../rules/mssql.yaml")),
    ("web", include_str!("../rules/web.yaml")),
];
