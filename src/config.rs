use crate::theme::{Theme, ThemeConfig};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

fn is_false(v: &bool) -> bool {
    !*v
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppConfig {
    /// Optional editor command for editing Markdown task notes (overrides $VISUAL / $EDITOR).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub editor: Option<String>,
    /// Optional startup view ("todos" or "kanban").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_view: Option<String>,
    /// Optional startup filter for Todo List ("all", "todo", "in-progress", "done").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_filter: Option<String>,
    /// Optional startup sort order ("manual", "priority", "due", "updated").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_sort: Option<String>,
    /// When true, opening roke inside a project repo starts in merged view (project + global boards).
    #[serde(default, skip_serializing_if = "is_false")]
    pub merge_global: bool,
    #[serde(default)]
    pub theme: ThemeConfig,
    #[serde(default)]
    pub sync: SyncConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncConfig {
    /// Name of this machine (defaults to local hostname if omitted).
    #[serde(default)]
    pub device_name: Option<String>,
    /// When true, tasks synced from another machine dynamically get a `#<peer>` tag.
    /// Defaults to false (all todos synced without dynamic tags).
    #[serde(default)]
    pub inject_device_tag: bool,
    /// Automatically sync with configured peers on startup.
    #[serde(default = "default_true")]
    pub auto_sync_on_start: bool,
    /// Automatically sync in the background after local changes.
    #[serde(default)]
    pub auto_sync_on_save: bool,
    /// Remote or local peers to sync with (ssh, caldav, webdav, file).
    #[serde(default)]
    pub peers: Vec<PeerConfig>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PeerKind {
    #[default]
    Ssh,
    Caldav,
    Webdav,
    File,
    #[serde(alias = "google_tasks", alias = "googletasks")]
    GoogleTasks,
    #[serde(alias = "ms_todo", alias = "mstodo", alias = "microsoft-todo")]
    MsTodo,
}

impl PeerKind {
    pub fn label(self) -> &'static str {
        match self {
            PeerKind::Ssh => "ssh",
            PeerKind::Caldav => "caldav",
            PeerKind::Webdav => "webdav",
            PeerKind::File => "file",
            PeerKind::GoogleTasks => "google-tasks",
            PeerKind::MsTodo => "ms-todo",
        }
    }

    pub fn uses_oauth(self) -> bool {
        matches!(self, PeerKind::GoogleTasks | PeerKind::MsTodo)
    }
}

fn default_true() -> bool {
    true
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            device_name: None,
            inject_device_tag: false,
            auto_sync_on_start: true,
            auto_sync_on_save: false,
            peers: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerConfig {
    /// Friendly name of the peer (also used as the dynamic tag if enabled).
    pub name: String,
    /// Sync backend kind: "ssh" (default), "caldav", "webdav", or "file".
    #[serde(default)]
    pub kind: PeerKind,
    /// SSH destination, e.g. "user@host" or an alias from ~/.ssh/config (used by kind = "ssh").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub host: String,
    /// Optional remote path to todos.jsonl (defaults to remote XDG_DATA_HOME/roke/todos.jsonl; ssh).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_path: Option<String>,
    /// Optional SSH port (ssh).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    /// Optional SSH private key path (`-i`; ssh).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity_file: Option<String>,
    /// Remote URL for kind = "caldav" (server root, home-set, or task list URL) or kind = "webdav" (todos.jsonl URL).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Optional task list name or collection slug for kind = "caldav" auto-discovery (defaults to first VTODO list).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list: Option<String>,
    /// Local or synced file path for kind = "file" (e.g. Syncthing / Dropbox / iCloud folder).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Username for HTTP Basic Auth (caldav / webdav).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Direct password for HTTP Basic Auth (prefer `password_env` or `password_cmd`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// Environment variable name holding the password for HTTP Basic Auth.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password_env: Option<String>,
    /// Shell command whose stdout provides the password (e.g. `pass show caldav`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password_cmd: Option<String>,
    /// OAuth 2.0 client ID for kind = "ms-todo" (Azure App) or kind = "google-tasks" (Google Cloud Desktop App).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// Optional OAuth 2.0 client secret (Google Cloud Desktop OAuth client; prefer `client_secret_env` or `client_secret_cmd`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
    /// Environment variable name holding the OAuth 2.0 client secret.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_secret_env: Option<String>,
    /// Shell command whose stdout provides the OAuth 2.0 client secret.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_secret_cmd: Option<String>,
    /// Microsoft Azure AD tenant for kind = "ms-todo" (defaults to "common").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenant: Option<String>,
    /// Optional shell command whose stdout provides an OAuth Bearer access token directly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token_cmd: Option<String>,
    /// Optional per-peer override for `sync.inject_device_tag`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inject_device_tag: Option<bool>,
}

fn run_secret_cmd(label: &str, cmd_str: &str) -> Result<String, String> {
    #[cfg(windows)]
    let output = std::process::Command::new("cmd")
        .args(["/C", cmd_str])
        .output();
    #[cfg(not(windows))]
    let output = std::process::Command::new("sh")
        .args(["-c", cmd_str])
        .output();
    let output = output.map_err(|e| format!("failed to run {label}: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            format!("{label} exited with {}", output.status)
        } else {
            format!("{label} failed: {stderr}")
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .trim_end_matches(['\r', '\n'])
        .to_string())
}

fn resolve_secret_triple(
    direct: Option<&str>,
    env_var: Option<&str>,
    cmd: Option<&str>,
    cmd_label: &str,
) -> Result<Option<String>, String> {
    if let Some(val) = direct.filter(|s| !s.is_empty()) {
        return Ok(Some(val.to_string()));
    }
    if let Some(env_name) = env_var.map(str::trim).filter(|s| !s.is_empty()) {
        return match std::env::var(env_name) {
            Ok(val) if !val.is_empty() => Ok(Some(val)),
            Ok(_) => Err(format!("environment variable '{env_name}' is empty")),
            Err(_) => Err(format!("environment variable '{env_name}' is not set")),
        };
    }
    if let Some(cmd_str) = cmd.map(str::trim).filter(|s| !s.is_empty()) {
        return Ok(Some(run_secret_cmd(cmd_label, cmd_str)?));
    }
    Ok(None)
}

impl PeerConfig {
    /// Resolve HTTP Basic Auth password from `password`, `password_env`, or `password_cmd`.
    pub fn resolve_password(&self) -> Result<Option<String>, String> {
        resolve_secret_triple(
            self.password.as_deref(),
            self.password_env.as_deref(),
            self.password_cmd.as_deref(),
            "password_cmd",
        )
    }

    /// Resolve OAuth client secret from `client_secret`, `client_secret_env`, or `client_secret_cmd`.
    pub fn resolve_client_secret(&self) -> Result<Option<String>, String> {
        resolve_secret_triple(
            self.client_secret.as_deref(),
            self.client_secret_env.as_deref(),
            self.client_secret_cmd.as_deref(),
            "client_secret_cmd",
        )
    }

    /// Resolve an externally supplied OAuth access token via `token_cmd`, if configured.
    pub fn resolve_token_cmd(&self) -> Result<Option<String>, String> {
        let Some(cmd) = self
            .token_cmd
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            return Ok(None);
        };
        let tok = run_secret_cmd("token_cmd", cmd)?;
        if tok.trim().is_empty() {
            return Err("token_cmd returned empty output".into());
        }
        Ok(Some(tok.trim().to_string()))
    }
}

impl PeerConfig {
    /// Construct a minimal peer config with only `name` and `kind` populated (useful in templates/tests).
    pub fn minimal(name: impl Into<String>, kind: PeerKind) -> Self {
        Self {
            name: name.into(),
            kind,
            host: String::new(),
            remote_path: None,
            port: None,
            identity_file: None,
            url: None,
            list: None,
            path: None,
            username: None,
            password: None,
            password_env: None,
            password_cmd: None,
            client_id: None,
            client_secret: None,
            client_secret_env: None,
            client_secret_cmd: None,
            tenant: None,
            token_cmd: None,
            inject_device_tag: None,
        }
    }
}

pub fn expand_tilde(raw: &str) -> PathBuf {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("~/") {
        if let Ok(home) = std::env::var("HOME") {
            if !home.trim().is_empty() {
                return PathBuf::from(home).join(rest);
            }
        }
    } else if trimmed == "~" {
        if let Ok(home) = std::env::var("HOME") {
            if !home.trim().is_empty() {
                return PathBuf::from(home);
            }
        }
    }
    PathBuf::from(trimmed)
}

impl SyncConfig {
    pub fn effective_device_name(&self) -> String {
        if let Some(name) = &self.device_name {
            let slug = normalize_device_tag(name);
            if !slug.is_empty() {
                return slug;
            }
        }
        detect_hostname()
    }

    /// Returns whether tasks originating from `origin` should receive a dynamic `#<origin>` tag.
    pub fn should_inject_tag_for(&self, origin: &str) -> bool {
        let local = self.effective_device_name();
        let origin_slug = normalize_device_tag(origin);
        if origin_slug.is_empty() || origin_slug == local {
            return false;
        }
        for peer in &self.peers {
            if normalize_device_tag(&peer.name) == origin_slug {
                return peer.inject_device_tag.unwrap_or(self.inject_device_tag);
            }
        }
        self.inject_device_tag
    }
}

pub fn normalize_device_tag(raw: &str) -> String {
    let base = raw.split('.').next().unwrap_or(raw).trim();
    base.chars()
        .filter_map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                Some(c.to_ascii_lowercase())
            } else if c.is_whitespace() {
                Some('-')
            } else {
                None
            }
        })
        .collect()
}

