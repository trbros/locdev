//! A database of its own for a branch: a full copy on the same server, and
//! the project's `.env` pointed at it. The original is only read.

use mysql_async::prelude::Queryable;
use std::path::Path;

use locdev_core::db::DbEngine;

use crate::sql::ident;
use crate::{Client, DbError, Resolved, Result, my_err, open, pg_err};

fn check_name(name: &str) -> Result<()> {
    let ok = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    if name.is_empty() || name.len() > 63 || !name.chars().all(ok) {
        return Err(DbError::new(format!(
            "`{name}` is not a valid database name"
        )));
    }
    Ok(())
}

/// `shop` on `feature/login` → `shop_feature_login`, within what PostgreSQL
/// (63) and MySQL (64) take.
pub fn branch_name(database: &str, branch: &str) -> String {
    let mut out = String::new();
    for c in format!("{database}_{branch}").chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    out.truncate(60);
    out.trim_matches('_').to_string()
}

/// Copies the connection's database to a new one called `to`. Returns what
/// couldn't come along. PostgreSQL copies only while nobody else is using
/// the original.
pub async fn copy_database(from: &Resolved, to: &str) -> Result<Vec<String>> {
    check_name(to)?;
    let name = from.public.database.clone().unwrap_or_default();
    if name.is_empty() {
        return Err(DbError::new("the connection doesn't name a database"));
    }
    match from.public.engine {
        DbEngine::Postgres => {
            let Client::Postgres(client) = open(from, Some("postgres")).await? else {
                unreachable!()
            };
            let engine = DbEngine::Postgres;
            let sql = format!(
                "CREATE DATABASE {} TEMPLATE {}",
                ident(engine, to),
                ident(engine, &name)
            );
            client.batch_execute(&sql).await.map_err(|e| {
                let busy = e.code().is_some_and(|c| c.code() == "55006");
                if busy {
                    DbError::new(format!(
                        "PostgreSQL only copies {name} while nobody is connected to it: close the database clients and other programs using it"
                    ))
                } else {
                    pg_err(e)
                }
            })?;
            Ok(Vec::new())
        }
        DbEngine::Mysql => {
            crate::create_database(from, to).await?;
            let copied = copy_mysql(from, &name, to).await;
            if copied.is_err() {
                // Only what this call created a moment ago.
                let _ = drop_database(from, to).await;
            }
            copied
        }
        DbEngine::Sqlite | DbEngine::Redis => Err(DbError::new("nothing to copy on a server")),
    }
}

async fn copy_mysql(from: &Resolved, name: &str, to: &str) -> Result<Vec<String>> {
    let my = |s: &str| ident(DbEngine::Mysql, s);
    let Client::Mysql(mut read) = open(from, Some(name)).await? else {
        unreachable!()
    };
    let Client::Mysql(mut write) = open(from, Some(to)).await? else {
        unreachable!()
    };
    // Tables come in any order, and generated values must stay the same.
    write
        .query_drop("SET FOREIGN_KEY_CHECKS=0, UNIQUE_CHECKS=0, SQL_MODE='NO_AUTO_VALUE_ON_ZERO'")
        .await
        .map_err(my_err)?;
    let tables: Vec<(String, String)> = read.query("SHOW FULL TABLES").await.map_err(my_err)?;
    let mut left = Vec::new();
    for (table, kind) in &tables {
        if kind != "BASE TABLE" {
            left.push(format!("the view {table}"));
            continue;
        }
        let made: Option<(String, String)> = read
            .query_first(format!("SHOW CREATE TABLE {}", my(table)))
            .await
            .map_err(my_err)?;
        let Some((_, create)) = made else { continue };
        write.query_drop(create).await.map_err(my_err)?;
        // Generated columns can't be written. MySQL 8 marks a column that only
        // has a default as DEFAULT_GENERATED, and that one has to be copied.
        let columns: Vec<String> = read
            .exec(
                "SELECT COLUMN_NAME FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = ? AND TABLE_NAME = ? AND EXTRA NOT LIKE '% GENERATED%' ORDER BY ORDINAL_POSITION",
                (name, table),
            )
            .await
            .map_err(my_err)?;
        let columns: Vec<String> = columns.iter().map(|c| my(c)).collect();
        let columns = columns.join(", ");
        let (into, source) = (my(table), format!("{}.{}", my(name), my(table)));
        write
            .query_drop(format!(
                "INSERT INTO {into} ({columns}) SELECT {columns} FROM {source}"
            ))
            .await
            .map_err(my_err)?;
    }
    for (what, table, column) in [
        ("trigger", "TRIGGERS", "TRIGGER"),
        ("routine", "ROUTINES", "ROUTINE"),
    ] {
        let names: Vec<String> = read
            .exec(
                format!(
                    "SELECT {column}_NAME FROM information_schema.{table} WHERE {column}_SCHEMA = ?"
                ),
                (name,),
            )
            .await
            .map_err(my_err)?;
        left.extend(names.into_iter().map(|n| format!("the {what} {n}")));
    }
    Ok(left)
}

