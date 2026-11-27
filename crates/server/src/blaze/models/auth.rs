use std::borrow::Cow;

use pocket_relay_desktop_services::models::users::{UserDto, UserId};
use tdf::{TdfDeserialize, TdfSerialize, TdfSerializer, TdfType, TdfTyped};

use crate::blaze::resources::entitlements::Entitlement;

/// Response to the client requesting a shared token
#[derive(TdfSerialize)]
pub struct GetAuthTokenResponse {
    /// The generated shared token
    #[tdf(tag = "AUTH")]
    pub token: String,
}

/// Dummy structure for the LegalDocsInfo response. None of the
/// values in this struct ever change.
pub struct LegalDocsInfo;

impl TdfSerialize for LegalDocsInfo {
    fn serialize<S: TdfSerializer>(&self, w: &mut S) {
        w.tag_zero(b"EAMC");
        w.tag_str_empty(b"LHST");
        w.tag_zero(b"PMC");
        w.tag_str_empty(b"PPUI");
        w.tag_str_empty(b"TSUI");
    }
}

/// Structure for legal content responses such as the Privacy Policy
/// and the terms and condition.
#[derive(TdfSerialize)]
pub struct LegalContent {
    /// The url path to the legal content (Prefix this value with https://tos.ea.com/legalapp/ to get the url)
    #[tdf(tag = "LDVC")]
    pub path: &'static str,
    /// Unknown value
    #[tdf(tag = "TCOL")]
    pub col: u16,
    /// The actual HTML content of the legal document
    #[tdf(tag = "TCOT")]
    pub content: Cow<'static, str>,
}

pub struct BlazeEntitlement<'a>(&'a Entitlement);

impl<'a> From<&'a Entitlement> for BlazeEntitlement<'a> {
    fn from(value: &'a Entitlement) -> Self {
        Self(value)
    }
}

impl TdfSerialize for BlazeEntitlement<'_> {
    fn serialize<S: TdfSerializer>(&self, w: &mut S) {
        let this = &self.0;
        w.tag_str_empty(b"DEVI");
        w.tag_str(b"GDAY", "2012-12-15T16:15Z");
        w.tag_str(b"GNAM", this.name);
        w.tag_u64(b"ID", this.id);
        w.tag_u8(b"ISCO", 0);
        w.tag_u8(b"PID", 0);
        w.tag_str(b"PJID", this.pjid);
        w.tag_u8(b"PRCA", this.prca);
        w.tag_str(b"PRID", this.prid);
        w.tag_u8(b"STAT", 1);
        w.tag_u8(b"STRC", 0);
        w.tag_str(b"TAG", this.tag);
        w.tag_str_empty(b"TDAY");
        w.tag_u8(b"TYPE", this.ty);
        w.tag_u8(b"UCNT", 0);
        w.tag_u8(b"VER", 0);
        w.tag_group_end();
    }
}

impl TdfTyped for BlazeEntitlement<'_> {
    const TYPE: TdfType = TdfType::Group;
}

/// Request for listing entitlements
#[derive(TdfDeserialize)]
pub struct ListEntitlements2Request {
    /// The entitlements tag
    #[tdf(tag = "ETAG")]
    pub tag: String,
}

/// Response of an entitlements list
#[derive(TdfSerialize)]
pub struct ListEntitlements2Response {
    #[tdf(tag = "NLST")]
    pub list: Vec<BlazeEntitlement<'static>>,
}

/// Structure for the persona response which contains details
/// about the current persona. Which in this case is just the
/// player details
pub struct PersonaResponse {
    pub user: UserDto,
}

impl TdfSerialize for PersonaResponse {
    fn serialize<S: tdf::TdfSerializer>(&self, w: &mut S) {
        w.tag_owned(b"BUID", self.user.id);
        w.tag_zero(b"FRST");
        w.tag_str(b"KEY", &format!("{:X}", self.user.id));
        w.tag_zero(b"LLOG");
        w.tag_str(b"MAIL", &self.user.email);
        w.tag_ref(
            b"PDTL",
            &Persona {
                id: self.user.id,
                username: self.user.username.clone(),
            },
        );
        w.tag_owned(b"UID", self.user.id);
    }
}

#[derive(TdfTyped)]
#[tdf(group)]
pub struct Persona {
    pub id: UserId,
    pub username: String,
}

impl TdfSerialize for Persona {
    fn serialize<S: TdfSerializer>(&self, w: &mut S) {
        w.tag_str(b"DSNM", &self.username);
        w.tag_zero(b"LAST");
        w.tag_u64(b"PID", self.id);
        w.tag_zero(b"STAS");
        w.tag_zero(b"XREF");
        w.tag_zero(b"XTYP");
        w.tag_group_end();
    }
}

/// Structure for the response to an authentication request.
pub struct AuthResponse {
    /// The authenticated player
    pub user: UserDto,
    /// The session token for the completed authentication
    pub session_token: String,
}

impl TdfSerialize for AuthResponse {
    fn serialize<S: tdf::TdfSerializer>(&self, w: &mut S) {
        w.tag_str_empty(b"LDHT");
        w.tag_zero(b"NTOS");
        w.tag_str(b"PCTK", &self.session_token); // PC Authentication Token

        w.tag_list_slice(
            b"PLST",
            &[Persona {
                id: self.user.id,
                username: self.user.username.clone(),
            }],
        );
        w.tag_str_empty(b"PRIV");
        w.tag_str(b"SKEY", &format!("{:X}", self.user.id));

        w.tag_zero(b"SPAM");
        w.tag_str_empty(b"THST");
        w.tag_str_empty(b"TSUI");
        w.tag_str_empty(b"TURI");

        w.tag_owned(b"UID", self.user.id);
    }
}

pub struct SilentAuthResponse {
    /// The authenticated player
    pub user: UserDto,
    /// The session token for the completed authentication
    pub session_token: String,
}

impl TdfSerialize for SilentAuthResponse {
    fn serialize<S: TdfSerializer>(&self, w: &mut S) {
        w.tag_zero(b"AGUP");

        w.tag_str_empty(b"LDHT");
        w.tag_zero(b"NTOS");
        w.tag_str(b"PCTK", &self.session_token); // PC Authentication Token

        w.tag_str_empty(b"PRIV");
        w.tag_ref(b"SESS", &AuthResponseSession { user: &self.user });

        w.tag_zero(b"SPAM");
        w.tag_str_empty(b"THST");
        w.tag_str_empty(b"TSUI");
        w.tag_str_empty(b"TURI");
    }
}

#[derive(TdfTyped)]
#[tdf(group)]
struct AuthResponseSession<'a> {
    user: &'a UserDto,
}

impl TdfSerialize for AuthResponseSession<'_> {
    fn serialize<S: TdfSerializer>(&self, w: &mut S) {
        w.tag_owned(b"BUID", self.user.id);
        w.tag_zero(b"FRST");
        w.tag_str(b"KEY", &format!("{:X}", self.user.id)); // Session Token
        w.tag_zero(b"LLOG");
        w.tag_str(b"MAIL", &self.user.email); // Player Email
        w.tag_ref(
            b"PDTL",
            &Persona {
                id: self.user.id,
                username: self.user.username.clone(),
            },
        );

        w.tag_owned(b"UID", self.user.id);
        w.tag_group_end();
    }
}
