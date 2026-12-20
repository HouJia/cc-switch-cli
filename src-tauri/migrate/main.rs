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
    direction: Direction,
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

fn run(opts: Options) -> Result<()> {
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
    let (source, target) = match opts.direction {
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
    let mode = if opts.apply {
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
    for table in TABLES {
        let scope = if table.scoped { "app_type" } else { "''" };
        let mut stmt = tx.prepare(&format!(
            "SELECT id,{scope},name FROM src.{} ORDER BY 2,1",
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
            let exists: bool = tx.query_row(
                &format!(
                    "SELECT EXISTS(SELECT 1 FROM main.{} WHERE {})",
                    table.name,
                    table.predicate()
                ),
                params![id, app],
                |r| r.get(0),
            )?;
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
    if !opts.apply || plan.is_empty() {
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
