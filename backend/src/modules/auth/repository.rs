use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::User;

pub async fn insert_user<'e>(db: impl PgExecutor<'e>, email: &str, password_hash: &str, name: &str) -> sqlx::Result<User> {
    sqlx::query_as::<_, User>(
        "INSERT INTO users (email, password_hash, name) VALUES (lower($1), $2, $3)
         RETURNING id, email, password_hash, name, avatar_url",
    )
    .bind(email)
    .bind(password_hash)
    .bind(name)
    .fetch_one(db)
    .await
}

/// A personal workspace owned by `user_id`, with them as its owner member.
pub async fn insert_personal_workspace<'e>(db: impl PgExecutor<'e>, user_id: Uuid, name: &str, slug: &str) -> sqlx::Result<()> {
    sqlx::query(
        "WITH new_ws AS (
             INSERT INTO workspaces (name, slug, plan, owner_id) VALUES ($1, $2, 'free', $3)
             RETURNING id
         )
         INSERT INTO workspace_members (workspace_id, user_id, role)
         SELECT id, $3, 'owner' FROM new_ws",
    )
    .bind(name)
    .bind(slug)
    .bind(user_id)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn find_active_by_email<'e>(db: impl PgExecutor<'e>, email: &str) -> sqlx::Result<Option<User>> {
    sqlx::query_as::<_, User>(
        "SELECT id, email, password_hash, name, avatar_url FROM users WHERE lower(email) = lower($1) AND deleted_at IS NULL",
    )
    .bind(email)
    .fetch_optional(db)
    .await
}

pub async fn find_active_by_id<'e>(db: impl PgExecutor<'e>, id: Uuid) -> sqlx::Result<Option<User>> {
    sqlx::query_as::<_, User>(
        "SELECT id, email, password_hash, name, avatar_url FROM users WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}
