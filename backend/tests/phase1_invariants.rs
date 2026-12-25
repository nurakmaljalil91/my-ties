use chrono::NaiveDate;
use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;

use my_ties_api::{
    error::AppError,
    models::{
        auth::RegisterRequest,
        graph::FamilyGraphQuery,
        people::{CreatePersonRequest, QuickFamilyRelation, QuickFamilyRequest},
        unions::{AddUnionChildRequest, CreateUnionRequest},
    },
    services::{
        auth as auth_service, graph as graph_service, people as people_service,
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
async fn enforces_tenant_isolation_canonical_unions_cycle_rejection_and_graph_traversal() {
    let pool = setup_test_pool().await;
    let suffix = Uuid::now_v7();

    let user_a = auth_service::register(
        &pool,
        RegisterRequest {
            email: format!("alice-{suffix}@example.com"),
            password: "password123".to_string(),
            display_name: "Alice Rahman".to_string(),
        },
    )
    .await
    .unwrap();

    let user_b = auth_service::register(
        &pool,
        RegisterRequest {
            email: format!("bob-{suffix}@example.com"),
            password: "password123".to_string(),
            display_name: "Bob Tan".to_string(),
        },
    )
    .await
    .unwrap();

    let alice_self = user_a.self_person_id.expect("self person created");

    // 1. Tenant isolation: user B cannot read or mutate user A's person (404 NotFound)
    let foreign_read = people_service::get_person_detail(&pool, user_b.id, alice_self).await;
    assert!(matches!(foreign_read, Err(AppError::NotFound(_))));

    // 2. Quick-family: add Mom then Dad -> upgrades single-parent union to couple union
    let mom_res = unions_service::quick_family(
        &pool,
        user_a.id,
        alice_self,
        QuickFamilyRequest {
            relation: QuickFamilyRelation::Parent,
            existing_person_id: None,
            person: Some(CreatePersonRequest {
                birth_date: NaiveDate::from_ymd_opt(1965, 3, 10),
                ..new_person("Zainab", Some("Rahman"))
            }),
            union_id: None,
            union_type: None,
            relationship_kind: None,
        },
    )
    .await
    .unwrap();

    let dad_res = unions_service::quick_family(
        &pool,
        user_a.id,
        alice_self,
        QuickFamilyRequest {
            relation: QuickFamilyRelation::Parent,
            existing_person_id: None,
            person: Some(CreatePersonRequest {
                birth_date: NaiveDate::from_ymd_opt(1962, 7, 22),
                death_date: NaiveDate::from_ymd_opt(2021, 11, 5),
                ..new_person("Hassan", Some("Rahman"))
            }),
            union_id: None,
            union_type: None,
            relationship_kind: None,
        },
    )
    .await
    .unwrap();

    assert_eq!(mom_res.union.id, dad_res.union.id);
    assert!(!dad_res.person.is_living);
    // Canonical ordering on couple union
    assert!(dad_res.union.partner_a_id < dad_res.union.partner_b_id.unwrap());

    // 3. Add sibling shares parents' union
    let sib_res = unions_service::quick_family(
        &pool,
        user_a.id,
        alice_self,
        QuickFamilyRequest {
            relation: QuickFamilyRelation::Sibling,
            existing_person_id: None,
            person: Some(new_person("Farid", Some("Rahman"))),
            union_id: None,
            union_type: None,
            relationship_kind: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(sib_res.union.id, dad_res.union.id);

    // 4. Cycle rejection: Alice cannot be the parent of her own mother
    let alice_union = unions_service::create_union(
        &pool,
        user_a.id,
        CreateUnionRequest {
            partner_a_id: alice_self,
            partner_b_id: None,
            union_type: None,
            start_date: None,
            end_date: None,
            notes: None,
        },
    )
    .await
    .unwrap();

    let cycle_attempt = unions_service::add_union_child(
        &pool,
        user_a.id,
        alice_union.id,
        AddUnionChildRequest {
            child_id: mom_res.person.id,
            relationship_kind: None,
            birth_order: None,
        },
    )
    .await;
    assert!(matches!(cycle_attempt, Err(AppError::Validation { .. })));

    // 5. Family graph traversal returns Alice, Mom, Dad, and Sibling
    let graph = graph_service::get_family_graph(
        &pool,
        user_a.id,
        FamilyGraphQuery {
            root_person_id: Some(alice_self),
            up_depth: Some(2),
            down_depth: Some(2),
        },
    )
    .await
    .unwrap();
    assert_eq!(graph.people.len(), 4);
    assert_eq!(graph.union_children.len(), 2);

    // Cleanup test users (cascades all rows)
    sqlx::query("DELETE FROM users WHERE id = ANY($1)")
        .bind([user_a.id, user_b.id])
        .execute(&pool)
        .await
        .unwrap();
}
