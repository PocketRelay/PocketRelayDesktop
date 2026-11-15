pub struct AuthenticateDto {
    /// Authentication token to use for future silent authentication
    pub token: String,
}

#[derive(Debug)]
pub struct UserDto {
    /// ID of the user
    pub id: u64,
    /// Username of the user
    pub username: String,
    /// Email of the user
    pub email: String,
}
