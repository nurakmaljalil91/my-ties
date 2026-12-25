use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::password::{hash_password, verify_password},
    db::users,
    error::{AppError, AppResult},
    models::auth::{AuthUserResponse, LoginRequest, RegisterRequest},
};

const MIN_PASSWORD_LEN: usize = 8;

pub async fn register(pool: &PgPool, req: RegisterRequest) -> AppResult<AuthUserResponse> {
    let email = normalize_and_validate_email(&req.email)?;
    let display_name = req.display_name.trim();
    if display_name.is_empty() {
        return Err(AppError::validation_field(
            "display_name",
            "Display name is required.",
        ));
    }
    if req.password.len() < MIN_PASSWORD_LEN {
        return Err(AppError::validation_field(
            "password",
            format!("Password must be at least {MIN_PASSWORD_LEN} characters long."),
        ));
    }

    let password_hash = hash_password(&req.password)?;
    let (first_name, last_name) = split_display_name(display_name);

    let created = users::create_user_with_self_person(
        pool,
        &email,
        &password_hash,
        display_name,
        &first_name,
        last_name.as_deref(),
    )
    .await?;

    Ok(AuthUserResponse {
        id: created.user.id,
        email: created.user.email,
        display_name: created.user.display_name,
        self_person_id: created.self_person_id,
    })
}

pub async fn login(pool: &PgPool, req: LoginRequest) -> AppResult<AuthUserResponse> {
    let email = normalize_and_validate_email(&req.email)?;

    let user = users::find_user_by_email(pool, &email)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Invalid email or password.".to_string()))?;

    let valid = verify_password(&req.password, &user.password_hash)?;
    if !valid {
        return Err(AppError::Unauthorized(
            "Invalid email or password.".to_string(),
        ));
    }

    let self_person_id = users::find_self_person_id(pool, user.id).await?;

    Ok(AuthUserResponse {
        id: user.id,
        email: user.email,
        display_name: user.display_name,
        self_person_id,
    })
}

pub async fn get_me(pool: &PgPool, user_id: Uuid) -> AppResult<AuthUserResponse> {
    let found = users::find_user_with_self_by_id(pool, user_id)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Session user no longer exists.".to_string()))?;

    Ok(AuthUserResponse {
        id: found.user.id,
        email: found.user.email,
        display_name: found.user.display_name,
        self_person_id: found.self_person_id,
    })
}

fn normalize_and_validate_email(raw: &str) -> AppResult<String> {
    let email = raw.trim().to_lowercase();
    let Some((local, domain)) = email.split_once('@') else {
        return Err(AppError::validation_field(
            "email",
            "Please provide a valid email address.",
        ));
    };
    if local.is_empty() || domain.is_empty() || !domain.contains('.') || email.contains(' ') {
        return Err(AppError::validation_field(
            "email",
            "Please provide a valid email address.",
        ));
    }
    Ok(email)
}

fn split_display_name(display_name: &str) -> (String, Option<String>) {
    let mut parts = display_name.split_whitespace();
    let first = parts.next().unwrap_or(display_name).to_string();
    let rest: Vec<&str> = parts.collect();
    if rest.is_empty() {
        (first, None)
    } else {
        (first, Some(rest.join(" ")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_valid_emails() {
        assert_eq!(
            normalize_and_validate_email("  Alex@Example.COM ").unwrap(),
            "alex@example.com"
        );
        assert!(normalize_and_validate_email("not-an-email").is_err());
        assert!(normalize_and_validate_email("alex@localhost").is_err());
    }

    #[test]
    fn splits_display_name_into_first_and_last() {
        assert_eq!(
            split_display_name("Alex Rahman"),
            ("Alex".to_string(), Some("Rahman".to_string()))
        );
        assert_eq!(
            split_display_name("Amina binti Salleh"),
            ("Amina".to_string(), Some("binti Salleh".to_string()))
        );
        assert_eq!(split_display_name("Mina"), ("Mina".to_string(), None));
    }
}
