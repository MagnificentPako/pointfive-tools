use reqwest::{Response, StatusCode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CredentialKind {
    PoeSession,
    /// The PointFive sign-in; what is stored is its refresh token.
    Session,
}

impl CredentialKind {
    /// The key this credential is stored under in bpl-config.txt
    pub fn config_key(self) -> &'static str {
        match self {
            CredentialKind::PoeSession => "POESESSID",
            CredentialKind::Session => "PF_REFRESH_TOKEN",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            CredentialKind::PoeSession => "PoE Session ID",
            CredentialKind::Session => "PointFive sign-in",
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ToolError {
    /// A credential is missing or was rejected. Ends the run so it can be replaced.
    #[error("{message}")]
    Credential {
        kind: CredentialKind,
        message: String,
    },
    /// Retrying on the next interval would make things worse, e.g. when rate limited.
    #[error("{0}")]
    Fatal(String),
    #[error("{0}")]
    Other(String),
}

impl ToolError {
    pub fn credential(kind: CredentialKind, message: impl Into<String>) -> Self {
        ToolError::Credential {
            kind,
            message: message.into(),
        }
    }

    pub fn context(self, context: &str) -> Self {
        match self {
            ToolError::Credential { kind, message } => ToolError::Credential {
                kind,
                message: format!("{context}: {message}"),
            },
            ToolError::Fatal(message) => ToolError::Fatal(format!("{context}: {message}")),
            ToolError::Other(message) => ToolError::Other(format!("{context}: {message}")),
        }
    }
}

impl From<reqwest::Error> for ToolError {
    fn from(error: reqwest::Error) -> Self {
        ToolError::Other(error.to_string())
    }
}

impl From<serde_json::Error> for ToolError {
    fn from(error: serde_json::Error) -> Self {
        ToolError::Other(error.to_string())
    }
}

/// Fails on non-2xx BPL responses. 401 means the sign-in is no longer good; 403
/// is the backend saying this person may not do that, which signing in again
/// would not fix.
pub fn check_bpl_response(response: Response) -> Result<Response, ToolError> {
    let status = response.status();
    if status == StatusCode::UNAUTHORIZED {
        return Err(ToolError::credential(
            CredentialKind::Session,
            "HttpStatusCode: 401 (sign-in expired or invalid)",
        ));
    }
    if status == StatusCode::FORBIDDEN {
        return Err(ToolError::Fatal(
            "HttpStatusCode: 403 (you are not a Team Leader of the Team this guild is registered to)"
                .to_string(),
        ));
    }
    if !status.is_success() {
        return Err(ToolError::Other(format!(
            "HttpStatusCode: {} from BPL backend",
            status.as_u16()
        )));
    }
    Ok(response)
}
