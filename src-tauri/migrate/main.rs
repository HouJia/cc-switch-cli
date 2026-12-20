//! Standalone SQLite transfer tool. No CLI startup, live clients or app services.
use anyhow::{ensure, Context, Result};
use clap::{Parser, ValueEnum};
use rusqlite::{backup::Backup, params, Connection, OpenFlags, TransactionBehavior};
use std::{collections::BTreeSet, env, fs, path::PathBuf};

#[derive(Clone, Copy, ValueEnum)]
enum Direction {
    FromApp,
    ToApp,
}

/// Preview or copy selected records between two existing CC Switch databases.
#[derive(Parser)]
#[command(name = "cc-switch-migrate", version)]
struct Options {
    #[arg(value_enum)]
    /// Omit in a terminal to choose by name and number.
    direction: Option<Direction>,
    #[arg(long)]
    app_db: Option<PathBuf>,
    #[arg(long)]
    cli_db: Option<PathBuf>,
    /// Exact key from preview. Repeat to select several records.
    #[arg(long, conflicts_with = "missing")]
    item: Vec<String>,
    /// All missing records. Never updates existing keys.
    #[arg(long)]
    missing: bool,
    /// Allow updates of explicitly selected keys.
    #[arg(long, requires = "item")]
    overwrite: bool,
    /// Commit the plan after a local backup. Default is read-only preview.
    #[arg(long)]
    apply: bool,
}

struct Table {
    name: &'static str,
    kind: &'static str,
    scoped: bool,
    fields: &'static str,
}

const TABLES: &[Table] = &[
    Table {
        name: "providers",
        kind: "provider",
        scoped: true,
        fields: "name,settings_config,website_url,category,created_at,sort_index,notes,icon,icon_color,cost_multiplier,limit_daily_usd,limit_monthly_usd,provider_type",
    },
    Table {
        name: "prompts",
        kind: "prompt",
        scoped: true,
        fields: "name,content,description,created_at,updated_at",
    },
    Table {
        name: "mcp_servers",
        kind: "mcp",
        scoped: false,
        fields: "name,server_config,description,homepage,docs,tags",
    },
];

fn regular(path: PathBuf) -> Result<PathBuf> {
    let info = fs::symlink_metadata(&path)
        .with_context(|| format!("Initialize {} in its own application first", path.display()))?;
    ensure!(
        info.is_file() && info.len() > 0,
        "Expected a nonempty regular file"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        ensure!(info.nlink() == 1, "Hard-linked database refused");
    }
    Ok(path.canonicalize()?)
}

fn snapshot(path: &std::path::Path) -> Result<()> {
    let file = tempfile::Builder::new()
        .prefix("cc-switch-before-sync-")
        .suffix(".db")
        .tempfile_in(path.parent().context("Missing parent")?)?;
    let input = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let mut out = Connection::open(file.path())?;
    ensure!(
        matches!(
            Backup::new(&input, &mut out)?.step(-1)?,
            rusqlite::backup::StepResult::Done
        ),
        "Database busy, backup incomplete"
    );
    out.execute_batch("PRAGMA journal_mode=DELETE")?;
    ensure!(
        out.query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0))? == "ok",
        "Bad backup"
    );
    drop(out);
    let (_, saved) = file.keep()?;
    println!("Backup: {}", saved.display());
    Ok(())
}

