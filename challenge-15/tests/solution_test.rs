use challenge_15::{
    ACCESS_TOKEN_LIFETIME, AuthorizeRequest, CODE_LIFETIME, Client, OAuthError, OAuthServer,
    REFRESH_TOKEN_LIFETIME, SequentialTokens, TokenRequest, TokenResponse, s256_challenge,
    verify_pkce,
};

const NOW: u64 = 1_700_000_000;
const REDIRECT: &str = "https://app.example.com/callback";

// The example from RFC 7636, appendix B.
const VERIFIER: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
const CHALLENGE: &str = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";

fn client(id: &str, secret: &str) -> Client {
    Client {
        id: id.to_string(),
        secret: secret.to_string(),
        redirect_uris: vec![REDIRECT.to_string(), "http://localhost:8080/cb".to_string()],
        scopes: vec!["read".to_string(), "write".to_string()],
    }
}

fn server() -> OAuthServer {
    let mut server = OAuthServer::new(SequentialTokens::default());
    server.register_client(client("app", "app-secret")).unwrap();
    server
}

fn authorize_request() -> AuthorizeRequest {
    AuthorizeRequest {
        response_type: "code".to_string(),
        client_id: "app".to_string(),
        redirect_uri: REDIRECT.to_string(),
        scopes: vec!["read".to_string()],
        state: "xyz".to_string(),
        code_challenge: CHALLENGE.to_string(),
        code_challenge_method: "S256".to_string(),
    }
}

fn token_request(code: &str) -> TokenRequest {
    TokenRequest {
        client_id: "app".to_string(),
        client_secret: "app-secret".to_string(),
        code: code.to_string(),
        redirect_uri: REDIRECT.to_string(),
        code_verifier: VERIFIER.to_string(),
    }
}

/// Authorizes at NOW and exchanges the code ten seconds later.
fn login(server: &mut OAuthServer) -> TokenResponse {
    let grant = server
        .authorize(&authorize_request(), "user-42", NOW)
        .expect("authorization should succeed");
    server
        .exchange_code(&token_request(&grant.code), NOW + 10)
        .expect("the code exchange should succeed")
}

fn error_code<T: std::fmt::Debug>(result: Result<T, OAuthError>) -> &'static str {
    result.expect_err("expected an OAuth error").code()
}

#[test]
fn s256_matches_the_rfc_example() {
    assert_eq!(s256_challenge(VERIFIER), CHALLENGE);
}

#[test]
fn verify_pkce_supports_s256_and_plain_only() {
    assert!(verify_pkce(VERIFIER, CHALLENGE, "S256"));
    assert!(!verify_pkce("not-the-verifier", CHALLENGE, "S256"));
    assert!(verify_pkce("same-value", "same-value", "plain"));
    assert!(!verify_pkce("one", "another", "plain"));
    assert!(!verify_pkce(VERIFIER, CHALLENGE, "S512"));
    assert!(
        !verify_pkce(VERIFIER, CHALLENGE, "s256"),
        "method names are case-sensitive"
    );
}

#[test]
fn a_client_id_can_only_be_registered_once() {
    let mut server = server();

    let result = server.register_client(client("app", "another-secret"));

    assert_eq!(
        result,
        Err(OAuthError::ClientAlreadyExists("app".to_string()))
    );
}

#[test]
fn authorize_issues_a_code_and_echoes_the_state() {
    let mut server = server();

    let grant = server
        .authorize(&authorize_request(), "user-42", NOW)
        .unwrap();

    assert_eq!(grant.state, "xyz");
    assert!(!grant.code.is_empty());
}

#[test]
fn authorize_rejects_an_unknown_client() {
    let mut request = authorize_request();
    request.client_id = "stranger".to_string();

    assert_eq!(
        server().authorize(&request, "user-42", NOW),
        Err(OAuthError::InvalidClient)
    );
}

