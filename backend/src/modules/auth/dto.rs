use serde::{Deserialize, Serialize};
use validator::Validate;

use super::model::User;

#[derive(Debug, Deserialize, Validate)]
pub struct AuthRequest {
    #[validate(email)]
    pub email: String,
    #[validate(length(min = 8))]
    pub password: String,
    #[validate(length(min = 1))]
    pub name: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub access_token: String,
    pub user: PublicUser,
}

/// A user as other people and the client may see them: no password hash.
#[derive(Debug, Serialize)]
pub struct PublicUser {
    id: uuid::Uuid,
    email: String,
    name: String,
    avatar_url: Option<String>,
}

impl From<User> for PublicUser {
    fn from(user: User) -> Self {
        Self { id: user.id, email: user.email, name: user.name, avatar_url: user.avatar_url }
    }
}
