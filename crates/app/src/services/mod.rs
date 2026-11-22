use std::{collections::HashMap, sync::Arc};

use anyhow::Ok;
use async_trait::async_trait;
use pocket_relay_desktop_services::{
    models::users::{AuthenticateDto, UserDto, UserId},
    services::users::UsersService,
};
use tokio::sync::Mutex;

use crate::services::mock_player_data::mock_player_data;

struct DummyServiceData {
    id: UserId,
    username: String,
    email: String,
    token: String,
    player_data: HashMap<String, String>,
}

pub mod mock_player_data;

impl Default for DummyServiceData {
    fn default() -> Self {
        Self {
            id: 1,
            username: "Example User".to_string(),
            email: "test@test.com".to_string(),
            token: "dummy-token".to_string(),
            player_data: mock_player_data(),
        }
    }
}

#[derive(Default)]
pub struct DummyUsersService {
    data: Arc<Mutex<DummyServiceData>>,
}

#[async_trait]
impl UsersService for DummyUsersService {
    /// Authenticate using an email password
    async fn authenticate_email_password(
        &self,
        _email: &str,
        _password: &str,
    ) -> anyhow::Result<AuthenticateDto> {
        let data = self.data.lock().await;
        Ok(AuthenticateDto {
            token: data.token.clone(),
        })
    }

    /// Authenticate using a token
    async fn authenticate_token(&self, _token: &str) -> anyhow::Result<()> {
        Ok(())
    }

    /// Get the currently authenticated user
    async fn get_self_user(&self) -> anyhow::Result<UserDto> {
        let data = self.data.lock().await;
        Ok(UserDto {
            id: data.id,
            username: data.username.clone(),
            email: data.email.clone(),
        })
    }

    /// Set a user data key value pair for the authenticated user
    async fn set_user_data(&self, key: &str, value: &str) -> anyhow::Result<()> {
        let mut data = self.data.lock().await;
        data.player_data.insert(key.to_string(), value.to_string());
        Ok(())
    }

    /// Retrieve all the user data key value pairs for the authenticated user
    async fn get_user_data(&self) -> anyhow::Result<HashMap<String, String>> {
        let data = self.data.lock().await;
        Ok(data.player_data.clone())
    }
}