#[test]
fn redirect_uris_must_match_exactly() {
    for uri in [
        "https://evil.example.com/callback",
        "https://app.example.com/callback/extra",
        "https://app.example.com/Callback",
    ] {
        let mut request = authorize_request();
        request.redirect_uri = uri.to_string();
        assert_eq!(
            error_code(server().authorize(&request, "user-42", NOW)),
            "invalid_request",
            "{uri} isn't registered"
        );
    }
}

#[test]
fn only_the_code_response_type_is_supported() {
    let mut request = authorize_request();
    request.response_type = "token".to_string();

    assert_eq!(
        error_code(server().authorize(&request, "user-42", NOW)),
        "unsupported_response_type"
    );
}

#[test]
fn clients_can_only_ask_for_their_own_scopes() {
    let mut request = authorize_request();
    request.scopes = vec!["read".to_string(), "admin".to_string()];

    assert_eq!(
        error_code(server().authorize(&request, "user-42", NOW)),
        "invalid_scope"
    );
}

#[test]
fn pkce_is_required() {
    let mut missing = authorize_request();
    missing.code_challenge = String::new();
    let mut unknown_method = authorize_request();
    unknown_method.code_challenge_method = "S512".to_string();

    assert_eq!(
        error_code(server().authorize(&missing, "user-42", NOW)),
        "invalid_request"
    );
    assert_eq!(
        error_code(server().authorize(&unknown_method, "user-42", NOW)),
        "invalid_request"
    );
}

#[test]
fn exchanging_a_code_returns_tokens() {
    let mut server = server();

    let tokens = login(&mut server);

    assert_eq!(tokens.expires_in, ACCESS_TOKEN_LIFETIME);
    assert_eq!(tokens.scopes, ["read"]);
    assert!(!tokens.access_token.is_empty() && !tokens.refresh_token.is_empty());
    assert_ne!(tokens.access_token, tokens.refresh_token);
}

#[test]
fn an_empty_scope_list_means_every_scope_of_the_client() {
    let mut server = server();
    let mut request = authorize_request();
    request.scopes = vec![];

    let grant = server.authorize(&request, "user-42", NOW).unwrap();
    let tokens = server
        .exchange_code(&token_request(&grant.code), NOW)
        .unwrap();

    assert_eq!(tokens.scopes, ["read", "write"]);
}

#[test]
fn the_token_endpoint_authenticates_the_client() {
    let mut server = server();
    let grant = server
        .authorize(&authorize_request(), "user-42", NOW)
        .unwrap();

    let mut wrong_secret = token_request(&grant.code);
    wrong_secret.client_secret = "guess".to_string();
    let mut unknown_client = token_request(&grant.code);
    unknown_client.client_id = "stranger".to_string();

    assert_eq!(
        server.exchange_code(&wrong_secret, NOW),
        Err(OAuthError::InvalidClient)
    );
    assert_eq!(
        server.exchange_code(&unknown_client, NOW),
        Err(OAuthError::InvalidClient)
    );
    assert!(
        server
            .exchange_code(&token_request(&grant.code), NOW)
            .is_ok(),
        "failed attempts don't use up the code"
    );
}

#[test]
fn a_wrong_code_verifier_is_rejected() {
    let mut server = server();
    let grant = server
        .authorize(&authorize_request(), "user-42", NOW)
        .unwrap();
    let mut request = token_request(&grant.code);
    request.code_verifier = "intercepted-code-without-the-verifier".to_string();

    assert_eq!(
        error_code(server.exchange_code(&request, NOW)),
        "invalid_grant"
    );
}

#[test]
fn the_redirect_uri_must_match_the_one_used_to_authorize() {
    let mut server = server();
    let grant = server
        .authorize(&authorize_request(), "user-42", NOW)
        .unwrap();
    let mut request = token_request(&grant.code);
    request.redirect_uri = "http://localhost:8080/cb".to_string();

    assert_eq!(
        error_code(server.exchange_code(&request, NOW)),
        "invalid_grant"
    );
}