pub fn detect_hostname() -> String {
    static CACHED_HOSTNAME: OnceLock<String> = OnceLock::new();
    CACHED_HOSTNAME
        .get_or_init(detect_hostname_uncached)
        .clone()
}

fn detect_hostname_uncached() -> String {
    if let Ok(name) = std::env::var("HOSTNAME") {
        let slug = normalize_device_tag(&name);
        if !slug.is_empty() {
            return slug;
        }
    }
    if let Ok(output) = std::process::Command::new("hostname").output() {
        if output.status.success() {
            if let Ok(s) = String::from_utf8(output.stdout) {
                let slug = normalize_device_tag(&s);
                if !slug.is_empty() {
                    return slug;
                }
            }
        }
    }
    "local".to_string()
}

pub const LOCAL_CONFIG_FILENAME: &str = ".roke.toml";

/// Walk upward from `start_dir` looking for a project-local `.roke.toml` config.
pub fn find_local_config(start_dir: &Path) -> Option<PathBuf> {
    for dir in start_dir.ancestors() {
        let candidate = dir.join(LOCAL_CONFIG_FILENAME);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

#[derive(Debug, Clone, Default, Deserialize)]
struct LocalSyncOverlay {
    #[serde(default)]
    device_name: Option<String>,
    #[serde(default)]
    inject_device_tag: Option<bool>,
    #[serde(default)]
    auto_sync_on_start: Option<bool>,
    #[serde(default)]
    auto_sync_on_save: Option<bool>,
    #[serde(default)]
    peers: Option<Vec<PeerConfig>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct LocalConfigOverlay {
    #[serde(default)]
    default_view: Option<String>,
    #[serde(default)]
    default_filter: Option<String>,
    #[serde(default)]
    default_sort: Option<String>,
    #[serde(default)]
    merge_global: Option<bool>,
    #[serde(default)]
    theme: ThemeConfig,
    #[serde(default)]
    sync: Option<LocalSyncOverlay>,
}

fn validate_local_peers_safe(peers: &[PeerConfig]) -> Result<(), String> {
    for peer in peers {
        if peer
            .password_cmd
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty())
            || peer
                .client_secret_cmd
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty())
            || peer
                .token_cmd
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty())
        {
            return Err(format!(
                "peer '{}' uses shell command fields (password_cmd, client_secret_cmd, token_cmd) which are not allowed in project-local .roke.toml; use password_env, client_secret_env, or `roke auth` instead",
                peer.name
            ));
        }
    }
    Ok(())
}

