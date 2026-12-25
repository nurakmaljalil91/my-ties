use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Deserialize, ToSchema)]
pub struct RegisterRequest {
    #[schema(example = "alex@example.com")]
    pub email: String,
    #[schema(example = "s3cur3-p4ssw0rd")]
    pub password: String,
    #[schema(example = "Alex Rahman")]
    pub display_name: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginRequest {
    #[schema(example = "alex@example.com")]
    pub email: String,
    #[schema(example = "s3cur3-p4ssw0rd")]
    pub password: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AuthUserResponse {
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
    pub self_person_id: Option<Uuid>,
}