#[test]
fn a_code_only_works_for_the_client_it_was_issued_to() {
    let mut server = server();
    server
        .register_client(client("other", "other-secret"))
        .unwrap();
    let grant = server
        .authorize(&authorize_request(), "user-42", NOW)
        .unwrap();

    let mut request = token_request(&grant.code);
    request.client_id = "other".to_string();
    request.client_secret = "other-secret".to_string();

    assert_eq!(
        error_code(server.exchange_code(&request, NOW)),
        "invalid_grant"
    );
}

#[test]
fn codes_expire() {
    let mut late = server();
    let grant = late
        .authorize(&authorize_request(), "user-42", NOW)
        .unwrap();
    assert_eq!(
        error_code(late.exchange_code(&token_request(&grant.code), NOW + CODE_LIFETIME)),
        "invalid_grant"
    );

    let mut just_in_time = server();
    let grant = just_in_time
        .authorize(&authorize_request(), "user-42", NOW)
        .unwrap();
    assert!(
        just_in_time
            .exchange_code(&token_request(&grant.code), NOW + CODE_LIFETIME - 1)
            .is_ok()
    );
}

#[test]
fn reusing_a_code_fails_and_revokes_what_it_issued() {
    let mut server = server();
    let grant = server
        .authorize(&authorize_request(), "user-42", NOW)
        .unwrap();
    let tokens = server
        .exchange_code(&token_request(&grant.code), NOW)
        .unwrap();

    let second_attempt = server.exchange_code(&token_request(&grant.code), NOW + 1);

    assert_eq!(error_code(second_attempt), "invalid_grant");
    assert_eq!(
        server.validate(&tokens.access_token, NOW + 2),
        Err(OAuthError::InvalidToken),
        "a reused code may mean it leaked, so the tokens it produced are revoked"
    );
    assert_eq!(
        error_code(server.refresh("app", "app-secret", &tokens.refresh_token, NOW + 2)),
        "invalid_grant"
    );
}

#[test]
fn validate_describes_the_token() {
    let mut server = server();
    let tokens = login(&mut server);

    let info = server.validate(&tokens.access_token, NOW + 100).unwrap();

    assert_eq!(info.client_id, "app");
    assert_eq!(info.user_id, "user-42");
    assert_eq!(info.scopes, ["read"]);
    assert_eq!(info.expires_at, NOW + 10 + ACCESS_TOKEN_LIFETIME);
}

#[test]
fn access_tokens_expire() {
    let mut server = server();
    let tokens = login(&mut server);
    let expires_at = NOW + 10 + ACCESS_TOKEN_LIFETIME;

    assert!(
        server
            .validate(&tokens.access_token, expires_at - 1)
            .is_ok()
    );
    assert_eq!(
        server.validate(&tokens.access_token, expires_at),
        Err(OAuthError::InvalidToken)
    );
}

#[test]
fn unknown_tokens_are_invalid() {
    let mut server = server();
    let tokens = login(&mut server);

    assert_eq!(
        server.validate("made-up", NOW),
        Err(OAuthError::InvalidToken)
    );
    assert_eq!(
        server.validate(&tokens.refresh_token, NOW + 20),
        Err(OAuthError::InvalidToken),
        "a refresh token is not an access token"
    );
}

#[test]
fn refresh_rotates_the_refresh_token() {
    let mut server = server();
    let old = login(&mut server);

    let new = server
        .refresh("app", "app-secret", &old.refresh_token, NOW + 100)
        .unwrap();

    assert_ne!(new.access_token, old.access_token);
    assert_ne!(new.refresh_token, old.refresh_token);
    assert_eq!(new.scopes, ["read"]);
    assert_eq!(
        server
            .validate(&new.access_token, NOW + 101)
            .unwrap()
            .expires_at,
        NOW + 100 + ACCESS_TOKEN_LIFETIME
    );
    assert!(
        server.validate(&old.access_token, NOW + 101).is_ok(),
        "the old access token stays valid until it expires"
    );
}

