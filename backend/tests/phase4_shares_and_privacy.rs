use chrono::NaiveDate;
use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;

use my_ties_api::{
    error::AppError,
    models::{
        auth::RegisterRequest,
        people::{ContactInfo, UpdatePersonRequest},
        shares::{
            ContributionStatus, CreateShareLinkRequest, ShareScope, SubmitContributionRequest,
        },
    },
    services::{auth as auth_service, people as people_service, shares as shares_service},
};

async fn setup_test_pool() -> sqlx::PgPool {
    let _ = dotenvy::dotenv();
    let url = std::env::var("TEST_DATABASE_URL").unwrap_or_else(|_| {
        "postgres://myties:myties_dev_password@localhost:5433/my_ties_test".to_string()
    });
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await
        .expect("Failed to connect to TEST_DATABASE_URL");
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations on test DB");
    pool
}

#[tokio::test]
#[ignore = "Requires running PostgreSQL at TEST_DATABASE_URL"]
async fn verifies_privacy_stripping_contribution_approval_and_revocation() {
    let pool = setup_test_pool().await;
    let suffix = Uuid::now_v7();

    let user_a = auth_service::register(
        &pool,
        RegisterRequest {
            email: format!("p4-alice-{suffix}@example.com"),
            password: "password123".to_string(),
            display_name: "Alice Rahman".to_string(),
        },
    )
    .await
    .unwrap();

    let user_b = auth_service::register(
        &pool,
        RegisterRequest {
            email: format!("p4-bob-{suffix}@example.com"),
            password: "password123".to_string(),
            display_name: "Bob Tan".to_string(),
        },
    )
    .await
    .unwrap();

    let alice_id = user_a.self_person_id.unwrap();

    // Add private notes & contact info to Alice
    people_service::update_person(
        &pool,
        user_a.id,
        alice_id,
        UpdatePersonRequest {
            bio: Some(Some("Top secret private note".to_string())),
            birth_date: Some(NaiveDate::from_ymd_opt(1994, 6, 14)),
            contact_info: Some(ContactInfo {
                email: Some("private-alice@example.com".to_string()),
                phone: Some("+6019999999".to_string()),
                social: Default::default(),
            }),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    // Tenant isolation: user B cannot create a share targeting user A's person
    let cross_share = shares_service::create_share_link(
        &pool,
        user_b.id,
        CreateShareLinkRequest {
            title: "Steal".to_string(),
            scope: ShareScope::FamilyBranch,
            root_person_id: Some(alice_id),
            circle_id: None,
            up_depth: None,
            down_depth: None,
            include_dates: None,
            allow_contributions: None,
            expires_in_days: None,
        },
    )
    .await;
    assert!(matches!(cross_share, Err(AppError::NotFound(_))));

    // Create a family branch share with dates hidden & contributions enabled
    let share = shares_service::create_share_link(
        &pool,
        user_a.id,
        CreateShareLinkRequest {
            title: "Rahman Family Branch".to_string(),
            scope: ShareScope::FamilyBranch,
            root_person_id: Some(alice_id),
            circle_id: None,
            up_depth: Some(3),
            down_depth: Some(3),
            include_dates: Some(false),
            allow_contributions: Some(true),
            expires_in_days: Some(30),
        },
    )
    .await
    .unwrap();

    // Public view strips bio, contact_info, and dates
    let public = shares_service::get_public_share(&pool, &share.token)
        .await
        .unwrap();
    assert_eq!(public.people.len(), 1);
    assert!(public.people[0].birth_date.is_none());
    let serialized = serde_json::to_string(&public).unwrap();
    assert!(!serialized.contains("Top secret private note"));
    assert!(!serialized.contains("private-alice@example.com"));
    assert!(!serialized.contains("+6019999999"));

    // Public visitor submits a suggested relative (Alice's mother)
    let contrib = shares_service::submit_contribution(
        &pool,
        &share.token,
        SubmitContributionRequest {
            contributor_name: "Cousin Nadia".to_string(),
            target_person_id: Some(alice_id),
            relation: Some("parent".to_string()),
            proposed_first_name: Some("Zainab".to_string()),
            proposed_last_name: Some("Rahman".to_string()),
            proposed_birth_date: NaiveDate::from_ymd_opt(1965, 3, 10),
            proposed_death_date: None,
            note: "Adding Auntie Zainab to the branch!".to_string(),
        },
    )
    .await
    .unwrap();
    assert_eq!(contrib.status, ContributionStatus::Pending);

    // Owner approves -> Zainab is created & linked as Alice's parent
    let approved = shares_service::approve_contribution(&pool, user_a.id, share.id, contrib.id)
        .await
        .unwrap();
    assert_eq!(approved.status, ContributionStatus::Approved);

    let detail = people_service::get_person_detail(&pool, user_a.id, alice_id)
        .await
        .unwrap();
    assert_eq!(detail.parents.len(), 1);
    assert_eq!(detail.parents[0].person.first_name, "Zainab");

    // Revoke share -> public view now returns 404
    shares_service::revoke_share_link(&pool, user_a.id, share.id)
        .await
        .unwrap();
    let after_revoke = shares_service::get_public_share(&pool, &share.token).await;
    assert!(matches!(after_revoke, Err(AppError::NotFound(_))));

    // Cleanup
    sqlx::query("DELETE FROM users WHERE id = ANY($1)")
        .bind([user_a.id, user_b.id])
        .execute(&pool)
        .await
        .unwrap();
}
