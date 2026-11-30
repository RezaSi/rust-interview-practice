use std::collections::HashMap;
use std::fmt;

/// How long an authorization code can be exchanged, in seconds.
pub const CODE_LIFETIME: u64 = 600;
/// How long an access token is valid, in seconds.
pub const ACCESS_TOKEN_LIFETIME: u64 = 3_600;
/// How long a refresh token is valid, in seconds.
pub const REFRESH_TOKEN_LIFETIME: u64 = 30 * 24 * 3_600;

/// Produces the random strings used as codes and tokens.
pub trait TokenGenerator: fmt::Debug {
    fn generate(&mut self) -> String;
}

/// Predictable tokens ("tok-1", "tok-2", ...). Only for tests and demos: real
/// servers must use a cryptographically secure random source.
#[derive(Debug, Default)]
pub struct SequentialTokens {
    next: u64,
}

impl TokenGenerator for SequentialTokens {
    fn generate(&mut self) -> String {
        self.next += 1;
        format!("tok-{}", self.next)
    }
}

/// A registered client application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Client {
    pub id: String,
    pub secret: String,
    pub redirect_uris: Vec<String>,
    pub scopes: Vec<String>,
}

/// What the client sends to the authorization endpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorizeRequest {
    pub response_type: String,
    pub client_id: String,
    pub redirect_uri: String,
    pub scopes: Vec<String>,
    pub state: String,
    pub code_challenge: String,
    pub code_challenge_method: String,
}

/// What the server sends back to the client's redirect URI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorizationGrant {
    pub code: String,
    pub state: String,
}

/// What the client sends to the token endpoint to exchange a code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenRequest {
    pub client_id: String,
    pub client_secret: String,
    pub code: String,
    pub redirect_uri: String,
    pub code_verifier: String,
}

/// A successful token response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: String,
    /// Seconds until the access token expires.
    pub expires_in: u64,
    pub scopes: Vec<String>,
}

/// What the server knows about a valid access token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenInfo {
    pub client_id: String,
    pub user_id: String,
    pub scopes: Vec<String>,
    pub expires_at: u64,
}

/// OAuth2 errors, named after the error codes in RFC 6749.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OAuthError {
    /// A malformed request: missing PKCE, an unregistered redirect URI, ...
    InvalidRequest(String),
    /// Unknown client or wrong client secret.
    InvalidClient,
    /// The code or refresh token is invalid, expired, revoked or not yours.
    InvalidGrant(String),
    UnsupportedResponseType(String),
    /// A requested scope the client isn't allowed to ask for.
    InvalidScope(String),
    /// An unknown, expired or revoked access token.
    InvalidToken,
    /// A client with this id is already registered.
    ClientAlreadyExists(String),
}

impl OAuthError {
    /// The error code from the OAuth2 specs, like "invalid_grant".
    pub fn code(&self) -> &'static str {
        todo!("the RFC error code for {self:?}")
    }
}

impl fmt::Display for OAuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OAuthError::InvalidRequest(detail)
            | OAuthError::InvalidGrant(detail)
            | OAuthError::UnsupportedResponseType(detail)
            | OAuthError::InvalidScope(detail) => write!(f, "{}: {detail}", self.code()),
            OAuthError::ClientAlreadyExists(id) => write!(f, "{}: {id}", self.code()),
            OAuthError::InvalidClient | OAuthError::InvalidToken => write!(f, "{}", self.code()),
        }
    }
}

impl std::error::Error for OAuthError {}

/// The PKCE S256 challenge for a verifier: BASE64URL(SHA256(verifier)), without padding.
pub fn s256_challenge(verifier: &str) -> String {
    todo!("hash and encode {verifier:?}")
}

/// Whether `verifier` matches `challenge` under `method` ("S256" or "plain").
pub fn verify_pkce(verifier: &str, challenge: &str, method: &str) -> bool {
    todo!("check {verifier:?} against {challenge:?} with {method:?}")
}

/// An OAuth2 authorization server: the logic behind the /authorize, /token,
/// introspection and revocation endpoints, without the HTTP.
pub struct OAuthServer {
    tokens: Box<dyn TokenGenerator>,
    clients: HashMap<String, Client>,
}

impl OAuthServer {
    pub fn new(tokens: impl TokenGenerator + 'static) -> Self {
        Self {
            tokens: Box::new(tokens),
            clients: HashMap::new(),
        }
    }

    /// Registers a client application.
    pub fn register_client(&mut self, client: Client) -> Result<(), OAuthError> {
        todo!("register {client:?} next to {} clients", self.clients.len())
    }

    /// Handles a user's approval of an authorization request and issues a code.
    pub fn authorize(
        &mut self,
        request: &AuthorizeRequest,
        user_id: &str,
        now: u64,
    ) -> Result<AuthorizationGrant, OAuthError> {
        todo!(
            "authorize {request:?} for {user_id} at {now} using {:?}",
            self.tokens
        )
    }

    /// Exchanges an authorization code for an access token and a refresh token.
    pub fn exchange_code(
        &mut self,
        request: &TokenRequest,
        now: u64,
    ) -> Result<TokenResponse, OAuthError> {
        todo!("exchange {request:?} at {now}")
    }

    /// Exchanges a refresh token for a new access token and a new refresh token.
    pub fn refresh(
        &mut self,
        client_id: &str,
        client_secret: &str,
        refresh_token: &str,
        now: u64,
    ) -> Result<TokenResponse, OAuthError> {
        todo!("refresh {refresh_token} for {client_id} ({client_secret:?}) at {now}")
    }

    /// Introspects an access token.
    pub fn validate(&self, access_token: &str, now: u64) -> Result<TokenInfo, OAuthError> {
        todo!("validate {access_token} at {now}")
    }

    /// Revokes an access token or a refresh token. Unknown tokens are ignored.
    pub fn revoke(&mut self, token: &str) {
        todo!("revoke {token}")
    }
}
