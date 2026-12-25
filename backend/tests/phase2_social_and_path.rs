use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;

use my_ties_api::{
    error::AppError,
    models::{
        auth::RegisterRequest,
        circles::{AddCircleMembersRequest, CreateCircleRequest},
        graph::{NetworkEdgeCategory, NetworkGraphQuery, PathScope, ShortestPathQuery},
        people::{CreatePersonRequest, QuickFamilyRelation, QuickFamilyRequest},
        relationships::{CreateRelationshipRequest, SocialRelationType},
    },
    services::{
        auth as auth_service, circles as circles_service, graph as graph_service,
        people as people_service, relationships as rel_service, unions as unions_service,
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

fn new_person(first_name: &str, gender: Option<&str>) -> CreatePersonRequest {
    CreatePersonRequest {
        first_name: first_name.to_string(),
        last_name: None,
        nickname: None,
        gender: gender.map(str::to_string),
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
async fn verifies_social_dating_circles_isolation_and_shortest_path_cte() {
    let pool = setup_test_pool().await;
    let suffix = Uuid::now_v7();

    let user_a = auth_service::register(
        &pool,
        RegisterRequest {
            email: format!("p2-alice-{suffix}@example.com"),
            password: "password123".to_string(),
            display_name: "Alice".to_string(),
        },
    )
    .await
    .unwrap();

    let user_b = auth_service::register(
        &pool,
        RegisterRequest {
            email: format!("p2-bob-{suffix}@example.com"),
            password: "password123".to_string(),
            display_name: "Bob".to_string(),
        },
    )
    .await
    .unwrap();

    let alice_id = user_a.self_person_id.unwrap();
    let bob_id = user_b.self_person_id.unwrap();

    // 1. Add Alice's parent (Farah)
    let farah = unions_service::quick_family(
        &pool,
        user_a.id,
        alice_id,
        QuickFamilyRequest {
            relation: QuickFamilyRelation::Parent,
            existing_person_id: None,
            person: Some(new_person("Farah", Some("female"))),
            union_id: None,
            union_type: None,
            relationship_kind: None,
        },
    )
    .await
    .unwrap()
    .person;

    // 2. Add two friends: Ken (Farah's colleague) and Maya (Ken's girlfriend)
    let ken = people_service::create_person(&pool, user_a.id, new_person("Ken", Some("male")))
        .await
        .unwrap();
    let maya = people_service::create_person(&pool, user_a.id, new_person("Maya", Some("female")))
        .await
        .unwrap();

    // 3. Create social & dating ties (test canonical undirected ordering + duplicate rejection)
    let rel_fc = rel_service::create_relationship(
        &pool,
        user_a.id,
        CreateRelationshipRequest {
            person_a_id: ken.id,
            person_b_id: farah.id,
            relation_type: Some(SocialRelationType::Colleague),
            custom_label: None,
            is_directed: Some(false),
            closeness: Some(4),
            how_we_met: Some("Design studio".to_string()),
            since_date: None,
            end_date: None,
            notes: None,
        },
    )
    .await
    .unwrap();
    assert!(rel_fc.person_a_id < rel_fc.person_b_id);

    let dating = rel_service::create_relationship(
        &pool,
        user_a.id,
        CreateRelationshipRequest {
            person_a_id: maya.id,
            person_b_id: ken.id,
            relation_type: Some(SocialRelationType::Dating),
            custom_label: None,
            is_directed: Some(true), // service enforces undirected for dating
            closeness: Some(5),
            how_we_met: Some("Penang coffee shop".to_string()),
            since_date: None,
            end_date: None,
            notes: None,
        },
    )
    .await
    .unwrap();
    assert!(!dating.is_directed);
    assert!(dating.person_a_id < dating.person_b_id);

    // Duplicate dating in reverse order returns 409 Conflict
    let dup = rel_service::create_relationship(
        &pool,
        user_a.id,
        CreateRelationshipRequest {
            person_a_id: ken.id,
            person_b_id: maya.id,
            relation_type: Some(SocialRelationType::Dating),
            custom_label: None,
            is_directed: Some(false),
            closeness: Some(5),
            how_we_met: None,
            since_date: None,
            end_date: None,
            notes: None,
        },
    )
    .await;
    assert!(matches!(dup, Err(AppError::Conflict(_))));

    // Tenant isolation: user_a cannot link user_b's person (404)
    let cross_tenant = rel_service::create_relationship(
        &pool,
        user_a.id,
        CreateRelationshipRequest {
            person_a_id: alice_id,
            person_b_id: bob_id,
            relation_type: Some(SocialRelationType::Friend),
            custom_label: None,
            is_directed: None,
            closeness: None,
            how_we_met: None,
            since_date: None,
            end_date: None,
            notes: None,
        },
    )
    .await;
    assert!(matches!(cross_tenant, Err(AppError::NotFound(_))));

    // 4. Circles CRUD + membership
    let circle = circles_service::create_circle(
        &pool,
        user_a.id,
        CreateCircleRequest {
            name: "Design Studio".to_string(),
            description: Some("Work crew".to_string()),
            color: Some("#ec4899".to_string()),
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
            person_ids: vec![ken.id, maya.id],
            role: Some("Member".to_string()),
            joined_at: None,
        },
    )
    .await
    .unwrap();

    let net = graph_service::get_network_graph(
        &pool,
        user_a.id,
        NetworkGraphQuery {
            circle_ids: None,
            include_family: Some(true),
            min_closeness: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(net.nodes.len(), 4);
    assert!(net
        .edges
        .iter()
        .any(|e| e.category == NetworkEdgeCategory::Romantic));
    assert!(net
        .edges
        .iter()
        .any(|e| e.category == NetworkEdgeCategory::Family));

    // 5. Shortest path CTE: Alice -> (child_of) -> Farah -> (colleague) -> Ken -> (dating) -> Maya = 3 hops!
    let path_all = graph_service::get_shortest_path(
        &pool,
        user_a.id,
        ShortestPathQuery {
            from: alice_id,
            to: maya.id,
            scope: Some(PathScope::All),
            max_depth: Some(8),
        },
    )
    .await
    .unwrap();
    assert!(path_all.found);
    assert_eq!(path_all.degrees, Some(3));
    assert_eq!(path_all.steps.len(), 4);
    assert_eq!(path_all.steps[0].person.id, alice_id);
    assert_eq!(path_all.steps[1].person.id, farah.id);
    assert_eq!(path_all.steps[2].person.id, ken.id);
    assert_eq!(path_all.steps[3].person.id, maya.id);
    assert_eq!(
        path_all.steps[3].edge.as_ref().unwrap().category,
        NetworkEdgeCategory::Romantic
    );

    // Scope = social only -> no path from Alice to Maya (since Alice->Farah is family)
    let path_social = graph_service::get_shortest_path(
        &pool,
        user_a.id,
        ShortestPathQuery {
            from: alice_id,
            to: maya.id,
            scope: Some(PathScope::Social),
            max_depth: Some(8),
        },
    )
    .await
    .unwrap();
    assert!(!path_social.found);

    // Stats check
    let stats = graph_service::get_graph_stats(&pool, user_a.id)
        .await
        .unwrap();
    assert_eq!(stats.total_people, 4);
    assert_eq!(stats.dating_relationships, 1);
    assert_eq!(stats.total_circles, 1);

    // Cleanup
    sqlx::query("DELETE FROM users WHERE id = ANY($1)")
        .bind([user_a.id, user_b.id])
        .execute(&pool)
        .await
        .unwrap();
}
