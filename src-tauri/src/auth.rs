//! Signing in to PointFive's Supabase with Discord, the way the website does
//! (PKCE), but through a one-shot loopback server instead of a page route.
//! What is stored is the refresh token; access tokens live for an hour and are
//! renewed here, so a continuous run outlasts them.

use crate::config::Credentials;
use crate::error::{CredentialKind, ToolError};
use crate::http::{SUPABASE_KEY, SUPABASE_URL};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use reqwest::{Client, StatusCode, Url};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::Mutex;

/// Renew this long before the access token runs out.
const REFRESH_MARGIN: Duration = Duration::from_secs(60);
const SIGN_IN_TIMEOUT: Duration = Duration::from_secs(5 * 60);

#[derive(Debug, Deserialize)]
struct Tokens {
    access_token: String,
    refresh_token: String,
    expires_in: u64,
}

/// The current access token and when it stops being good.
#[derive(Default)]
pub struct Auth {
    access: Mutex<Option<(String, Instant)>>,
}

impl Auth {
    /// A token the backend will accept, renewed from the stored refresh token
    /// when needed. The lock is held across the renewal: refresh tokens rotate,
    /// so two renewals at once would spend the same one twice.
    pub async fn access_token(
        &self,
        http: &Client,
        credentials: &Credentials,
    ) -> Result<String, ToolError> {
        let mut access = self.access.lock().await;
        if let Some((token, expires_at)) = access.as_ref()
            && Instant::now() + REFRESH_MARGIN < *expires_at
        {
            return Ok(token.clone());
        }
        let refresh_token = credentials.get(CredentialKind::Session).ok_or_else(|| {
            ToolError::credential(CredentialKind::Session, "You are not signed in")
        })?;
        let tokens = token_request(
            http,
            "refresh_token",
            serde_json::json!({ "refresh_token": refresh_token }),
        )
        .await
        .map_err(|message| {
            ToolError::credential(
                CredentialKind::Session,
                format!("Your sign-in has expired: {message}"),
            )
        })?;
        remember(&mut access, credentials, &tokens).map_err(ToolError::Other)?;
        Ok(tokens.access_token)
    }

    /// Opens Discord sign-in in the browser and waits for it to come back.
    pub async fn sign_in(
        &self,
        http: &Client,
        credentials: &Credentials,
        open: impl FnOnce(&str) -> Result<(), String>,
    ) -> Result<(), String> {
        if SUPABASE_KEY.is_empty() {
            return Err("This build has no POINTFIVE_SUPABASE_KEY, so it cannot sign in".into());
        }
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .map_err(|error| format!("could not listen for the sign-in: {error}"))?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        let verifier = random_verifier()?;
        open(&authorize_url(
            &format!("http://127.0.0.1:{port}/callback"),
            &pkce_challenge(&verifier),
        ))?;

        let code = tokio::time::timeout(SIGN_IN_TIMEOUT, wait_for_code(&listener))
            .await
            .map_err(|_| "Sign-in timed out, try again".to_string())??;
        let tokens = token_request(
            http,
            "pkce",
            serde_json::json!({ "auth_code": code, "code_verifier": verifier }),
        )
        .await?;
        remember(&mut *self.access.lock().await, credentials, &tokens)
    }
}

fn remember(
    access: &mut Option<(String, Instant)>,
    credentials: &Credentials,
    tokens: &Tokens,
) -> Result<(), String> {
    credentials.save(CredentialKind::Session, &tokens.refresh_token)?;
    *access = Some((
        tokens.access_token.clone(),
        Instant::now() + Duration::from_secs(tokens.expires_in),
    ));
    Ok(())
}

async fn token_request(
    http: &Client,
    grant_type: &str,
    body: serde_json::Value,
) -> Result<Tokens, String> {
    let response = http
        .post(format!("{SUPABASE_URL}/auth/v1/token"))
        .query(&[("grant_type", grant_type)])
        .header("apikey", SUPABASE_KEY)
        .json(&body)
        .send()
        .await
        .map_err(|error| error.to_string())?;
    let status = response.status();
    if status != StatusCode::OK {
        let text = response.text().await.unwrap_or_default();
        return Err(format!("HttpStatusCode: {} {text}", status.as_u16()));
    }
    response.json().await.map_err(|error| error.to_string())
}

fn random_verifier() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|error| error.to_string())?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

fn pkce_challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

fn authorize_url(redirect_to: &str, challenge: &str) -> String {
    Url::parse_with_params(
        &format!("{SUPABASE_URL}/auth/v1/authorize"),
        [
            ("provider", "discord"),
            ("redirect_to", redirect_to),
            ("code_challenge", challenge),
            ("code_challenge_method", "s256"),
        ],
    )
    .expect("the Supabase URL is valid")
    .to_string()
}

/// Serves the browser's way back until it brings a code, ignoring strays such
/// as a favicon request.
async fn wait_for_code(listener: &TcpListener) -> Result<String, String> {
    loop {
        let (mut stream, _) = listener.accept().await.map_err(|e| e.to_string())?;
        let mut buffer = [0u8; 4096];
        let read = stream.read(&mut buffer).await.unwrap_or(0);
        let outcome = code_from_request(&String::from_utf8_lossy(&buffer[..read]));
        let page = match &outcome {
            Some(Ok(_)) => "Signed in. You can close this tab and go back to BPL Tools.",
            Some(Err(_)) => "Sign-in failed. Go back to BPL Tools for details.",
            None => "",
        };
        let response = format!(
            "HTTP/1.1 {} OK\r\nContent-Type: text/plain; charset=utf-8\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{page}",
            if outcome.is_some() { 200 } else { 404 },
            page.len()
        );
        let _ = stream.write_all(response.as_bytes()).await;
        if let Some(outcome) = outcome {
            return outcome;
        }
    }
}

/// The sign-in result in a request to /callback; None for any other request.
fn code_from_request(request: &str) -> Option<Result<String, String>> {
    let target = request.lines().next()?.split_whitespace().nth(1)?;
    let url = Url::parse(&format!("http://127.0.0.1{target}")).ok()?;
    if url.path() != "/callback" {
        return None;
    }
    let param = |name: &str| {
        url.query_pairs()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
    };
    Some(match (param("code"), param("error_description")) {
        (Some(code), _) => Ok(code),
        (None, Some(error)) => Err(error),
        (None, None) => Err("the sign-in came back without a code".to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn challenge_matches_the_rfc_7636_example() {
        assert_eq!(
            pkce_challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn reads_the_code_from_the_callback() {
        let request = "GET /callback?code=abc%20d HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n";
        assert_eq!(code_from_request(request), Some(Ok("abc d".to_string())));
    }

    #[test]
    fn reports_a_declined_sign_in_and_ignores_strays() {
        let declined = "GET /callback?error=access_denied&error_description=Access+denied HTTP/1.1";
        assert_eq!(
            code_from_request(declined),
            Some(Err("Access denied".to_string()))
        );
        assert_eq!(code_from_request("GET /favicon.ico HTTP/1.1"), None);
    }

    #[test]
    fn authorize_url_asks_for_discord_with_the_loopback_redirect() {
        let url = Url::parse(&authorize_url("http://127.0.0.1:9/callback", "c")).unwrap();
        let get = |name: &str| url.query_pairs().find(|(k, _)| k == name).unwrap().1.into_owned();
        assert_eq!(get("provider"), "discord");
        assert_eq!(get("redirect_to"), "http://127.0.0.1:9/callback");
        assert_eq!(get("code_challenge_method"), "s256");
    }
}
