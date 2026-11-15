use std::sync::Arc;

use crate::models::users::{AuthenticateDto, UserDto};

/// Service for user data
#[async_trait::async_trait]
pub trait UsersService: Send + Sync + 'static {
    /// Authenticate using an email password
    async fn authenticate_email_password(
        &self,
        email: &str,
        password: &str,
    ) -> anyhow::Result<AuthenticateDto>;

    /// Authenticate using a token
    async fn authenticate_token(&self, token: &str) -> anyhow::Result<()>;

    /// Get the currently authenticated user
    async fn get_self_user(&self) -> anyhow::Result<UserDto>;
}