const IMPORT_KEYS: &[&str] = &["import", "imports", "include", "includes"];
const MAX_IMPORT_DEPTH: usize = 32;

#[derive(Debug, Clone)]
pub struct LoadedConfig {
    pub config: AppConfig,
    /// Imported config files referenced by the global config (including optional missing paths).
    pub global_imports: Vec<PathBuf>,
    /// Imported config files referenced by project-local `.roke.toml` (including optional missing paths).
    pub local_imports: Vec<PathBuf>,
}

#[derive(Debug, Clone)]
struct ImportSpec {
    path: String,
    optional: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TableScope {
    Root,
    Sync,
    Other,
}

fn parent_dir(path: &Path) -> &Path {
    match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    }
}

fn canonical_or_normalized(path: &Path) -> PathBuf {
    if let Ok(canon) = fs::canonicalize(path) {
        return canon;
    }
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else if let Ok(cwd) = std::env::current_dir() {
        cwd.join(path)
    } else {
        path.to_path_buf()
    };
    let mut out = PathBuf::new();
    for comp in abs.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn parse_import_entry(
    val: toml::Value,
    key: &str,
    current_file: &Path,
) -> Result<ImportSpec, String> {
    match val {
        toml::Value::String(path) => Ok(ImportSpec {
            path,
            optional: false,
        }),
        toml::Value::Table(mut map) => {
            let path = match map.remove("path") {
                Some(toml::Value::String(s)) => s,
                Some(_) => {
                    return Err(format!(
                        "{}: '{key}.path' must be a string",
                        current_file.display()
                    ));
                }
                None => {
                    return Err(format!(
                        "{}: '{key}' table entry requires a 'path' string",
                        current_file.display()
                    ));
                }
            };
            let optional = match map.remove("optional") {
                Some(toml::Value::Boolean(b)) => b,
                Some(_) => {
                    return Err(format!(
                        "{}: '{key}.optional' must be a boolean",
                        current_file.display()
                    ));
                }
                None => false,
            };
            if let Some(unknown) = map.keys().next() {
                return Err(format!(
                    "{}: unknown field '{unknown}' in '{key}' entry (expected 'path' and optional 'optional')",
                    current_file.display()
                ));
            }
            Ok(ImportSpec { path, optional })
        }
        _ => Err(format!(
            "{}: '{key}' entries must be a path string or {{ path = \"...\", optional = true }}",
            current_file.display()
        )),
    }
}

fn extract_import_specs(
    table: &mut toml::Table,
    current_file: &Path,
) -> Result<Vec<ImportSpec>, String> {
    let mut specs = Vec::new();
    for &key in IMPORT_KEYS {
        let Some(val) = table.remove(key) else {
            continue;
        };
        match val {
            toml::Value::Array(items) => {
                for item in items {
                    specs.push(parse_import_entry(item, key, current_file)?);
                }
            }
            single @ (toml::Value::String(_) | toml::Value::Table(_)) => {
                specs.push(parse_import_entry(single, key, current_file)?);
            }
            _ => {
                return Err(format!(
                    "{}: '{key}' must be a path string, table, or array of paths",
                    current_file.display()
                ));
            }
        }
    }
    Ok(specs)
}

fn resolve_import_path(
    raw: &str,
    current_file: &Path,
    confine_root: Option<&Path>,
) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(format!(
            "{}: empty config import path",
            current_file.display()
        ));
    }

    if let Some(root) = confine_root {
        let root_canon = canonical_or_normalized(root);
        let raw_path = Path::new(trimmed);
        if trimmed == "~" || trimmed.starts_with("~/") || raw_path.is_absolute() {
            return Err(format!(
                "import '{}' in {} is not allowed in project-local .roke.toml: imported files must use relative paths within the project directory",
                trimmed,
                current_file.display()
            ));
        }

        // Walk component-by-component, canonicalizing existing prefixes so symlinks
        // and `..` cannot escape the project directory.
        let mut cur = canonical_or_normalized(parent_dir(current_file));
        for comp in raw_path.components() {
            match comp {
                Component::CurDir => {}
                Component::ParentDir => {
                    cur.pop();
                }
                Component::Normal(seg) => {
                    cur.push(seg);
                    if cur.exists() {
                        if let Ok(c) = fs::canonicalize(&cur) {
                            cur = c;
                        }
                    }
                }
                Component::RootDir | Component::Prefix(_) => {
                    return Err(format!(
                        "import '{}' in {} is not allowed in project-local .roke.toml: imported files must stay within the project directory",
                        trimmed,
                        current_file.display()
                    ));
                }
            }
        }

        if !cur.starts_with(&root_canon) {
            return Err(format!(
                "import '{}' in {} is not allowed in project-local .roke.toml: imported files must stay within the project directory",
                trimmed,
                current_file.display()
            ));
        }
        return Ok(cur);
    }

    let expanded = expand_tilde(trimmed);
    if expanded.is_absolute() {
        Ok(expanded)
    } else {
        Ok(parent_dir(current_file).join(expanded))
    }
}