impl Table {
    fn predicate(&self) -> &'static str {
        if self.scoped {
            "id=?1 AND app_type=?2"
        } else {
            "id=?1 AND ?2=''"
        }
    }

    fn copy(&self, db: &Connection, id: &str, app: &str) -> Result<()> {
        let name = self.name;
        let keys = if self.scoped { "id,app_type" } else { "id" };
        let fields = self.fields;
        let extra = if name == "prompts" {
            (",enabled", ",0")
        } else {
            ("", "")
        };
        let updates = fields
            .split(',')
            .map(|f| format!("{f}=excluded.{f}"))
            .collect::<Vec<_>>()
            .join(",");
        let sql =
            format!(
            "INSERT INTO main.{name} ({keys},{fields}{}) SELECT {keys},{fields}{} FROM src.{name}
             WHERE {} ON CONFLICT({keys}) DO UPDATE SET {updates}",
            extra.0, extra.1, self.predicate()
        );
        ensure!(
            db.execute(&sql, params![id, app])? == 1,
            "Unexpected row count"
        );
        if name == "providers" {
            let read_meta = |schema: &str| -> Result<serde_json::Map<String, serde_json::Value>> {
                let raw: String = db.query_row(
                    &format!("SELECT meta FROM {schema}.providers WHERE id=?1 AND app_type=?2"),
                    params![id, app],
                    |r| r.get(0),
                )?;
                Ok(serde_json::from_str(&raw)?)
            };
            let mut incoming = read_meta("src")?;
            let mut local = read_meta("main")?;
            for key in [
                "claudeDesktop",
                "claudeDesktopMode",
                "claudeDesktopModelRoutes",
                "liveConfigManaged",
            ] {
                incoming.remove(key);
                if let Some(value) = local.remove(key) {
                    incoming.insert(key.into(), value);
                }
            }
            db.execute(
                "UPDATE main.providers SET meta=?3 WHERE id=?1 AND app_type=?2",
                params![id, app, serde_json::to_string(&incoming)?],
            )?;
            db.execute(
                "DELETE FROM main.provider_endpoints WHERE provider_id=?1 AND app_type=?2",
                params![id, app],
            )?;
            db.execute("INSERT INTO main.provider_endpoints(provider_id,app_type,url,added_at)
                SELECT provider_id,app_type,url,added_at FROM src.provider_endpoints WHERE provider_id=?1 AND app_type=?2",params![id,app])?;
        }
        Ok(())
    }
}

fn ask(input: &mut impl std::io::BufRead, prompt: &str) -> Result<String> {
    use std::io::Write;
    print!("{prompt}");
    std::io::stdout().flush()?;
    let mut line = String::new();
    input.read_line(&mut line)?;
    Ok(line.trim().to_string())
}

fn choose(input: &mut impl std::io::BufRead, labels: &[(String, bool)]) -> Result<BTreeSet<usize>> {
    let empty = BTreeSet::new();
    if labels.is_empty() {
        println!("没有可迁移的条目 / No records.");
        return Ok(empty);
    }
    for (i, (label, _)) in labels.iter().enumerate() {
        println!("{:>3}. {label}", i + 1);
    }
    let selected: BTreeSet<usize> = loop {
        let line = ask(
            input,
            "输入编号 / Select (1,3) · m 全部缺项 / missing · Enter 取消 / cancel > ",
        )?;
        if line.is_empty() {
            return Ok(empty);
        }
        if line == "m" {
            break labels
                .iter()
                .enumerate()
                .filter_map(|(i, (_, exists))| (!exists).then_some(i))
                .collect();
        }
        let parsed: Option<BTreeSet<usize>> = line
            .replace('，', ",")
            .split(',')
            .map(|s| {
                s.trim()
                    .parse::<usize>()
                    .ok()?
                    .checked_sub(1)
                    .filter(|n| *n < labels.len())
            })
            .collect();
        if let Some(set) = parsed {
            break set;
        }
        println!("编号无效，请重新选择 / Invalid selection.");
    };
    if selected.is_empty() {
        return Ok(empty);
    }
    println!("即将写入 / Review changes");
    let mut overwrite = false;
    for &i in &selected {
        println!("  {}", labels[i].0);
        overwrite |= labels[i].1;
    }
    println!("可能包含凭据，写前自动备份 / May include credentials. Backup before writing.");
    let prompt = if overwrite {
        "确认覆盖 / Overwrite selected records? [y/N] "
    } else {
        "确认新增 / Add selected records? [y/N] "
    };
    if ask(input, prompt)?.eq_ignore_ascii_case("y") {
        Ok(selected)
    } else {
        Ok(empty)
    }
}

fn versions(db: &Connection) -> Result<(i64, i64)> {
    Ok((
        db.query_row("PRAGMA main.data_version", [], |r| r.get(0))?,
        db.query_row("PRAGMA src.data_version", [], |r| r.get(0))?,
    ))
}

fn run(opts: Options) -> Result<()> {
    use std::io::IsTerminal;
    ensure!(
        opts.direction.is_some()
            || (std::io::stdin().is_terminal() && std::io::stdout().is_terminal()),
        "Specify from-app or to-app for scripts. Use --help for examples."
    );
    transfer(opts, &mut std::io::stdin().lock())
}

