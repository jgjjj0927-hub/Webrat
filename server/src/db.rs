// server/src/db.rs
use rusqlite::{Connection, Result};
use std::sync::Mutex;
use std::sync::OnceLock;

pub static DB: OnceLock<Mutex<Connection>> = OnceLock::new();

pub fn init() {
    let conn = Connection::open("webrat.db").expect("open db");
    conn.execute_batch("
        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY,
            username TEXT UNIQUE,
            password_hash TEXT,
            created_at INTEGER
        );
        CREATE TABLE IF NOT EXISTS bots (
            id TEXT PRIMARY KEY,
            hostname TEXT,
            user TEXT,
            os TEXT,
            ip TEXT,
            last_seen INTEGER,
            info TEXT
        );
        CREATE TABLE IF NOT EXISTS commands (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            bot_id TEXT,
            cmd TEXT,
            args TEXT,
            created_at INTEGER,
            result TEXT,
            done INTEGER DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS logs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            bot_id TEXT,
            level TEXT,
            msg TEXT,
            created_at INTEGER
        );
    ").expect("schema");
    // создать админа по умолчанию
    let hash = crate::auth::hash_password("admin");
    let _ = conn.execute(
        "INSERT OR IGNORE INTO users (username, password_hash, created_at) VALUES (?1, ?2, strftime('%s','now'))",
        ["admin", &hash],
    );
    DB.set(Mutex::new(conn)).ok();
}

pub fn conn() -> &'static Mutex<Connection> {
    DB.get().expect("db not init")
}