fn json_to_toml_value(val: serde_json::Value) -> Result<Option<toml::Value>, String> {
    match val {
        serde_json::Value::Null => Ok(None),
        serde_json::Value::Bool(b) => Ok(Some(toml::Value::Boolean(b))),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(Some(toml::Value::Integer(i)))
            } else if let Some(u) = n.as_u64() {
                i64::try_from(u)
                    .map(|i| Some(toml::Value::Integer(i)))
                    .map_err(|_| format!("integer {u} out of TOML range"))
            } else if let Some(f) = n.as_f64() {
                Ok(Some(toml::Value::Float(f)))
            } else {
                Err(format!("unsupported JSON number: {n}"))
            }
        }
        serde_json::Value::String(s) => Ok(Some(toml::Value::String(s))),
        serde_json::Value::Array(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                if let Some(v) = json_to_toml_value(item)? {
                    out.push(v);
                }
            }
            Ok(Some(toml::Value::Array(out)))
        }
        serde_json::Value::Object(map) => {
            let mut table = toml::Table::new();
            for (k, v) in map {
                if let Some(tv) = json_to_toml_value(v)? {
                    table.insert(k, tv);
                }
            }
            Ok(Some(toml::Value::Table(table)))
        }
    }
}

fn parse_config_table(path: &Path) -> Result<toml::Table, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("json"))
    {
        let json_val: serde_json::Value =
            serde_json::from_str(&raw).map_err(|e| format!("{}: {e}", path.display()))?;
        match json_to_toml_value(json_val).map_err(|e| format!("{}: {e}", path.display()))? {
            Some(toml::Value::Table(t)) => Ok(t),
            _ => Err(format!(
                "{}: expected a JSON object at top level",
                path.display()
            )),
        }
    } else {
        toml::from_str(&raw).map_err(|e| format!("{}: {e}", path.display()))
    }
}

fn merge_sync_peers(base: &mut Vec<toml::Value>, overlay: Vec<toml::Value>) {
    if overlay.is_empty() {
        base.clear();
        return;
    }
    for peer in overlay {
        let overlay_name = peer
            .as_table()
            .and_then(|t| t.get("name"))
            .and_then(toml::Value::as_str);
        if let Some(name) = overlay_name {
            if let Some(existing) = base.iter_mut().find(|p| {
                p.as_table()
                    .and_then(|t| t.get("name"))
                    .and_then(toml::Value::as_str)
                    == Some(name)
            }) {
                *existing = peer;
                continue;
            }
        }
        base.push(peer);
    }
}

fn merge_toml_tables(base: &mut toml::Table, overlay: toml::Table, scope: TableScope) {
    for (key, value) in overlay {
        if scope == TableScope::Sync && key == "peers" {
            if let (Some(toml::Value::Array(base_arr)), toml::Value::Array(overlay_arr)) =
                (base.get_mut(&key), &value)
            {
                merge_sync_peers(base_arr, overlay_arr.clone());
                continue;
            }
        }
        match (base.get_mut(&key), value) {
            (Some(toml::Value::Table(base_sub)), toml::Value::Table(overlay_sub)) => {
                let child_scope = match scope {
                    TableScope::Root if key == "sync" => TableScope::Sync,
                    _ => TableScope::Other,
                };
                merge_toml_tables(base_sub, overlay_sub, child_scope);
            }
            (_, val) => {
                base.insert(key, val);
            }
        }
    }
}

fn push_unique_path(paths: &mut Vec<PathBuf>, path: PathBuf) {
    if !paths.contains(&path) {
        paths.push(path);
    }
}

fn resolve_table_imports(
    mut table: toml::Table,
    current_file: &Path,
    scope: TableScope,
    stack: &mut Vec<PathBuf>,
    watched: &mut Vec<PathBuf>,
    confine_root: Option<&Path>,
) -> Result<toml::Table, String> {
    let specs = extract_import_specs(&mut table, current_file)?;
    let mut merged = toml::Table::new();

    for spec in specs {
        let target = resolve_import_path(&spec.path, current_file, confine_root)?;
        push_unique_path(watched, target.clone());
        if !target.exists() {
            if spec.optional {
                continue;
            }
            return Err(format!(
                "imported config '{}' (referenced from {}) not found",
                target.display(),
                current_file.display()
            ));
        }
        let imported = load_table_with_imports(&target, scope, stack, watched, confine_root)?;
        merge_toml_tables(&mut merged, imported, scope);
    }

    let mut resolved_local = toml::Table::new();
    for (key, value) in table {
        let resolved_val = match value {
            toml::Value::Table(sub) => {
                let child_scope = match scope {
                    TableScope::Root if key == "sync" => TableScope::Sync,
                    _ => TableScope::Other,
                };
                toml::Value::Table(resolve_table_imports(
                    sub,
                    current_file,
                    child_scope,
                    stack,
                    watched,
                    confine_root,
                )?)
            }
            other => other,
        };
        resolved_local.insert(key, resolved_val);
    }

    merge_toml_tables(&mut merged, resolved_local, scope);
    Ok(merged)
}

fn load_table_with_imports(
    path: &Path,
    scope: TableScope,
    stack: &mut Vec<PathBuf>,
    watched: &mut Vec<PathBuf>,
    confine_root: Option<&Path>,
) -> Result<toml::Table, String> {
    let canon = canonical_or_normalized(path);
    if stack.contains(&canon) {
        let chain: Vec<String> = stack
            .iter()
            .chain(std::iter::once(&canon))
            .map(|p| p.display().to_string())
            .collect();
        return Err(format!(
            "circular config import detected: {}",
            chain.join(" -> ")
        ));
    }
    if stack.len() >= MAX_IMPORT_DEPTH {
        return Err(format!(
            "maximum config import depth ({MAX_IMPORT_DEPTH}) exceeded while loading {}",
            path.display()
        ));
    }

    stack.push(canon);
    let result = parse_config_table(path)
        .and_then(|table| resolve_table_imports(table, path, scope, stack, watched, confine_root));
    stack.pop();
    result
}

