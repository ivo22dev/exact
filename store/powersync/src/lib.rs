//! Application database, separate from the engine's private byte store.
use rusqlite::{
    config::DbConfig,
    hooks::{AuthAction, AuthContext, Authorization},
    limits::Limit,
    Connection, OpenFlags,
};
use std::{path::Path, sync::Mutex};

pub use rusqlite;
pub struct Database(Connection);

impl Database {
    /// The native provider supplies its own private data directory and manifest grants.
    pub fn open(root: &Path, grants: &[&str], path: &str) -> Result<Self, String> {
        let file = path
            .strip_prefix("app:/data/")
            .ok_or("expected app:/data/<file>")?;
        if file.is_empty()
            || file.starts_with('.')
            || file.ends_with('.')
            || !file
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            || !grants
                .iter()
                .any(|g| g.strip_prefix("sqlite.open ") == Some(path))
        {
            return Err(format!("invalid or ungranted SQLite path: {path}"));
        }
        let mut db = Connection::open_with_flags(
            root.join(file),
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_CREATE
                | OpenFlags::SQLITE_OPEN_NOFOLLOW
                | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(|e| e.to_string())?;
        // Static PowerSync writes its API pointer during init. Serialize that
        // write and register only on this handle, never via sqlite3_auto_extension.
        {
            static INIT: Mutex<()> = Mutex::new(());
            let _guard = INIT.lock().map_err(|_| "PowerSync init interrupted")?;
            let mut message = std::ptr::null_mut();
            // SAFETY: exclusively owned, live SQLite handle; static calls use
            // the linked SQLite library. SQLite owns the error allocator.
            let rc = unsafe {
                powersync_core::sqlite3_powersync_init(
                    db.handle().cast(),
                    &mut message,
                    std::ptr::null_mut(),
                )
            };
            if rc != 0 {
                unsafe { rusqlite::ffi::sqlite3_free(message.cast()) };
                return Err(format!("PowerSync init: SQLite code {rc}"));
            }
        }
        for config in [
            DbConfig::SQLITE_DBCONFIG_DEFENSIVE,
            DbConfig::SQLITE_DBCONFIG_ENABLE_FKEY,
            DbConfig::SQLITE_DBCONFIG_TRUSTED_SCHEMA,
        ] {
            db.set_db_config(config, true).map_err(|e| e.to_string())?;
        }
        db.set_limit(Limit::SQLITE_LIMIT_ATTACHED, 0)
            .map_err(|e| e.to_string())?;
        db.authorizer(Some(|ctx: AuthContext<'_>| match ctx.action {
            AuthAction::Attach { .. } | AuthAction::Detach { .. } => Authorization::Deny,
            AuthAction::Function { function_name }
                if function_name.eq_ignore_ascii_case("load_extension") =>
            {
                Authorization::Deny
            }
            AuthAction::CreateVtable { module_name, .. }
            | AuthAction::DropVtable { module_name, .. }
                if !module_name.starts_with("powersync") =>
            {
                Authorization::Deny
            }
            _ => Authorization::Allow,
        }))
        .map_err(|e| e.to_string())?;
        Ok(Self(db))
    }

    /// One session owns this handle. Borrowers never reopen the file.
    pub fn connection(&mut self) -> &mut Connection {
        &mut self.0
    }
}
