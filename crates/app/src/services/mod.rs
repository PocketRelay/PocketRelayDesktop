use anyhow::Ok;
use async_trait::async_trait;
use pocket_relay_desktop_services::{
    models::users::{AuthenticateDto, UserDto},
    services::users::UsersService,
};

pub struct DummyUsersService;

#[async_trait]
impl UsersService for DummyUsersService {
    /// Authenticate using an email password
    async fn authenticate_email_password(
        &self,
        _email: &str,
        _password: &str,
    ) -> anyhow::Result<AuthenticateDto> {
        Ok(AuthenticateDto {
            token: "dummy-token".to_string(),
        })
    }

    /// Authenticate using a token
    async fn authenticate_token(&self, _token: &str) -> anyhow::Result<()> {
        Ok(())
    }

    /// Get the currently authenticated user
    async fn get_self_user(&self) -> anyhow::Result<UserDto> {
        Ok(UserDto {
            id: 1,
            username: "Example User".to_string(),
            email: "example@example.com".to_string(),
        })
    }
}