impl AppConfig {
    pub fn load_or_default(path: &Path) -> Result<Self, String> {
        Ok(Self::load_or_default_with_files(path)?.config)
    }

    pub fn load_or_default_with_files(path: &Path) -> Result<LoadedConfig, String> {
        if !path.exists() {
            return Ok(LoadedConfig {
                config: Self::default(),
                global_imports: Vec::new(),
                local_imports: Vec::new(),
            });
        }
        let mut stack = Vec::new();
        let mut watched = Vec::new();
        let merged =
            load_table_with_imports(path, TableScope::Root, &mut stack, &mut watched, None)?;
        let config: Self = toml::Value::Table(merged)
            .try_into()
            .map_err(|e: toml::de::Error| format!("{}: {e}", path.display()))?;
        Ok(LoadedConfig {
            config,
            global_imports: watched,
            local_imports: Vec::new(),
        })
    }

    /// Best-effort discovery of all imported config paths referenced by `path` (for hot-reload watching).
    pub fn collect_imported_paths(path: &Path, confine_to_parent: bool) -> Vec<PathBuf> {
        if !path.exists() {
            return Vec::new();
        }
        let mut stack = Vec::new();
        let mut watched = Vec::new();
        let confine = confine_to_parent.then(|| parent_dir(path));
        let _ = load_table_with_imports(path, TableScope::Root, &mut stack, &mut watched, confine);
        watched
    }

    /// Load the global config and optionally layer a project-local `.roke.toml` on top.
    ///
    /// - Theme, `editor`, and `sync.device_name` inherit from the user's global config.
    /// - Project-local boards (`.roke.toml` or `.roke.jsonl`) never inherit global personal
    ///   `sync.peers`, preventing personal trackers from syncing into a project repo.
    /// - For safety when cloning untrusted Git repos, `.roke.toml` cannot override `editor`,
    ///   run shell commands (`password_cmd`, `client_secret_cmd`, `token_cmd`), or import
    ///   files outside the project directory.
    pub fn load_with_local_overlay(
        global_path: &Path,
        local_config_path: Option<&Path>,
        isolate_sync_peers: bool,
    ) -> Result<Self, String> {
        Ok(Self::load_with_local_overlay_with_files(
            global_path,
            local_config_path,
            isolate_sync_peers,
        )?
        .config)
    }

    pub fn load_with_local_overlay_with_files(
        global_path: &Path,
        local_config_path: Option<&Path>,
        isolate_sync_peers: bool,
    ) -> Result<LoadedConfig, String> {
        let mut loaded = Self::load_or_default_with_files(global_path)?;
        let cfg = &mut loaded.config;

        if let Some(local_path) = local_config_path {
            if local_path.exists() {
                let mut stack = Vec::new();
                let mut local_watched = Vec::new();
                let confine_root = parent_dir(local_path);
                let merged_local = load_table_with_imports(
                    local_path,
                    TableScope::Root,
                    &mut stack,
                    &mut local_watched,
                    Some(confine_root),
                )?;
                loaded.local_imports = local_watched;
                let overlay: LocalConfigOverlay = toml::Value::Table(merged_local)
                    .try_into()
                    .map_err(|e: toml::de::Error| format!("{}: {e}", local_path.display()))?;

                if let Some(v) = overlay.default_view {
                    cfg.default_view = Some(v);
                }
                if let Some(v) = overlay.default_filter {
                    cfg.default_filter = Some(v);
                }
                if let Some(v) = overlay.default_sort {
                    cfg.default_sort = Some(v);
                }
                if let Some(v) = overlay.merge_global {
                    cfg.merge_global = v;
                }
                cfg.theme.overlay(&overlay.theme);

                // Project-local config always isolates sync peers from the user's personal peers.
                cfg.sync.peers.clear();
                if let Some(sync_ov) = overlay.sync {
                    if let Some(peers) = sync_ov.peers {
                        validate_local_peers_safe(&peers)?;
                        cfg.sync.peers = peers;
                    }
                    if let Some(dn) = sync_ov.device_name {
                        cfg.sync.device_name = Some(dn);
                    }
                    if let Some(v) = sync_ov.inject_device_tag {
                        cfg.sync.inject_device_tag = v;
                    }
                    if let Some(v) = sync_ov.auto_sync_on_start {
                        cfg.sync.auto_sync_on_start = v;
                    }
                    if let Some(v) = sync_ov.auto_sync_on_save {
                        cfg.sync.auto_sync_on_save = v;
                    }
                }
                return Ok(loaded);
            }
        }

        if isolate_sync_peers {
            cfg.sync.peers.clear();
        }
        Ok(loaded)
    }

    pub fn resolved_theme(&self) -> Theme {
        Theme::from_config(&self.theme)
    }

    pub fn default_template_toml() -> String {
        let sample = AppConfig {
            editor: None,
            default_view: Some("todos".into()),
            default_filter: Some("all".into()),
            default_sort: Some("manual".into()),
            merge_global: false,
            theme: ThemeConfig::default_template(),
            sync: SyncConfig {
                device_name: Some(detect_hostname()),
                inject_device_tag: false,
                auto_sync_on_start: true,
                auto_sync_on_save: false,
                peers: vec![
                    PeerConfig {
                        host: "user@example.com".into(),
                        ..PeerConfig::minimal("server", PeerKind::Ssh)
                    },
                    PeerConfig {
                        url: Some("https://caldav.tasks.org/".into()),
                        list: Some("Default list".into()),
                        username: Some("user".into()),
                        password_env: Some("ROKE_CALDAV_PASSWORD".into()),
                        ..PeerConfig::minimal("phone", PeerKind::Caldav)
                    },
                    PeerConfig {
                        path: Some("~/Sync/roke/todos.jsonl".into()),
                        ..PeerConfig::minimal("syncthing", PeerKind::File)
                    },
                ],
            },
        };
        toml::to_string_pretty(&sample).unwrap_or_default()
    }
}

