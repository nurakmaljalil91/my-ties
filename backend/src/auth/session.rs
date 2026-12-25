use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use tower_sessions::Session;
use uuid::Uuid;

use crate::error::{AppError, AppResult};

const SESSION_USER_ID_KEY: &str = "user_id";

#[derive(Debug, Clone, Copy)]
pub struct AuthUser {
    pub user_id: Uuid,
}

impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let session = Session::from_request_parts(parts, state)
            .await
            .map_err(|_| AppError::Internal("Session layer is not configured.".to_string()))?;

        let user_id = session
            .get::<Uuid>(SESSION_USER_ID_KEY)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to read session: {e}")))?
            .ok_or_else(|| AppError::Unauthorized("Authentication required.".to_string()))?;

        Ok(Self { user_id })
    }
}

pub async fn set_session_user(session: &Session, user_id: Uuid) -> AppResult<()> {
    session
        .cycle_id()
        .await
        .map_err(|e| AppError::Internal(format!("Failed to cycle session ID: {e}")))?;
    session
        .insert(SESSION_USER_ID_KEY, user_id)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to persist session: {e}")))?;
    Ok(())
}

pub async fn clear_session(session: &Session) -> AppResult<()> {
    session
        .flush()
        .await
        .map_err(|e| AppError::Internal(format!("Failed to clear session: {e}")))?;
    Ok(())
}