fn transfer(opts: Options, input: &mut impl std::io::BufRead) -> Result<()> {
    let interactive = opts.direction.is_none();
    let direction = if let Some(direction) = opts.direction {
        direction
    } else {
        ensure!(
            !opts.apply && !opts.overwrite && !opts.missing && opts.item.is_empty(),
            "Specify from-app or to-app when using flags that select or write records."
        );
        println!("配置迁移 / Transfer\n  1. App → CLI\n  2. CLI → App");
        match ask(input, "选择方向 / Direction (Enter 取消 / cancel) > ")?.as_str() {
            "1" => Direction::FromApp,
            "2" => Direction::ToApp,
            "" => return Ok(()),
            _ => anyhow::bail!("方向无效，未写入 / Invalid direction, no writes."),
        }
    };

    let home = dirs::home_dir().context("Home directory unavailable")?;
    let app = regular(
        opts.app_db
            .unwrap_or_else(|| home.join(".cc-switch/cc-switch.db")),
    )?;
    let cli = regular(opts.cli_db.unwrap_or_else(|| {
        env::var_os("CC_SWITCH_CONFIG_DIR")
            .filter(|v| !v.to_string_lossy().trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".cc-switch-cli"))
            .join("cc-switch.db")
    }))?;
    ensure!(app != cli, "Choose two distinct databases");
    if interactive {
        println!(
            "{}",
            match direction {
                Direction::FromApp => "App → CLI",
                Direction::ToApp => "CLI → App",
            }
        );
    }
    let (source, target) = match direction {
        Direction::FromApp => (app, cli),
        Direction::ToApp => (cli, app),
    };
    let mut pending: BTreeSet<_> = opts.item.into_iter().collect();
    let selected = !pending.is_empty();
    ensure!(
        !opts.apply || selected || opts.missing,
        "Specify --item or --missing before --apply"
    );
    println!("{} -> {}", source.display(), target.display());
    let mode = if opts.apply || interactive {
        OpenFlags::SQLITE_OPEN_READ_WRITE
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    };
    let mut db = Connection::open_with_flags(
        &target,
        mode | OpenFlags::SQLITE_OPEN_URI | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )?;
    db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA foreign_keys=ON")?;
    let mut uri =
        url::Url::from_file_path(source).map_err(|_| anyhow::anyhow!("Invalid source path"))?;
    uri.set_query(Some("mode=ro"));
    db.execute("ATTACH DATABASE ?1 AS src", [uri.as_str()])?;
    let before = versions(&db)?;
    let tx = db.transaction_with_behavior(if opts.apply {
        TransactionBehavior::Immediate
    } else {
        TransactionBehavior::Deferred
    })?;
    for schema in ["main", "src"] {
        let version: i32 =
            tx.query_row(&format!("PRAGMA {schema}.user_version"), [], |r| r.get(0))?;
        ensure!(
            version == 31,
            "Unsupported {schema} schema {version}, expected 31. Check both versions"
        );
        let busy: bool = tx.query_row(&format!("SELECT EXISTS(SELECT 1 FROM {schema}.proxy_config WHERE enabled OR proxy_enabled OR live_takeover_active) OR EXISTS(SELECT 1 FROM {schema}.proxy_live_backup)"),[],|r|r.get(0))?;
        ensure!(!busy, "Disable proxies and restore live configs first");
    }
    let mut plan = Vec::new();
    let mut labels = Vec::new();
    for table in TABLES {
        let scope = if table.scoped { "app_type" } else { "''" };
        let mut stmt = tx.prepare(&format!(
            "SELECT id,{scope},name FROM src.{} ORDER BY 2,3,1",
            table.name
        ))?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let app: String = row.get(1)?;
            let name: String = row.get(2)?;
            ensure!(!app.contains(':'), "Ambiguous app key");
            let key = if table.scoped {
                format!("{}:{app}:{id}", table.kind)
            } else {
                format!("{}:{id}", table.kind)
            };
            if selected && !pending.remove(&key) {
                continue;
            }
            let current: Option<String> = tx.query_row(
                &format!(
                    "SELECT max(name) FROM main.{} WHERE {}",
                    table.name,
                    table.predicate()
                ),
                params![id, app],
                |r| r.get(0),
            )?;
            let exists = current.is_some();
            if interactive {
                let kind = match table.kind {
                    "provider" => "供应商 / Provider",
                    "prompt" => "提示词 / Prompt",
                    _ => "MCP",
                };
                let action = match current {
                    Some(old) => format!("覆盖 / Replace {old:?} → {name:?}"),
                    None => format!("新增 / Add {name:?}"),
                };
                let scope = if table.scoped {
                    format!(" · {app:?}")
                } else {
                    String::new()
                };
                labels.push((format!("[{kind}{scope}] {action}"), exists));
                plan.push((table, id, app));
                continue;
            }
            let action = if !exists {
                "add"
            } else if opts.overwrite {
                "overwrite"
            } else {
                "skip"
            };
            println!("{action} {key:?} {name:?}");
            if !exists || opts.overwrite {
                plan.push((table, id, app));
            }
        }
    }
    ensure!(pending.is_empty(), "Unknown source key(s): {pending:?}");
    let tx = if interactive {
        // Do not lock either store while the operator reviews the selection.
        tx.rollback()?;
        // Include IDs only when two displayed rows would otherwise be identical.
        let mut counts = std::collections::BTreeMap::new();
        for (label, _) in &labels {
            *counts.entry(label.clone()).or_insert(0usize) += 1;
        }
        for ((label, _), (_, id, _)) in labels.iter_mut().zip(&plan) {
            if counts.get(label).copied().unwrap_or(0) > 1 {
                label.push_str(&format!("  ({id:?})"));
            }
        }
        let chosen = choose(input, &labels)?;
        if chosen.is_empty() {
            println!("未写入 / No writes.");
            return Ok(());
        }
        plan = plan
            .into_iter()
            .enumerate()
            .filter_map(|(i, row)| chosen.contains(&i).then_some(row))
            .collect();
        let write = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        ensure!(
            before == versions(&write)?,
            "数据库已变化，请重新选择 / Database changed, review again."
        );
        write
    } else {
        tx
    };
    if (!interactive && !opts.apply) || plan.is_empty() {
        println!("No writes. Planned: {}", plan.len());
        return Ok(());
    }
    snapshot(&target)?;
    for (table, id, app) in &plan {
        table.copy(&tx, id, app)?;
    }
    tx.commit()?;
    println!("Committed: {}", plan.len());
    Ok(())
}