/// Drops a copy LocDev made; the caller knows it is one.
pub async fn drop_database(at: &Resolved, name: &str) -> Result<()> {
    check_name(name)?;
    let sql = format!("DROP DATABASE {}", ident(at.public.engine, name));
    match at.public.engine {
        DbEngine::Postgres => {
            let Client::Postgres(client) = open(at, Some("postgres")).await? else {
                unreachable!()
            };
            client.batch_execute(&sql).await.map_err(pg_err)
        }
        DbEngine::Mysql => {
            let mut server = at.clone();
            server.public.database = None;
            let Client::Mysql(mut conn) = open(&server, None).await? else {
                unreachable!()
            };
            conn.query_drop(sql).await.map_err(my_err)
        }
        DbEngine::Sqlite | DbEngine::Redis => Err(DbError::new("nothing to drop on a server")),
    }
}

/// A consistent copy of a SQLite file, even while a site writes to it.
pub fn copy_sqlite(from: &Path, to: &Path) -> Result<()> {
    if to.exists() {
        return Err(DbError::new(format!("{} already exists", to.display())));
    }
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir).map_err(|e| DbError::new(e.to_string()))?;
    }
    let conn =
        rusqlite::Connection::open_with_flags(from, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(crate::lite_err)?;
    conn.execute("VACUUM INTO ?1", [to.to_string_lossy()])
        .map(|_| ())
        .map_err(crate::lite_err)
}

/// A `.env` with the database `old` changed to `new`, in `DB_DATABASE` and in
/// the addresses (`postgres://…/old?…`) of any variable. Nothing else moves;
/// `None` when the file doesn't name it.
pub fn retarget(text: &str, old: &str, new: &str) -> Option<String> {
    let mut changed = false;
    let lines: Vec<String> = text
        .split('\n')
        .map(|line| {
            let made = retarget_line(line, old, new);
            changed |= made.is_some();
            made.unwrap_or_else(|| line.to_string())
        })
        .collect();
    changed.then(|| lines.join("\n"))
}

fn retarget_line(line: &str, old: &str, new: &str) -> Option<String> {
    if line.trim_start().starts_with('#') {
        return None;
    }
    let (key, value) = line.split_once('=')?;
    let ends = |rest: &str| rest.is_empty() || rest.starts_with(['?', '"', '\'', ' ', '\r', '#']);
    let name = key.trim().trim_start_matches("export ").trim();
    if name == "DB_DATABASE" {
        let start = value.len() - value.trim_start_matches([' ', '"', '\'']).len();
        let rest = value[start..].strip_prefix(old).filter(|r| ends(r))?;
        return Some(format!("{key}={}{new}{rest}", &value[..start]));
    }
    let scheme = value.find("://")?;
    if !["postgres", "postgresql", "mysql", "mariadb", "mysql2"]
        .contains(&value[..scheme].trim_start_matches([' ', '"', '\'']))
    {
        return None;
    }
    // The path is what follows the first slash after the host.
    let path = scheme + 3 + value[scheme + 3..].find('/')? + 1;
    let rest = value[path..].strip_prefix(old).filter(|r| ends(r))?;
    Some(format!("{key}={}{new}{rest}", &value[..path]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_databases_name_changes() {
        let env = "# DB_DATABASE=shop\nAPP=shop\r\nDB_DATABASE=\"shop\"\nDATABASE_URL=postgres://shop:shop@localhost:5432/shop?schema=public\nOTHER=postgres://a@b/shops\nREDIS_URL=redis://h/shop\n";
        let out = retarget(env, "shop", "shop_x").unwrap();
        assert_eq!(
            out,
            "# DB_DATABASE=shop\nAPP=shop\r\nDB_DATABASE=\"shop_x\"\nDATABASE_URL=postgres://shop:shop@localhost:5432/shop_x?schema=public\nOTHER=postgres://a@b/shops\nREDIS_URL=redis://h/shop\n"
        );
        assert_eq!(retarget("A=1\n", "shop", "x"), None);
    }

    #[test]
    fn names_fit_every_server() {
        assert_eq!(
            branch_name("shop", "feature/Login-2"),
            "shop_feature_login_2"
        );
        assert!(branch_name("shop", &"a".repeat(90)).len() <= 60);
        assert!(check_name("a;b").is_err());
    }

    #[test]
    fn a_sqlite_copy_has_the_rows_and_never_overwrites() {
        let dir = std::env::temp_dir().join(format!("locdev-copy-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (from, to) = (dir.join("a.sqlite"), dir.join("sub/b.sqlite"));
        let conn = rusqlite::Connection::open(&from).unwrap();
        conn.execute_batch("CREATE TABLE t (n); INSERT INTO t VALUES (7);")
            .unwrap();
        copy_sqlite(&from, &to).unwrap();
        let copy = rusqlite::Connection::open(&to).unwrap();
        let n: i64 = copy.query_row("SELECT n FROM t", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 7);
        assert!(copy_sqlite(&from, &to).is_err());
        // Windows keeps a folder with open files.
        drop((conn, copy));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
