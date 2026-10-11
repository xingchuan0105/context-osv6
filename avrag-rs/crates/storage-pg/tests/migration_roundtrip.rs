//! 迁移 up/down 往返测试：在临时库上验证每个 .down.sql 真能回滚、重放能再上前。
//! 需要 MIGRATION_TEST_DATABASE_URL 或 DATABASE_URL 指向可建库、且能
//! CREATE EXTENSION vector（superuser）的角色；能力不足时跳过并说明原因。
//! 绝不在共享库上跑——所有动作发生在随机命名的 scratch database。

use sqlx::postgres::PgConnectOptions;
use sqlx::PgPool;
use std::str::FromStr;

const SKIP_REASON: &str =
    "MIGRATION_TEST_DATABASE_URL/DATABASE_URL not set; live Postgres required";

#[tokio::test]
async fn migrations_roundtrip_on_scratch_database() {
    let Some(database_url) = ["MIGRATION_TEST_DATABASE_URL", "DATABASE_URL"]
        .iter()
        .find_map(|k| std::env::var(k).ok())
        .filter(|url| !url.trim().is_empty())
    else {
        eprintln!("skip: {SKIP_REASON}");
        return;
    };

    // 维护连接走 postgres 库；scratch 库名随机，避免与共享库/并发跑批互踩。
    let mut connect = PgConnectOptions::from_str(&database_url).expect("parse DATABASE_URL");
    let scratch = format!("mig_rt_{}", &uuid::Uuid::new_v4().simple().to_string()[..12]);
    connect = connect.database("postgres");
    let admin = PgPool::connect_with(connect.clone())
        .await
        .expect("connect to maintenance database");
    sqlx::query(&format!(r#"create database "{scratch}""#))
        .execute(&admin)
        .await
        .expect("create scratch database (role needs CREATEDB)");

    // 迁移链里有 CREATE EXTENSION vector（pgvector 非 trusted，需 superuser）。
    // 角色能力不足时整测只能跳过——不是绕过，是本机 PG 拓扑的硬约束；
    // 在 migrator 角色为 rolsuper 的环境（如 VPS avrag-postgres）完整执行。
    let probe = sqlx::query("select rolsuper from pg_roles where rolname = current_user")
        .fetch_one(&admin)
        .await
        .map(|r: sqlx::postgres::PgRow| sqlx::Row::get::<bool, _>(&r, 0))
        .unwrap_or(false);
    if !probe {
        sqlx::query(&format!(r#"drop database if exists "{scratch}""#))
            .execute(&admin)
            .await
            .expect("drop scratch database");
        eprintln!("skip: role lacks superuser; scratch db cannot CREATE EXTENSION vector");
        return;
    }

    let result = roundtrip(&database_url, &scratch).await;

    // 无论成败都回收 scratch 库。
    sqlx::query(&format!(r#"drop database if exists "{scratch}""#))
        .execute(&admin)
        .await
        .expect("drop scratch database");
    result.expect("migration roundtrip");
}

async fn roundtrip(database_url: &str, scratch: &str) -> Result<(), String> {
    let options = PgConnectOptions::from_str(database_url)
        .map_err(|e| e.to_string())?
        .database(scratch);
    let pool = PgPool::connect_with(options).await.map_err(|e| e.to_string())?;
    // 测试 CWD 为 crate 根（crates/storage-pg），相对路径定位共享迁移目录；
    // 不走 compile-time migrate! 宏——避免仅为测试引入 macros feature。
    let migrator = sqlx::migrate::Migrator::new(std::path::Path::new("../../migrations"))
        .await
        .map_err(|e| e.to_string())?;

    migrator.run(&pool).await.map_err(|e| format!("up: {e}"))?;
    let applied: i64 = sqlx::query_scalar("select count(*) from _sqlx_migrations")
        .fetch_one(&pool)
        .await
        .map_err(|e| e.to_string())?;
    // Migrator::iter() 对可逆迁移 up/down 各产一条；_sqlx_migrations 只记 up。
    let expected = migrator
        .iter()
        .filter(|m| m.migration_type.is_up_migration())
        .count() as i64;
    if applied != expected {
        return Err(format!("applied {applied} != declared {expected}"));
    }

    // 回滚到下界再上回：验证 down.sql 链可用。
    // 下界取「最高的故意中止型 down」——如 0056_remove_org_tenant 的 down 文件
    // 内含 RAISE EXCEPTION 绊线（数据销毁不可回滚，仓库有意为之），undo 越过
    // 它必然中止。该探测对新增绊线自动自适应；无绊线时下界为 0（全量回滚）。
    let tripwire_floor = migrator
        .iter()
        .filter(|m| m.migration_type.is_down_migration())
        .filter(|m| {
            let sql = m.sql.to_ascii_uppercase();
            sql.contains("RAISE EXCEPTION") || sql.contains("IRREVERSIBLE")
        })
        .map(|m| m.version)
        .max()
        .unwrap_or(0);
    migrator
        .undo(&pool, tripwire_floor)
        .await
        .map_err(|e| format!("down: {e}"))?;
    migrator
        .run(&pool)
        .await
        .map_err(|e| format!("re-up after down: {e}"))?;
    let reapplied: i64 = sqlx::query_scalar("select count(*) from _sqlx_migrations")
        .fetch_one(&pool)
        .await
        .map_err(|e| e.to_string())?;
    if reapplied != expected {
        return Err(format!("re-applied {reapplied} != {expected} after undo"));
    }

    pool.close().await;
    Ok(())
}
