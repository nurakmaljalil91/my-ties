use chrono::NaiveDate;
use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;

use my_ties_api::{
    error::AppError,
    models::{
        auth::RegisterRequest,
        circles::{AddCircleMembersRequest, CreateCircleRequest},
        events::{CreateLifeEventRequest, LifeEventParticipantInput, ListLifeEventsQuery},
        people::{CreatePersonRequest, QuickFamilyRelation, QuickFamilyRequest},
        relationships::{CreateRelationshipRequest, SocialRelationType},
    },
    services::{
        auth as auth_service, avatars as avatar_service, circles as circles_service,
        data as data_service, events as events_service, relationships as rel_service,
        unions as unions_service,
    },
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

fn new_person(first_name: &str, last_name: Option<&str>) -> CreatePersonRequest {
    CreatePersonRequest {
        first_name: first_name.to_string(),
        last_name: last_name.map(str::to_string),
        nickname: None,
        gender: None,
        birth_date: None,
        birth_date_precision: None,
        death_date: None,
        death_date_precision: None,
        is_living: None,
        avatar_url: None,
        location: None,
        occupation: None,
        bio: None,
        contact_info: None,
    }
}

#[tokio::test]
#[ignore = "Requires running PostgreSQL at TEST_DATABASE_URL"]
async fn verifies_avatars_life_events_and_json_gedcom_roundtrips() {
    let pool = setup_test_pool().await;
    let suffix = Uuid::now_v7();
    let temp_uploads = std::env::temp_dir().join(format!("my-ties-test-uploads-{suffix}"));

    let user_a = auth_service::register(
        &pool,
        RegisterRequest {
            email: format!("p3-alice-{suffix}@example.com"),
            password: "password123".to_string(),
            display_name: "Alice Rahman".to_string(),
        },
    )
    .await
    .unwrap();

    let user_b = auth_service::register(
        &pool,
        RegisterRequest {
            email: format!("p3-bob-{suffix}@example.com"),
            password: "password123".to_string(),
            display_name: "Bob Tan".to_string(),
        },
    )
    .await
    .unwrap();

    let alice_id = user_a.self_person_id.unwrap();
    let bob_id = user_b.self_person_id.unwrap();

    // 1. Avatar upload, read, tenant isolation, delete
    let fake_png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x01];
    let updated =
        avatar_service::upload_avatar(&pool, &temp_uploads, user_a.id, alice_id, &fake_png)
            .await
            .unwrap();
    assert!(updated
        .avatar_url
        .as_deref()
        .unwrap()
        .starts_with(&format!("/api/v1/people/{alice_id}/avatar?v=")));

    let (bytes, ct) = avatar_service::read_avatar(&pool, &temp_uploads, user_a.id, alice_id)
        .await
        .unwrap();
    assert_eq!(ct, "image/png");
    assert_eq!(bytes, fake_png);

    // Tenant isolation: user B cannot read user A's avatar (404)
    let foreign_avatar =
        avatar_service::read_avatar(&pool, &temp_uploads, user_b.id, alice_id).await;
    assert!(matches!(foreign_avatar, Err(AppError::NotFound(_))));

    let cleared = avatar_service::delete_avatar(&pool, &temp_uploads, user_a.id, alice_id)
        .await
        .unwrap();
    assert!(cleared.avatar_url.is_none());

    // 2. Build a small family + circle + dating tie + life event
    let parent = unions_service::quick_family(
        &pool,
        user_a.id,
        alice_id,
        QuickFamilyRequest {
            relation: QuickFamilyRelation::Parent,
            existing_person_id: None,
            person: Some(new_person("Zainab", Some("Rahman"))),
            union_id: None,
            union_type: None,
            relationship_kind: None,
        },
    )
    .await
    .unwrap()
    .person;

    rel_service::create_relationship(
        &pool,
        user_a.id,
        CreateRelationshipRequest {
            person_a_id: alice_id,
            person_b_id: parent.id,
            relation_type: Some(SocialRelationType::CloseFriend),
            custom_label: None,
            is_directed: Some(false),
            closeness: Some(5),
            how_we_met: None,
            since_date: None,
            end_date: None,
            notes: None,
        },
    )
    .await
    .unwrap();

    let circle = circles_service::create_circle(
        &pool,
        user_a.id,
        CreateCircleRequest {
            name: "Family Core".to_string(),
            description: None,
            color: Some("#0f766e".to_string()),
            icon: None,
        },
    )
    .await
    .unwrap();
    circles_service::add_members(
        &pool,
        user_a.id,
        circle.id,
        AddCircleMembersRequest {
            person_ids: vec![alice_id, parent.id],
            role: None,
            joined_at: None,
        },
    )
    .await
    .unwrap();

    let event = events_service::create_event(
        &pool,
        user_a.id,
        CreateLifeEventRequest {
            title: "Family Reunion in Penang".to_string(),
            event_type: Some("reunion".to_string()),
            event_date: NaiveDate::from_ymd_opt(2025, 8, 15),
            location: Some("Penang".to_string()),
            notes: Some("Everyone came together.".to_string()),
            participants: vec![
                LifeEventParticipantInput {
                    person_id: alice_id,
                    role: Some("Host".to_string()),
                },
                LifeEventParticipantInput {
                    person_id: parent.id,
                    role: None,
                },
            ],
        },
    )
    .await
    .unwrap();
    assert_eq!(event.participants.len(), 2);

    // Tenant isolation on event participants
    let bad_event = events_service::create_event(
        &pool,
        user_a.id,
        CreateLifeEventRequest {
            title: "Bad".to_string(),
            event_type: None,
            event_date: None,
            location: None,
            notes: None,
            participants: vec![LifeEventParticipantInput {
                person_id: bob_id,
                role: None,
            }],
        },
    )
    .await;
    assert!(matches!(bad_event, Err(AppError::NotFound(_))));

    let alice_events = events_service::list_events(
        &pool,
        user_a.id,
        ListLifeEventsQuery {
            person_id: Some(alice_id),
        },
    )
    .await
    .unwrap();
    assert_eq!(alice_events.len(), 1);

    // 3. Lossless JSON export from user_a -> import into user_b
    let bundle = data_service::export_json(&pool, user_a.id).await.unwrap();
    assert_eq!(bundle.people.len(), 2);
    assert_eq!(bundle.unions.len(), 1);
    assert_eq!(bundle.relationships.len(), 1);
    assert_eq!(bundle.circles.len(), 1);
    assert_eq!(bundle.life_events.len(), 1);

    let json_summary = data_service::import_json(&pool, user_b.id, bundle)
        .await
        .unwrap();
    assert_eq!(json_summary.people_imported, 2);
    assert_eq!(json_summary.unions_imported, 1);
    assert_eq!(json_summary.union_children_imported, 1);
    assert_eq!(json_summary.relationships_imported, 1);
    assert_eq!(json_summary.circles_imported, 1);
    assert_eq!(json_summary.events_imported, 1);

    // 4. GEDCOM export from user_a -> import into user_b
    let gedcom = data_service::export_gedcom(&pool, user_a.id).await.unwrap();
    assert!(gedcom.contains("1 NAME Alice /Rahman/"));
    let ged_summary = data_service::import_gedcom(&pool, user_b.id, &gedcom)
        .await
        .unwrap();
    assert_eq!(ged_summary.people_imported, 2);
    assert_eq!(ged_summary.unions_imported, 1);
    assert_eq!(ged_summary.union_children_imported, 1);

    // Cleanup DB & temp uploads
    let _ = tokio::fs::remove_dir_all(&temp_uploads).await;
    sqlx::query("DELETE FROM users WHERE id = ANY($1)")
        .bind([user_a.id, user_b.id])
        .execute(&pool)
        .await
        .unwrap();
}
