use serde::{Deserialize, Serialize};

pub struct AuthenticateDto {
    /// Authentication token to use for future silent authentication
    pub token: String,
}

pub type UserId = u64;

#[derive(Debug, Clone)]
pub struct UserDto {
    /// ID of the user
    pub id: UserId,
    /// Username of the user
    pub username: String,
    /// Email of the user
    pub email: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MinimalUserDto {
    /// ID of the user
    pub id: UserId,
    /// Username of the user
    pub username: String,
}
