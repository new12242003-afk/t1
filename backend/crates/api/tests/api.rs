//! Tests of the whole API against a PostgreSQL database with the real migrations and the demo data.
//!
//! `npm run test:api` prepares that database and runs them. Every test creates its own accounts.

#![allow(clippy::unwrap_used, clippy::panic, reason = "a failed step should end the test")]

use std::collections::HashSet;

use api::{AppState, admin_sql, router};
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::{PgPool, Row, postgres::PgPoolOptions};
use store::Database;
use tower::ServiceExt;
use uuid::Uuid;

const PASSWORD: &str = "synthetic-password-1";

struct Test {
    api: Router,
    /// Connected as the owner of the database, to prepare accounts and look behind the API.
    owner: PgPool,
    hospital: Uuid,
}

struct Reply {
    status: StatusCode,
    content_type: String,
    bytes: Vec<u8>,
}

impl Reply {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.bytes).unwrap_or_else(|_| panic!("not JSON: {}", String::from_utf8_lossy(&self.bytes)))
    }
}

impl Test {
    async fn new() -> Self {
        let env = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set; use `npm run test:api`"));
        let owner = PgPoolOptions::new().max_connections(2).connect(&env("TEST_OWNER_URL")).await.unwrap();
        let hospital = sqlx::query_scalar("select id from app.hospitals where code = 'DEMO'").fetch_one(&owner).await.unwrap();
        let database = Database::connect_lazy(&env("TEST_DATABASE_URL")).unwrap();
        Self { api: router(AppState::new(database).unwrap()), owner, hospital }
    }

