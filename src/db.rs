//! SQLite storage. The schema lives in `migrations/` and is applied on startup.

use std::path::{Path, PathBuf};
use std::str::FromStr;

use chrono::NaiveDateTime;
use sqlx::Row;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions, SqliteRow};

use crate::model::{Gender, User};

const DATE_FORMAT: &str = "%Y-%m-%dT%H:%M:%S";

/// Handle to the app's database. Cheap to clone.
#[derive(Clone, Debug)]
pub struct Database {
    pool: SqlitePool,
}

impl Database {
    /// Opens the database at `path`, creating it if needed, and applies migrations.
    pub async fn open(path: &Path) -> Result<Self, sqlx::Error> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true);
        Self::connect(options, 5).await
    }

    /// Opens a private in-memory database, for tests.
    pub async fn in_memory() -> Result<Self, sqlx::Error> {
        // Each in-memory connection is its own database, so allow only one.
        Self::connect(SqliteConnectOptions::from_str("sqlite::memory:")?, 1).await
    }

    async fn connect(options: SqliteConnectOptions, connections: u32) -> Result<Self, sqlx::Error> {
        let pool = SqlitePoolOptions::new()
            .max_connections(connections)
            .connect_with(options)
            .await?;
        sqlx::migrate!().run(&pool).await?;
        Ok(Self { pool })
    }

    /// All users, oldest entry first in a stable order.
    pub async fn users(&self) -> Result<Vec<User>, sqlx::Error> {
        sqlx::query("SELECT id, name, gender, birth_date FROM users ORDER BY rowid")
            .fetch_all(&self.pool)
            .await?
            .iter()
            .map(user_from_row)
            .collect()
    }

    /// Adds a new user. Fails if the ID already exists rather than replacing anyone.
    pub async fn insert_user(&self, user: &User) -> Result<(), sqlx::Error> {
        sqlx::query("INSERT INTO users (id, name, gender, birth_date) VALUES (?, ?, ?, ?)")
            .bind(&user.id)
            .bind(&user.name)
            .bind(user.gender as i64)
            .bind(user.birth_date.format(DATE_FORMAT).to_string())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Saves changes to an existing user.
    pub async fn update_user(&self, user: &User) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE users SET name = ?, gender = ?, birth_date = ? WHERE id = ?")
            .bind(&user.name)
            .bind(user.gender as i64)
            .bind(user.birth_date.format(DATE_FORMAT).to_string())
            .bind(&user.id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Removes a user.
    pub async fn delete_user(&self, id: &str) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM users WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

fn user_from_row(row: &SqliteRow) -> Result<User, sqlx::Error> {
    let decode = |column: &str, message: String| sqlx::Error::ColumnDecode {
        index: column.to_owned(),
        source: message.into(),
    };
    let stored_gender: i64 = row.try_get("gender")?;
    let gender = Gender::from_i64(stored_gender)
        .ok_or_else(|| decode("gender", format!("unknown gender {stored_gender}")))?;
    let stored_date: String = row.try_get("birth_date")?;
    let birth_date = NaiveDateTime::parse_from_str(&stored_date, DATE_FORMAT)
        .map_err(|error| decode("birth_date", error.to_string()))?;
    Ok(User {
        id: row.try_get("id")?,
        name: row.try_get("name")?,
        gender,
        birth_date,
    })
}

/// Where the database file lives on this platform.
pub fn default_path() -> PathBuf {
    #[cfg(target_os = "android")]
    let base = PathBuf::from("/data/data/eu.pingoin.death_day/files");
    #[cfg(not(target_os = "android"))]
    let base = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("death_day");
    base.join("user_database.db")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(name: &str) -> User {
        User::new(name.into(), Gender::Female, User::default_birth_date())
    }

    #[tokio::test]
    async fn round_trips_a_user() {
        let db = Database::in_memory().await.unwrap();
        let user = sample("Ada");
        db.insert_user(&user).await.unwrap();
        assert_eq!(db.users().await.unwrap(), vec![user]);
    }

    #[tokio::test]
    async fn updates_and_deletes() {
        let db = Database::in_memory().await.unwrap();
        let mut user = sample("Ada");
        db.insert_user(&user).await.unwrap();
        user.name = "Grace".into();
        user.gender = Gender::Male;
        db.update_user(&user).await.unwrap();
        assert_eq!(db.users().await.unwrap(), vec![user.clone()]);
        db.delete_user(&user.id).await.unwrap();
        assert!(db.users().await.unwrap().is_empty());
    }

    /// Guards against the Flutter bug where "new" could overwrite an existing user.
    #[tokio::test]
    async fn insert_never_replaces_an_existing_user() {
        let db = Database::in_memory().await.unwrap();
        let user = sample("Ada");
        db.insert_user(&user).await.unwrap();
        let impostor = User {
            name: "Bob".into(),
            ..user.clone()
        };
        assert!(db.insert_user(&impostor).await.is_err());
        assert_eq!(db.users().await.unwrap(), vec![user]);
    }

    #[tokio::test]
    async fn keeps_users_in_creation_order() {
        let db = Database::in_memory().await.unwrap();
        for name in ["Zoe", "Ada", "Mia"] {
            db.insert_user(&sample(name)).await.unwrap();
        }
        let names: Vec<_> = db
            .users()
            .await
            .unwrap()
            .into_iter()
            .map(|user| user.name)
            .collect();
        assert_eq!(names, ["Zoe", "Ada", "Mia"]);
    }
}