fn main() -> Result<()> {
    run(Options::parse())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(path: &std::path::Path) -> Result<Connection> {
        let db = Connection::open(path)?;
        db.execute_batch("PRAGMA user_version=31;
            CREATE TABLE proxy_config(enabled,proxy_enabled,live_takeover_active);
            CREATE TABLE proxy_live_backup(id);
            CREATE TABLE providers(id TEXT,app_type TEXT,name,settings_config,website_url,category,created_at,sort_index,notes,icon,icon_color,cost_multiplier,limit_daily_usd,limit_monthly_usd,provider_type,meta DEFAULT '{}',is_current DEFAULT 0,PRIMARY KEY(id,app_type));
            CREATE TABLE provider_endpoints(provider_id,app_type,url,added_at);
            CREATE TABLE prompts(id TEXT,app_type TEXT,name,content,description,created_at,updated_at,enabled DEFAULT 1,PRIMARY KEY(id,app_type));
            CREATE TABLE mcp_servers(id TEXT PRIMARY KEY,name,server_config,description,homepage,docs,tags);
            ")?;
        Ok(db)
    }

    #[test]
    fn installer_can_identify_migration_binary() {
        use clap::CommandFactory;
        assert!(Options::command()
            .render_version()
            .starts_with("cc-switch-migrate "));
    }

    #[test]
    fn interactive_selection_is_explicit() -> Result<()> {
        let labels = vec![("new".into(), false), ("existing".into(), true)];
        for text in ["", "2\n", "2\nn\n", "0,3\ny\n\n"] {
            assert!(choose(&mut text.as_bytes(), &labels)?.is_empty());
        }
        assert_eq!(
            choose(&mut "m\ny\n".as_bytes(), &labels)?,
            BTreeSet::from([0])
        );
        assert_eq!(
            choose(&mut "2，1,2\ny\n".as_bytes(), &labels)?,
            BTreeSet::from([0, 1])
        );
        Ok(())
    }

    #[test]
    fn interactive_round_trip() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let app = dir.path().join("app.db");
        let cli = dir.path().join("cli.db");
        let a = fixture(&app)?;
        let c = fixture(&cli)?;
        a.execute_batch("INSERT INTO prompts(id,app_type,name) VALUES('p','claude','sample')")?;
        let sync = |text: &str| {
            let mut opts = Options::parse_from(["cc-switch-migrate"]);
            opts.app_db = Some(app.clone());
            opts.cli_db = Some(cli.clone());
            transfer(opts, &mut text.as_bytes())
        };
        sync("1\n1\n\n")?;
        assert_eq!(
            c.query_row("SELECT count(*) FROM prompts", [], |r| r.get::<_, i32>(0))?,
            0
        );
        sync("1\nm\ny\n")?;
        c.execute_batch("UPDATE prompts SET name='updated'")?;
        sync("2\n1\ny\n")?;
        assert_eq!(
            a.query_row("SELECT name FROM prompts", [], |r| r.get::<_, String>(0))?,
            "updated"
        );
        Ok(())
    }

    #[test]
    fn round_trip() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let app = dir.path().join("app.db");
        let cli = dir.path().join("cli.db");
        let a = fixture(&app)?;
        let c = fixture(&cli)?;
        a.execute_batch(r#"INSERT INTO providers(id,app_type,name,meta,is_current) VALUES('x','claude','A','{"claudeDesktopMode":"local"}',1);
           INSERT INTO provider_endpoints VALUES('x','claude','test',1);
           INSERT INTO prompts(id,app_type,name) VALUES('p','claude','sample');"#)?;
        let sync = |args: &[&str]| -> Result<()> {
            let mut opts = Options::try_parse_from(
                std::iter::once("cc-switch-migrate").chain(args.iter().copied()),
            )?;
            opts.app_db = Some(app.clone());
            opts.cli_db = Some(cli.clone());
            run(opts)
        };
        let count = || c.query_row("SELECT count(*) FROM providers", [], |r| r.get::<_, i32>(0));
        sync(&["from-app"])?;
        assert_eq!(count()?, 0);
        assert!(sync(&["from-app", "--apply"]).is_err());
        assert!(sync(&[
            "from-app",
            "--item",
            "provider:claude:x",
            "--item",
            "bad",
            "--apply"
        ])
        .is_err());
        assert_eq!(count()?, 0);
        c.execute_batch(
            "CREATE TRIGGER reject BEFORE INSERT ON prompts BEGIN SELECT RAISE(ABORT,'test'); END;",
        )?;
        assert!(sync(&["from-app", "--missing", "--apply"]).is_err());
        assert_eq!(count()?, 0);
        c.execute_batch("DROP TRIGGER reject;")?;
        sync(&["from-app", "--missing", "--apply"])?;
        assert_eq!(count()?, 1);
        assert_eq!(
            c.query_row(
                "SELECT is_current+(SELECT enabled FROM prompts) FROM providers",
                [],
                |r| r.get::<_, i32>(0)
            )?,
            0
        );
        assert_eq!(
            c.query_row("SELECT url FROM provider_endpoints", [], |r| r
                .get::<_, String>(0))?,
            "test"
        );
        c.execute_batch(r#"UPDATE providers SET name='C',meta='{"claudeDesktop":true}'; INSERT INTO mcp_servers(id,name) VALUES('m','test');"#)?;
        sync(&["from-app", "--missing", "--apply"])?;
        sync(&["to-app", "--missing", "--apply"])?;
        assert_eq!(
            a.query_row("SELECT count(*) FROM mcp_servers", [], |r| r
                .get::<_, i32>(0))?,
            1
        );
        sync(&[
            "to-app",
            "--item",
            "provider:claude:x",
            "--overwrite",
            "--apply",
        ])?;
        assert_eq!(
            a.query_row("SELECT name||meta||is_current FROM providers", [], |r| {
                r.get::<_, String>(0)
            })?,
            r#"C{"claudeDesktopMode":"local"}1"#
        );
        sync(&[
            "from-app",
            "--item",
            "provider:claude:x",
            "--overwrite",
            "--apply",
        ])?;
        assert_eq!(
            c.query_row("SELECT meta FROM providers", [], |r| r.get::<_, String>(0))?,
            r#"{"claudeDesktop":true}"#
        );
        assert_eq!(
            fs::read_dir(dir.path())?
                .filter_map(Result::ok)
                .filter(|f| f
                    .file_name()
                    .to_string_lossy()
                    .starts_with("cc-switch-before-sync-"))
                .count(),
            5
        );
        Ok(())
    }
}
