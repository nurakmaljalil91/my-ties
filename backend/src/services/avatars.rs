use std::path::{Path, PathBuf};

use chrono::Utc;
use sqlx::PgPool;
use tokio::fs;
use uuid::Uuid;

use crate::{
    db::people as people_db,
    error::{AppError, AppResult},
    models::people::Person,
};

pub const MAX_AVATAR_BYTES: usize = 5 * 1024 * 1024; // 5 MiB

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetectedImage {
    pub ext: &'static str,
    pub content_type: &'static str,
}

/// Sniffs magic bytes for PNG, JPEG, WebP, or GIF images.
pub fn detect_image_type(bytes: &[u8]) -> Option<DetectedImage> {
    if bytes.len() >= 8 && bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Some(DetectedImage {
            ext: "png",
            content_type: "image/png",
        });
    }
    if bytes.len() >= 3 && bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some(DetectedImage {
            ext: "jpg",
            content_type: "image/jpeg",
        });
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some(DetectedImage {
            ext: "webp",
            content_type: "image/webp",
        });
    }
    if bytes.len() >= 6 && (bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a")) {
        return Some(DetectedImage {
            ext: "gif",
            content_type: "image/gif",
        });
    }
    None
}

fn owner_avatar_dir(upload_dir: &Path, owner_id: Uuid) -> PathBuf {
    upload_dir.join("avatars").join(owner_id.to_string())
}

async fn find_avatar_file(upload_dir: &Path, owner_id: Uuid, person_id: Uuid) -> Option<PathBuf> {
    let dir = owner_avatar_dir(upload_dir, owner_id);
    for ext in ["png", "jpg", "webp", "gif"] {
        let candidate = dir.join(format!("{person_id}.{ext}"));
        if fs::try_exists(&candidate).await.unwrap_or(false) {
            return Some(candidate);
        }
    }
    None
}

async fn remove_existing_avatars(upload_dir: &Path, owner_id: Uuid, person_id: Uuid) {
    let dir = owner_avatar_dir(upload_dir, owner_id);
    for ext in ["png", "jpg", "webp", "gif"] {
        let candidate = dir.join(format!("{person_id}.{ext}"));
        let _ = fs::remove_file(&candidate).await;
    }
}

pub async fn upload_avatar(
    pool: &PgPool,
    upload_dir: &Path,
    owner_id: Uuid,
    person_id: Uuid,
    bytes: &[u8],
) -> AppResult<Person> {
    if people_db::get_person(pool, owner_id, person_id)
        .await?
        .is_none()
    {
        return Err(AppError::NotFound("Person not found.".to_string()));
    }

    if bytes.is_empty() {
        return Err(AppError::validation("Avatar file cannot be empty."));
    }
    if bytes.len() > MAX_AVATAR_BYTES {
        return Err(AppError::validation(
            "Avatar image must be 5 MB or smaller.",
        ));
    }

    let img = detect_image_type(bytes).ok_or_else(|| {
        AppError::validation("Unsupported image format. Upload PNG, JPEG, WebP, or GIF.")
    })?;

    let dir = owner_avatar_dir(upload_dir, owner_id);
    fs::create_dir_all(&dir)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to create avatar directory: {e}")))?;

    remove_existing_avatars(upload_dir, owner_id, person_id).await;

    let file_path = dir.join(format!("{person_id}.{}", img.ext));
    fs::write(&file_path, bytes)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to write avatar file: {e}")))?;

    let cache_bust = Utc::now().timestamp_millis();
    let avatar_url = format!("/api/v1/people/{person_id}/avatar?v={cache_bust}");

    people_db::set_avatar_url(pool, owner_id, person_id, Some(&avatar_url))
        .await?
        .ok_or_else(|| AppError::NotFound("Person not found.".to_string()))
}

pub async fn read_avatar(
    pool: &PgPool,
    upload_dir: &Path,
    owner_id: Uuid,
    person_id: Uuid,
) -> AppResult<(Vec<u8>, &'static str)> {
    if people_db::get_person(pool, owner_id, person_id)
        .await?
        .is_none()
    {
        return Err(AppError::NotFound("Person not found.".to_string()));
    }

    let path = find_avatar_file(upload_dir, owner_id, person_id)
        .await
        .ok_or_else(|| AppError::NotFound("Avatar not found.".to_string()))?;

    let bytes = fs::read(&path)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to read avatar file: {e}")))?;
    let content_type = detect_image_type(&bytes)
        .map(|d| d.content_type)
        .unwrap_or("application/octet-stream");

    Ok((bytes, content_type))
}

pub async fn delete_avatar(
    pool: &PgPool,
    upload_dir: &Path,
    owner_id: Uuid,
    person_id: Uuid,
) -> AppResult<Person> {
    if people_db::get_person(pool, owner_id, person_id)
        .await?
        .is_none()
    {
        return Err(AppError::NotFound("Person not found.".to_string()));
    }

    remove_existing_avatars(upload_dir, owner_id, person_id).await;

    people_db::set_avatar_url(pool, owner_id, person_id, None)
        .await?
        .ok_or_else(|| AppError::NotFound("Person not found.".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sniffs_supported_image_magic_bytes_and_rejects_invalid_data() {
        let png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00];
        let jpg = [0xFF, 0xD8, 0xFF, 0xE0];
        let webp = b"RIFF\x00\x00\x00\x00WEBP";
        let gif = b"GIF89a\x01\x00";
        let html = b"<html><script>alert(1)</script></html>";

        assert_eq!(detect_image_type(&png).unwrap().content_type, "image/png");
        assert_eq!(detect_image_type(&jpg).unwrap().content_type, "image/jpeg");
        assert_eq!(detect_image_type(webp).unwrap().content_type, "image/webp");
        assert_eq!(detect_image_type(gif).unwrap().content_type, "image/gif");
        assert!(detect_image_type(html).is_none());
    }
}