#[test]
fn reusing_a_rotated_refresh_token_revokes_the_grant() {
    let mut server = server();
    let old = login(&mut server);
    let new = server
        .refresh("app", "app-secret", &old.refresh_token, NOW + 100)
        .unwrap();

    let replay = server.refresh("app", "app-secret", &old.refresh_token, NOW + 200);

    assert_eq!(error_code(replay), "invalid_grant");
    assert_eq!(
        server.validate(&new.access_token, NOW + 201),
        Err(OAuthError::InvalidToken)
    );
    assert_eq!(
        error_code(server.refresh("app", "app-secret", &new.refresh_token, NOW + 202)),
        "invalid_grant"
    );
}

#[test]
fn refresh_checks_the_client() {
    let mut server = server();
    server
        .register_client(client("other", "other-secret"))
        .unwrap();
    let tokens = login(&mut server);

    assert_eq!(
        server.refresh("app", "wrong", &tokens.refresh_token, NOW + 50),
        Err(OAuthError::InvalidClient)
    );
    assert_eq!(
        error_code(server.refresh("other", "other-secret", &tokens.refresh_token, NOW + 50)),
        "invalid_grant"
    );
    assert!(
        server
            .refresh("app", "app-secret", &tokens.refresh_token, NOW + 50)
            .is_ok()
    );
}

#[test]
fn refresh_tokens_expire() {
    let mut server = server();
    let tokens = login(&mut server);

    let result = server.refresh(
        "app",
        "app-secret",
        &tokens.refresh_token,
        NOW + 10 + REFRESH_TOKEN_LIFETIME,
    );

    assert_eq!(error_code(result), "invalid_grant");
}

#[test]
fn revoking_an_access_token() {
    let mut server = server();
    let tokens = login(&mut server);

    server.revoke(&tokens.access_token);

    assert_eq!(
        server.validate(&tokens.access_token, NOW + 20),
        Err(OAuthError::InvalidToken)
    );
    assert!(
        server
            .refresh("app", "app-secret", &tokens.refresh_token, NOW + 20)
            .is_ok(),
        "revoking an access token leaves the refresh token alone"
    );
}

#[test]
fn revoking_a_refresh_token_revokes_the_whole_grant() {
    let mut server = server();
    let tokens = login(&mut server);

    server.revoke(&tokens.refresh_token);

    assert_eq!(
        server.validate(&tokens.access_token, NOW + 20),
        Err(OAuthError::InvalidToken)
    );
    assert_eq!(
        error_code(server.refresh("app", "app-secret", &tokens.refresh_token, NOW + 20)),
        "invalid_grant"
    );
}

#[test]
fn revoking_an_unknown_token_is_harmless() {
    let mut server = server();
    let tokens = login(&mut server);

    server.revoke("never-issued");

    assert!(server.validate(&tokens.access_token, NOW + 20).is_ok());
}

#[test]
fn error_codes_follow_the_spec() {
    let cases = [
        (OAuthError::InvalidRequest("x".into()), "invalid_request"),
        (OAuthError::InvalidClient, "invalid_client"),
        (OAuthError::InvalidGrant("x".into()), "invalid_grant"),
        (
            OAuthError::UnsupportedResponseType("x".into()),
            "unsupported_response_type",
        ),
        (OAuthError::InvalidScope("x".into()), "invalid_scope"),
        (OAuthError::InvalidToken, "invalid_token"),
        (
            OAuthError::ClientAlreadyExists("x".into()),
            "client_already_exists",
        ),
    ];
    for (error, code) in cases {
        assert_eq!(error.code(), code);
    }
    assert_eq!(
        OAuthError::InvalidGrant("code expired".into()).to_string(),
        "invalid_grant: code expired"
    );
}