    async fn send(&self, method: &str, path: &str, token: Option<&str>, body: Option<Value>) -> Reply {
        let mut request = Request::builder().method(method).uri(format!("/api/v1{path}")).header("x-client-ip", "192.0.2.7");
        if let Some(token) = token {
            request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        let body = match body {
            Some(value) => {
                request = request.header(header::CONTENT_TYPE, "application/json");
                Body::from(value.to_string())
            }
            None => Body::empty(),
        };
        let response = self.api.clone().oneshot(request.body(body).unwrap()).await.unwrap();
        let status = response.status();
        let content_type = response.headers().get(header::CONTENT_TYPE).map_or("", |value| value.to_str().unwrap()).to_owned();
        assert!(response.headers().contains_key("x-request-id"), "{method} {path} has no request id");
        let bytes = response.into_body().collect().await.unwrap().to_bytes().to_vec();
        Reply { status, content_type, bytes }
    }

    async fn get(&self, path: &str, token: &str) -> Reply {
        self.send("GET", path, Some(token), None).await
    }

    /// Creates an account with one role, limited to `unit` when given.
    async fn create_user(&self, role: Option<&str>, unit: Option<Uuid>) -> String {
        let username = format!("test-{}", Uuid::now_v7().simple());
        sqlx::raw_sql(sqlx::AssertSqlSafe(admin_sql::build(&username, PASSWORD).unwrap())).execute(&self.owner).await.unwrap();
        sqlx::query("delete from app.user_roles where user_id = (select id from app.users where username = $1)")
            .bind(&username)
            .execute(&self.owner)
            .await
            .unwrap();
        if let Some(role) = role {
            let scope = match (role, unit) {
                ("SUPER_ADMIN", _) => "system",
                (_, Some(_)) => "unit",
                (_, None) => "hospital",
            };
            sqlx::query(
                "insert into app.user_roles (user_id, role_id, scope_kind, hospital_id, scope_unit_id)
                 select u.id, r.id, $3, case when $3 <> 'system' then $4 end, $5 from app.users u, app.roles r where u.username = $1 and r.code = $2",
            )
            .bind(&username)
            .bind(role)
            .bind(scope)
            .bind(self.hospital)
            .bind(unit)
            .execute(&self.owner)
            .await
            .unwrap();
        }
        username
    }

    async fn login(&self, username: &str, password: &str) -> Reply {
        self.send("POST", "/auth/login", None, Some(json!({ "username": username, "password": password }))).await
    }

    async fn token(&self, username: &str) -> String {
        let reply = self.login(username, PASSWORD).await;
        assert_eq!(reply.status, StatusCode::OK, "{}", String::from_utf8_lossy(&reply.bytes));
        reply.json()["token"].as_str().unwrap().to_owned()
    }

    async fn signed_in(&self, role: &str, unit: Option<Uuid>) -> String {
        let username = self.create_user(Some(role), unit).await;
        self.token(&username).await
    }

    async fn unit(&self, code: &str) -> Uuid {
        sqlx::query_scalar("select id from app.organizational_units where name_th = $1").bind(code).fetch_one(&self.owner).await.unwrap()
    }

    async fn count(&self, sql: &'static str, unit: Uuid) -> i64 {
        sqlx::query_scalar(sql).bind(unit).fetch_one(&self.owner).await.unwrap()
    }

    fn hospital_path(&self, rest: &str) -> String {
        format!("/hospitals/{}{rest}", self.hospital)
    }
}

/// Staff whose open assignment is in a unit or below it.
const PEOPLE_UNDER_UNIT: &str = "select count(*) from app.staff s join app.organizational_unit_paths p on p.descendant_unit_id = s.current_unit_id where p.ancestor_unit_id = $1";

#[tokio::test]
#[ignore = "needs the test database"]
async fn a_session_lasts_from_login_to_logout() {
    let test = Test::new().await;
    let username = test.create_user(Some("SUPER_ADMIN"), None).await;
    let token = test.token(&username.to_uppercase()).await;

    let me = test.get("/auth/me", &token).await.json();
    assert_eq!(me["hospitals"][0]["id"], json!(test.hospital));
    assert!(me["permissions"].as_array().unwrap().contains(&json!("export.directory")));
    assert!(!me["permissions"].as_array().unwrap().contains(&json!("staff.national_id.reveal")), "only break-glass gives this");

    let stored: i64 = sqlx::query_scalar("select count(*) from app.user_sessions where encode(token_hash, 'hex') = $1")
        .bind(&token)
        .fetch_one(&test.owner)
        .await
        .unwrap();
    assert_eq!(stored, 0, "the token itself is in the database");

    assert_eq!(test.send("POST", "/auth/logout", Some(&token), None).await.status, StatusCode::NO_CONTENT);
    assert_eq!(test.get("/auth/me", &token).await.status, StatusCode::UNAUTHORIZED);

    let actions: Vec<String> = sqlx::query_scalar(
        "select action from audit.audit_logs where actor_user_id = (select id from app.users where username = $1)
         and action in ('login_success', 'logout') and host(ip_address) = '192.0.2.7' order by id",
    )
    .bind(&username)
    .fetch_all(&test.owner)
    .await
    .unwrap();
    assert_eq!(actions, ["login_success", "logout"]);
}

#[tokio::test]
#[ignore = "needs the test database"]
async fn five_wrong_passwords_lock_the_account_and_every_refusal_looks_the_same() {
    let test = Test::new().await;
    let username = test.create_user(Some("VIEWER"), None).await;
    let refused = |reply: &Reply| {
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
        let mut body = reply.json();
        body.as_object_mut().unwrap().remove("requestId");
        body
    };

    let unknown = refused(&test.login("no-such-user", PASSWORD).await);
    for attempt in 1..=5 {
        assert_eq!(refused(&test.login(&username, "wrong").await), unknown, "attempt {attempt}");
    }
    assert_eq!(refused(&test.login(&username, PASSWORD).await), unknown, "the right password must not open a locked account");

    sqlx::query("update app.users set locked_until = now() where username = $1").bind(&username).execute(&test.owner).await.unwrap();
    test.token(&username).await;
    let failures: i16 = sqlx::query_scalar("select failed_login_count from app.users where username = $1")
        .bind(&username)
        .fetch_one(&test.owner)
        .await
        .unwrap();
    assert_eq!(failures, 0, "signing in clears the counter");
}

#[tokio::test]
#[ignore = "needs the test database"]
async fn ended_sessions_and_disabled_accounts_get_401() {
    let test = Test::new().await;
    for change in [
        "update app.user_sessions set idle_expires_at = now() where user_id = $1",
        "update app.user_sessions set absolute_expires_at = now() where user_id = $1",
        "update app.user_sessions set revoked_at = now() where user_id = $1",
        "update app.users set status = 'disabled' where id = $1",
    ] {
        let username = test.create_user(Some("VIEWER"), None).await;
        let token = test.token(&username).await;
        assert_eq!(test.get("/auth/me", &token).await.status, StatusCode::OK);
        let id: Uuid =
            sqlx::query_scalar("select id from app.users where username = $1").bind(&username).fetch_one(&test.owner).await.unwrap();
        sqlx::query(change).bind(id).execute(&test.owner).await.unwrap();
        assert_eq!(test.get("/auth/me", &token).await.status, StatusCode::UNAUTHORIZED, "{change}");
    }
}

#[tokio::test]
#[ignore = "needs the test database"]
async fn every_data_route_needs_a_session() {
    let test = Test::new().await;
    let staff: Uuid = sqlx::query_scalar("select id from app.staff limit 1").fetch_one(&test.owner).await.unwrap();
    let unit = test.unit("กลุ่มงานอายุรกรรม").await;
    let mut paths = ["/dashboard", "/unit-types", "/org-units/tree", "/staff-types", "/professional-types", "/staff"]
        .map(|path| test.hospital_path(path))
        .to_vec();
    paths.extend([format!("/staff/{staff}"), format!("/org-units/{unit}"), "/auth/me".to_owned()]);
    for path in paths {
        for token in [None, Some("not-a-token"), Some("")] {
            assert_eq!(test.send("GET", &path, token, None).await.status, StatusCode::UNAUTHORIZED, "{path}");
        }
    }
    for path in [test.hospital_path("/exports"), "/auth/logout".to_owned(), "/auth/password".to_owned()] {
        assert_eq!(test.send("POST", &path, None, Some(json!({}))).await.status, StatusCode::UNAUTHORIZED, "{path}");
    }
}

#[tokio::test]
#[ignore = "needs the test database"]
async fn a_viewer_sees_the_directory_but_no_history_and_no_export() {
    let test = Test::new().await;
    let token = test.signed_in("VIEWER", None).await;
    let list = test.get(&test.hospital_path("/staff?limit=5"), &token).await.json();
    assert_eq!(list["page"]["total"], 275);
    let id = list["data"][0]["id"].as_str().unwrap();
    let profile = test.get(&format!("/staff/{id}"), &token).await.json();
    assert_eq!(profile["professional"], Value::Null);
    assert_eq!(profile["contacts"].as_array().unwrap().len(), 2);

    let body = json!({ "format": "xlsx", "fields": ["fullName"] });
    assert_eq!(test.send("POST", &test.hospital_path("/exports"), Some(&token), Some(body)).await.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
#[ignore = "needs the test database"]
async fn unit_staff_see_only_their_own_unit() {
    let test = Test::new().await;
    let unit = test.unit("กลุ่มงานการพยาบาลผู้ป่วยใน").await;
    let expected = test.count(PEOPLE_UNDER_UNIT, unit).await;
    assert!(expected > 10);
    let token = test.signed_in("DEPARTMENT_ADMIN", Some(unit)).await;

    let list = test.get(&test.hospital_path("/staff?limit=100"), &token).await.json();
    assert_eq!(list["page"]["total"], expected);
    assert_eq!(test.get(&test.hospital_path("/dashboard"), &token).await.json()["total"], expected);

    let outsider: Uuid = sqlx::query_scalar(
        "select s.id from app.staff s join app.organizational_units u on u.id = s.current_unit_id where u.name_th = 'กลุ่มงานการเงิน' limit 1",
    )
    .fetch_one(&test.owner)
    .await
    .unwrap();
    assert_eq!(test.get(&format!("/staff/{outsider}"), &token).await.status, StatusCode::NOT_FOUND);
    let page_after_outsider = test.get(&test.hospital_path(&format!("/staff?cursor={outsider}")), &token).await.json();
    assert_eq!(page_after_outsider["data"], json!([]), "a cursor must not reveal where an outsider sorts");

    let insider = list["data"][0]["id"].as_str().unwrap();
    assert!(test.get(&format!("/staff/{insider}"), &token).await.json()["professional"].is_object());

    let body = json!({ "format": "docx", "fields": ["staffCode", "licenseNumber"] });
    let file = test.send("POST", &test.hospital_path("/exports"), Some(&token), Some(body)).await;
    assert_eq!(file.status, StatusCode::OK);
    let rows: i64 = sqlx::query_scalar("select (context->>'rows')::bigint from audit.audit_logs where action = 'export' and actor_user_id = (select user_id from app.user_sessions where encode(sha256($1::bytea), 'hex') = encode(token_hash, 'hex'))")
        .bind(token.as_bytes())
        .fetch_one(&test.owner)
        .await
        .unwrap();
    assert_eq!(rows, expected, "the export must have the same scope as the list");
}

#[tokio::test]
#[ignore = "needs the test database"]
async fn an_account_without_roles_can_read_nothing() {
    let test = Test::new().await;
    let username = test.create_user(None, None).await;
    let token = test.token(&username).await;
    assert_eq!(test.get("/auth/me", &token).await.json()["hospitals"], json!([]));
    for path in ["/staff", "/dashboard", "/org-units/tree"] {
        assert_eq!(test.get(&test.hospital_path(path), &token).await.status, StatusCode::FORBIDDEN, "{path}");
    }
    assert_eq!(test.get(&test.hospital_path("/staff-types"), &token).await.json(), json!([]));
}

#[tokio::test]
#[ignore = "needs the test database"]
async fn pages_cover_everyone_once_in_order() {
    let test = Test::new().await;
    let token = test.signed_in("HR_STAFF", None).await;
    let mut ids = Vec::new();
    let mut cursor = String::new();
    loop {
        let page = test.get(&test.hospital_path(&format!("/staff?limit=40{cursor}")), &token).await.json();
        assert_eq!(page["page"]["total"], 275);
        ids.extend(page["data"].as_array().unwrap().iter().map(|person| person["id"].as_str().unwrap().to_owned()));
        match page["page"]["nextCursor"].as_str() {
            Some(next) => cursor = format!("&cursor={next}"),
            None => break,
        }
    }
    assert_eq!(ids.len(), 275);
    assert_eq!(ids.iter().collect::<HashSet<_>>().len(), 275);
}

#[tokio::test]
#[ignore = "needs the test database"]
async fn search_and_filters_narrow_the_list() {
    let test = Test::new().await;
    let token = test.signed_in("HR_STAFF", None).await;
    let total = async |query: &str| {
        test.get(&test.hospital_path(&format!("/staff?{query}")), &token).await.json()["page"]["total"].as_i64().unwrap()
    };

    assert_eq!(total("q=EX00001").await, 1);
    assert_eq!(total("q=ex00001").await, 1);
    assert_eq!(total("q=%25").await, 0, "% is a letter, not a wildcard");
    assert_eq!(total("q=_").await, 0);
    let doctors = total(&format!("q={}", "%E0%B8%99%E0%B8%B2%E0%B8%A2%E0%B9%81%E0%B8%9E%E0%B8%97%E0%B8%A2%E0%B9%8C")).await;
    assert!(doctors > 30, "position names are searchable, got {doctors}");
    assert_eq!(total("status=active").await + total("status=inactive").await, 275);

    let unit = test.unit("กลุ่มภารกิจด้านการพยาบาล").await;
    assert_eq!(total(&format!("unitId={unit}")).await, test.count(PEOPLE_UNDER_UNIT, unit).await);
    let licensed: i64 =
        sqlx::query_scalar("select count(*) from app.staff where professional_type_id is not null").fetch_one(&test.owner).await.unwrap();
    assert_eq!(total("professionalTypeId=none").await, 275 - licensed);

    for query in ["unitId=abc", "limit=999", "status=x", "surprise=1"] {
        assert_eq!(test.get(&test.hospital_path(&format!("/staff?{query}")), &token).await.status, StatusCode::BAD_REQUEST, "{query}");
    }
}

#[tokio::test]
#[ignore = "needs the test database"]
async fn exports_give_the_requested_file_and_are_logged() {
    let test = Test::new().await;
    let username = test.create_user(Some("HR_ADMIN"), None).await;
    let token = test.token(&username).await;
    let fields =
        json!(["staffCode", "fullName", "positionName", "unitName", "status", "employedSince", "licenseExpiry", "highestEducation"]);
    for (format, magic, content_type) in [
        ("pdf", b"%PDF".as_slice(), "application/pdf"),
        ("xlsx", b"PK".as_slice(), "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        ("docx", b"PK".as_slice(), "application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
    ] {
        let body = json!({ "format": format, "fields": fields, "filters": { "status": "active" }, "reason": "ทดสอบ" });
        let file = test.send("POST", &test.hospital_path("/exports"), Some(&token), Some(body)).await;
        assert_eq!((file.status, file.content_type.as_str()), (StatusCode::OK, content_type), "{}", String::from_utf8_lossy(&file.bytes));
        assert!(file.bytes.starts_with(magic));
        if let Ok(directory) = std::env::var("TEST_EXPORT_DIR") {
            std::fs::write(format!("{directory}/staff.{format}"), &file.bytes).unwrap();
        }
    }
    let logged = sqlx::query(
        "select context from audit.audit_logs where action = 'export' and actor_user_id = (select id from app.users where username = $1) order by id",
    )
    .bind(&username)
    .fetch_all(&test.owner)
    .await
    .unwrap();
    assert_eq!(logged.len(), 3);
    let context: Value = logged[0].get("context");
    assert_eq!((&context["format"], &context["reason"], &context["filters"]["status"]), (&json!("pdf"), &json!("ทดสอบ"), &json!("active")));

    for bad in [json!({ "format": "xlsx", "fields": [] }), json!({ "format": "xlsx", "fields": ["fullName", "fullName"] })] {
        assert_eq!(
            test.send("POST", &test.hospital_path("/exports"), Some(&token), Some(bad)).await.status,
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }
    let bad = json!({ "format": "xlsx", "fields": ["nationalId"] });
    assert_eq!(test.send("POST", &test.hospital_path("/exports"), Some(&token), Some(bad)).await.status, StatusCode::BAD_REQUEST);
    let other_hospital = format!("/hospitals/{}/exports", Uuid::now_v7());
    let body = json!({ "format": "xlsx", "fields": ["fullName"] });
    assert_eq!(test.send("POST", &other_hospital, Some(&token), Some(body)).await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
#[ignore = "needs the test database"]
async fn changing_the_password_ends_other_sessions() {
    let test = Test::new().await;
    let username = test.create_user(Some("VIEWER"), None).await;
    let (current, other) = (test.token(&username).await, test.token(&username).await);
    let change = async |old: &str, new: &str| {
        test.send("POST", "/auth/password", Some(&current), Some(json!({ "currentPassword": old, "newPassword": new }))).await.status
    };
    assert_eq!(change("wrong", "a-much-better-password").await, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(change(PASSWORD, "short-pass").await, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(change(PASSWORD, PASSWORD).await, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(change(PASSWORD, "a-much-better-password").await, StatusCode::NO_CONTENT);
    assert_eq!(test.get("/auth/me", &current).await.status, StatusCode::OK);
    assert_eq!(test.get("/auth/me", &other).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(test.login(&username, PASSWORD).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(test.login(&username, "a-much-better-password").await.status, StatusCode::OK);
}

#[tokio::test]
#[ignore = "needs the test database"]
async fn the_api_login_role_can_do_nothing_by_itself() {
    let pool = PgPoolOptions::new().max_connections(1).connect(&std::env::var("TEST_DATABASE_URL").unwrap()).await.unwrap();
    for sql in ["select count(*) from app.staff", "select count(*) from app.users", "select count(*) from audit.audit_logs"] {
        let error = sqlx::query(sql).execute(&pool).await.unwrap_err();
        assert_eq!(error.as_database_error().and_then(|error| error.code()).as_deref(), Some("42501"), "{sql}");
    }
}

#[tokio::test]
#[ignore = "needs the test database"]
async fn someone_working_in_two_units_is_visible_in_both() {
    let test = Test::new().await;
    let pharmacy = test.unit("กลุ่มงานเภสัชกรรม").await;
    let people: Vec<Uuid> = sqlx::query_scalar(
        "select s.id from app.staff s join app.organizational_units u on u.id = s.current_unit_id where u.name_th = 'กลุ่มงานการเงิน' order by s.id desc limit 2",
    )
    .fetch_all(&test.owner)
    .await
    .unwrap();
    sqlx::query(
        "insert into app.staff_assignments (hospital_id, staff_id, employment_record_id, unit_id, assignment_kind, start_date)
         select e.hospital_id, e.staff_id, e.id, $2, 'secondary', current_date from app.employment_records e where e.staff_id = $1 and e.end_date is null",
    )
    .bind(people[0])
    .bind(pharmacy)
    .execute(&test.owner)
    .await
    .unwrap();

    let token = test.signed_in("DEPARTMENT_ADMIN", Some(pharmacy)).await;
    let seconded = test.get(&format!("/staff/{}", people[0]), &token).await;
    assert_eq!(seconded.status, StatusCode::OK);
    assert!(!seconded.json()["professional"]["assignments"].as_array().unwrap().is_empty());
    assert_eq!(test.get(&format!("/staff/{}", people[1]), &token).await.status, StatusCode::NOT_FOUND);
}