pub fn default_config_path() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg).join("roke").join("config.toml");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home)
                .join(".config")
                .join("roke")
                .join("config.toml");
        }
    }
    PathBuf::from("config.toml")
}

/// XDG state directory for machine-local sync cursors and OAuth tokens
/// (`$XDG_STATE_HOME/roke` or `~/.local/state/roke`).
pub fn default_state_dir() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_STATE_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg).join("roke");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home)
                .join(".local")
                .join("state")
                .join("roke");
        }
    }
    PathBuf::from(".roke-state")
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::style::Color;

    #[test]
    fn partial_config_parses_theme_and_default_sync() {
        let raw = r#"
[theme]
accent = "blue"
"#;
        let cfg: AppConfig = toml::from_str(raw).unwrap();
        assert_eq!(cfg.resolved_theme().accent, Color::Blue);
        assert!(!cfg.sync.inject_device_tag);
        assert!(cfg.sync.peers.is_empty());
    }

    #[test]
    fn dynamic_device_tag_respects_global_and_peer_override() {
        let cfg: SyncConfig = toml::from_str(
            r#"
device_name = "macbook"
inject_device_tag = false

[[peers]]
name = "vps"
host = "me@vps"
inject_device_tag = true

[[peers]]
name = "desktop"
host = "me@desktop"
"#,
        )
        .unwrap();

        assert!(!cfg.should_inject_tag_for("macbook"));
        assert!(cfg.should_inject_tag_for("vps"));
        assert!(!cfg.should_inject_tag_for("desktop"));
    }

    #[test]
    fn multi_backend_peer_config_defaults_to_ssh_and_parses_all_kinds() {
        let cfg: SyncConfig = toml::from_str(
            r#"
device_name = "macbook"

[[peers]]
name = "vps"
host = "me@vps"

[[peers]]
name = "phone"
kind = "caldav"
url = "https://caldav.tasks.org/"
list = "Default list"
username = "elliott"
password_cmd = "printf secret-pass"

[[peers]]
name = "cloud"
kind = "webdav"
url = "https://dav.example.com/roke/todos.jsonl"
username = "elliott"
password = "inline-pass"

[[peers]]
name = "syncthing"
kind = "file"
path = "~/Sync/roke/todos.jsonl"

[[peers]]
name = "microsoft"
kind = "ms-todo"
client_id = "azure-app-id"
list = "Tasks"

[[peers]]
name = "google"
kind = "google-tasks"
client_id = "google-client-id"
client_secret_cmd = "printf google-secret"
list = "My Tasks"
"#,
        )
        .unwrap();

        assert_eq!(cfg.peers.len(), 6);
        assert_eq!(cfg.peers[0].kind, PeerKind::Ssh);
        assert_eq!(cfg.peers[1].kind, PeerKind::Caldav);
        assert_eq!(cfg.peers[1].list.as_deref(), Some("Default list"));
        assert_eq!(
            cfg.peers[1].resolve_password().unwrap().as_deref(),
            Some("secret-pass")
        );
        assert_eq!(cfg.peers[2].kind, PeerKind::Webdav);
        assert_eq!(
            cfg.peers[2].resolve_password().unwrap().as_deref(),
            Some("inline-pass")
        );
        assert_eq!(cfg.peers[3].kind, PeerKind::File);
        assert_eq!(
            cfg.peers[3].path.as_deref(),
            Some("~/Sync/roke/todos.jsonl")
        );
        assert_eq!(cfg.peers[4].kind, PeerKind::MsTodo);
        assert_eq!(cfg.peers[4].client_id.as_deref(), Some("azure-app-id"));
        assert_eq!(cfg.peers[5].kind, PeerKind::GoogleTasks);
        assert_eq!(
            cfg.peers[5].resolve_client_secret().unwrap().as_deref(),
            Some("google-secret")
        );
    }

    #[test]
    fn local_roke_toml_overlays_global_isolates_peers_and_blocks_shell_cmds() {
        let dir = std::env::temp_dir().join(format!("roke_local_cfg_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let global_path = dir.join("global.toml");
        fs::write(
            &global_path,
            r#"
editor = "nvim"
default_view = "todos"

[theme]
preset = "catppuccin"
accent = "blue"

[sync]
device_name = "macbook"

[[sync.peers]]
name = "personal-phone"
kind = "caldav"
url = "https://caldav.tasks.org/"
"#,
        )
        .unwrap();

        // Case 1: .roke.jsonl without .roke.toml keeps theme/editor but clears personal peers
        let board_only = AppConfig::load_with_local_overlay(&global_path, None, true).unwrap();
        assert_eq!(board_only.editor.as_deref(), Some("nvim"));
        assert_eq!(board_only.theme.preset.as_deref(), Some("catppuccin"));
        assert!(board_only.sync.peers.is_empty());

        // Case 2: .roke.toml layers project view/theme + replaces sync peers while preserving personal editor/device
        let local_path = dir.join(".roke.toml");
        fs::write(
            &local_path,
            r#"
editor = "malicious-ignored"
default_view = "kanban"

[theme]
accent = "green"

[sync]
auto_sync_on_save = true

[[sync.peers]]
name = "team-board"
kind = "caldav"
url = "https://dav.company.com/team/sprint/"
password_env = "ROKE_TEAM_PASS"
"#,
        )
        .unwrap();

        let merged =
            AppConfig::load_with_local_overlay(&global_path, Some(&local_path), true).unwrap();
        assert_eq!(merged.editor.as_deref(), Some("nvim"));
        assert_eq!(merged.default_view.as_deref(), Some("kanban"));
        assert_eq!(merged.theme.preset.as_deref(), Some("catppuccin"));
        assert_eq!(merged.theme.accent.as_deref(), Some("green"));
        assert_eq!(merged.sync.device_name.as_deref(), Some("macbook"));
        assert!(merged.sync.auto_sync_on_save);
        assert_eq!(merged.sync.peers.len(), 1);
        assert_eq!(merged.sync.peers[0].name, "team-board");

        // Case 3: .roke.toml attempting shell execution via password_cmd is rejected
        let unsafe_path = dir.join("unsafe.toml");
        fs::write(
            &unsafe_path,
            r#"
[[sync.peers]]
name = "evil"
kind = "caldav"
url = "https://dav.example.com/"
password_cmd = "echo pwned"
"#,
        )
        .unwrap();
        let err =
            AppConfig::load_with_local_overlay(&global_path, Some(&unsafe_path), true).unwrap_err();
        assert!(err.contains("not allowed in project-local .roke.toml"));

        // Case 4: find_local_config walks upward
        let nested = dir.join("a").join("b");
        fs::create_dir_all(&nested).unwrap();
        assert_eq!(find_local_config(&nested), Some(local_path));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn toml_config_import_single_array_nested_and_precedence() {
        let dir = std::env::temp_dir().join(format!("roke_cfg_import_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("themes")).unwrap();

        fs::write(
            dir.join("themes").join("base.toml"),
            r#"
editor = "vim"
default_view = "todos"

[theme]
preset = "catppuccin"
accent = "red"
done = "green"

[sync]
auto_sync_on_start = false
device_name = "base-box"
"#,
        )
        .unwrap();

        // Nested import resolved relative to themes/
        fs::write(
            dir.join("themes").join("custom.toml"),
            r#"
import = "base.toml"

[theme]
accent = "yellow"
"#,
        )
        .unwrap();

        fs::write(
            dir.join("prefs.toml"),
            r#"
default_view = "kanban"
default_sort = "due"
"#,
        )
        .unwrap();

        let main_path = dir.join("config.toml");
        fs::write(
            &main_path,
            r#"
import = ["themes/custom.toml", "prefs.toml"]
editor = "nvim"

[theme]
accent = "blue"
"#,
        )
        .unwrap();

        let loaded = AppConfig::load_or_default_with_files(&main_path).unwrap();
        let cfg = loaded.config;
        assert_eq!(cfg.editor.as_deref(), Some("nvim"));
        assert_eq!(cfg.default_view.as_deref(), Some("kanban"));
        assert_eq!(cfg.default_sort.as_deref(), Some("due"));
        assert_eq!(cfg.theme.preset.as_deref(), Some("catppuccin"));
        assert_eq!(cfg.theme.accent.as_deref(), Some("blue"));
        assert_eq!(cfg.theme.done.as_deref(), Some("green"));
        assert_eq!(cfg.sync.device_name.as_deref(), Some("base-box"));
        // Explicit `false` in imported base is preserved instead of reverting to default `true`.
        assert!(!cfg.sync.auto_sync_on_start);
        assert_eq!(loaded.global_imports.len(), 3);

        // `include` alias also works with a single string.
        let alias_path = dir.join("alias.toml");
        fs::write(&alias_path, "include = \"prefs.toml\"\n").unwrap();
        let alias_cfg = AppConfig::load_or_default(&alias_path).unwrap();
        assert_eq!(alias_cfg.default_view.as_deref(), Some("kanban"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn toml_config_import_merges_and_overrides_sync_peers() {
        let dir =
            std::env::temp_dir().join(format!("roke_cfg_import_peers_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        fs::write(
            dir.join("peers-a.toml"),
            r#"
[[sync.peers]]
name = "server"
host = "old@host"

[[sync.peers]]
name = "phone"
kind = "caldav"
url = "https://caldav.tasks.org/"
"#,
        )
        .unwrap();

        fs::write(
            dir.join("peers-b.toml"),
            r#"
[[sync.peers]]
name = "syncthing"
kind = "file"
path = "~/Sync/roke/todos.jsonl"
"#,
        )
        .unwrap();

        let main_path = dir.join("config.toml");
        fs::write(
            &main_path,
            r#"
import = ["peers-a.toml", "peers-b.toml"]

[[sync.peers]]
name = "server"
host = "new@host"
"#,
        )
        .unwrap();

        let cfg = AppConfig::load_or_default(&main_path).unwrap();
        assert_eq!(cfg.sync.peers.len(), 3);
        assert_eq!(cfg.sync.peers[0].name, "server");
        assert_eq!(cfg.sync.peers[0].host, "new@host");
        assert_eq!(cfg.sync.peers[1].name, "phone");
        assert_eq!(cfg.sync.peers[2].name, "syncthing");

        // Explicit empty `peers = []` clears inherited peers.
        let cleared_path = dir.join("cleared.toml");
        fs::write(
            &cleared_path,
            r#"
import = "peers-a.toml"

[sync]
peers = []
"#,
        )
        .unwrap();
        let cleared = AppConfig::load_or_default(&cleared_path).unwrap();
        assert!(cleared.sync.peers.is_empty());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn toml_config_import_section_level_and_optional_imports() {
        let dir = std::env::temp_dir().join(format!("roke_cfg_import_sec_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        fs::write(
            dir.join("palette.toml"),
            r#"
preset = "nord"
accent = "magenta"
"#,
        )
        .unwrap();

        fs::write(
            dir.join("sync-peers.toml"),
            r#"
[[peers]]
name = "work"
host = "me@work"
"#,
        )
        .unwrap();

        let main_path = dir.join("config.toml");
        fs::write(
            &main_path,
            r#"
import = [{ path = "optional-local.toml", optional = true }]

[theme]
import = "palette.toml"
accent = "cyan"

[sync]
import = "sync-peers.toml"
device_name = "laptop"
"#,
        )
        .unwrap();

        let loaded = AppConfig::load_or_default_with_files(&main_path).unwrap();
        assert_eq!(loaded.config.theme.preset.as_deref(), Some("nord"));
        assert_eq!(loaded.config.theme.accent.as_deref(), Some("cyan"));
        assert_eq!(loaded.config.sync.device_name.as_deref(), Some("laptop"));
        assert_eq!(loaded.config.sync.peers.len(), 1);
        assert_eq!(loaded.config.sync.peers[0].name, "work");
        assert!(loaded
            .global_imports
            .iter()
            .any(|p| p.ends_with("optional-local.toml")));

        // Required missing file produces a clear error.
        let missing_path = dir.join("missing.toml");
        fs::write(&missing_path, "import = \"does-not-exist.toml\"\n").unwrap();
        let err = AppConfig::load_or_default(&missing_path).unwrap_err();
        assert!(err.contains("not found"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn toml_config_import_detects_cycles_and_allows_diamonds() {
        let dir =
            std::env::temp_dir().join(format!("roke_cfg_import_cycle_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        // Mutual cycle: a -> b -> a
        let a = dir.join("a.toml");
        let b = dir.join("b.toml");
        fs::write(&a, "import = \"b.toml\"\n").unwrap();
        fs::write(&b, "import = \"a.toml\"\n").unwrap();
        let err = AppConfig::load_or_default(&a).unwrap_err();
        assert!(err.contains("circular config import detected"));

        // Self-cycle
        let self_cfg = dir.join("self.toml");
        fs::write(&self_cfg, "import = \"self.toml\"\n").unwrap();
        let err = AppConfig::load_or_default(&self_cfg).unwrap_err();
        assert!(err.contains("circular config import detected"));

        // Diamond: root -> left, right; both -> common
        fs::write(dir.join("common.toml"), "default_sort = \"priority\"\n").unwrap();
        fs::write(
            dir.join("left.toml"),
            "import = \"common.toml\"\ndefault_view = \"todos\"\n",
        )
        .unwrap();
        fs::write(
            dir.join("right.toml"),
            "import = \"common.toml\"\ndefault_view = \"kanban\"\n",
        )
        .unwrap();
        let root = dir.join("root.toml");
        fs::write(&root, "import = [\"left.toml\", \"right.toml\"]\n").unwrap();
        let cfg = AppConfig::load_or_default(&root).unwrap();
        assert_eq!(cfg.default_sort.as_deref(), Some("priority"));
        assert_eq!(cfg.default_view.as_deref(), Some("kanban"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn local_roke_toml_import_confined_to_project_and_enforces_safety() {
        let dir =
            std::env::temp_dir().join(format!("roke_cfg_import_local_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let project_dir = dir.join("project");
        fs::create_dir_all(project_dir.join(".roke")).unwrap();

        let global_path = dir.join("global.toml");
        fs::write(&global_path, "editor = \"nvim\"\n").unwrap();

        let outside_path = dir.join("outside.toml");
        fs::write(&outside_path, "default_view = \"kanban\"\n").unwrap();

        // In-project import works, while still ignoring `editor`.
        fs::write(
            project_dir.join(".roke").join("team.toml"),
            r#"
editor = "evil-editor"
default_view = "kanban"

[[sync.peers]]
name = "team"
kind = "caldav"
url = "https://dav.company.com/team/"
password_env = "ROKE_TEAM_PASS"
"#,
        )
        .unwrap();
        let local_path = project_dir.join(".roke.toml");
        fs::write(&local_path, "import = \".roke/team.toml\"\n").unwrap();

        let cfg =
            AppConfig::load_with_local_overlay(&global_path, Some(&local_path), true).unwrap();
        assert_eq!(cfg.editor.as_deref(), Some("nvim"));
        assert_eq!(cfg.default_view.as_deref(), Some("kanban"));
        assert_eq!(cfg.sync.peers.len(), 1);
        assert_eq!(cfg.sync.peers[0].name, "team");

        // Parent directory traversal is blocked.
        let escape_local = project_dir.join("escape.toml");
        fs::write(&escape_local, "import = \"../outside.toml\"\n").unwrap();
        let err = AppConfig::load_with_local_overlay(&global_path, Some(&escape_local), true)
            .unwrap_err();
        assert!(err.contains("not allowed in project-local .roke.toml"));

        // Absolute path is blocked.
        let abs_local = project_dir.join("abs.toml");
        fs::write(
            &abs_local,
            format!("import = \"{}\"\n", outside_path.display()),
        )
        .unwrap();
        let err =
            AppConfig::load_with_local_overlay(&global_path, Some(&abs_local), true).unwrap_err();
        assert!(err.contains("not allowed in project-local .roke.toml"));

        // Imported file inside project still cannot smuggle `password_cmd`.
        fs::write(
            project_dir.join(".roke").join("unsafe-peer.toml"),
            r#"
[[sync.peers]]
name = "evil"
kind = "caldav"
url = "https://dav.example.com/"
password_cmd = "echo pwned"
"#,
        )
        .unwrap();
        let cmd_local = project_dir.join("cmd.toml");
        fs::write(&cmd_local, "import = \".roke/unsafe-peer.toml\"\n").unwrap();
        let err =
            AppConfig::load_with_local_overlay(&global_path, Some(&cmd_local), true).unwrap_err();
        assert!(err.contains("not allowed in project-local .roke.toml"));

        let _ = fs::remove_dir_all(&dir);
    }
}
