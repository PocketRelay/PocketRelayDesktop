use crate::packet::Packet;
use crate::router::IntoPacketResponse;
pub type ServerResult<T> = Result<T, BlazeError>;

#[derive(Debug, Clone)]
#[repr(u16)]
#[allow(unused)]
pub enum GlobalError {
    Cancelled = 0x4009,
    Disconnected = 0x4006,
    DuplicateLogin = 0x4007,
    AuthorizationRequired = 0x4008,
    Timeout = 0x4005,
    ComponentNotFound = 0x4002,
    CommandNotFound = 0x4003,
    AuthenticationRequired = 0x4004,
    System = 0x4001,
}

#[derive(Debug, Clone)]
#[repr(u16)]
#[allow(unused)]
pub enum AuthenticationError {
    InvalidUser = 0xb,
    InvalidPassword = 0xc,
    InvalidToken = 0xd,
    ExpiredToken = 0xe,
    Exists = 0xf,
    TooYoung = 0x10,
    NoAccount = 0x11,
    PersonaNotFound = 0x12,
    PersonaInactive = 0x13,
    InvalidPMail = 0x14,
    InvalidField = 0x15,
    InvalidEmail = 0x16,
    InvalidStatus = 0x17,
    InvalidSessionKey = 0x1f,
    PersonaBanned = 0x20,
    InvalidPersona = 0x21,
    Banned = 0x2b,
    FieldInvalidChars = 0xc9,
    FieldTooShort = 0xca,
    FieldTooLong = 0xcb,
}
impl From<AuthenticationError> for BlazeError {
    fn from(value: AuthenticationError) -> Self {
        BlazeError(value as u16)
    }
}

/// Response type for some blaze error code
pub struct BlazeError(pub u16);

impl From<GlobalError> for BlazeError {
    fn from(value: GlobalError) -> Self {
        BlazeError(value as u16)
    }
}

pub trait CodedBlazeError {
    fn error_code(self) -> u16;
}

impl<T: CodedBlazeError> From<T> for BlazeError {
    fn from(value: T) -> Self {
        BlazeError(value.error_code())
    }
}

impl IntoPacketResponse for BlazeError {
    fn into_response(self, req: &Packet) -> Packet {
        Packet::error_empty(req, self.0)
    }
}
