#[path = "support/task_test_sql.rs"]
mod test_sql;
#[path = "support/work_item_fixture.rs"]
mod work_item_fixture;
use nexora_platform::*;
use nexora_platform_store::SecretGenerator;
use serde_json::json;
use work_item_fixture::WorkItemFixture;

#[test]
#[ignore = "requires PostgreSQL; ready sessions last five days with a five-day absolute limit"]
fn authenticated_session_is_extended_to_five_days() {
    let mut f = WorkItemFixture::new();
    let password = zeroize::Zeroizing::new(SecretGenerator::token("session_password").unwrap());
    let actor = f
        .store
        .create_user(&f.ctx, "long-session", &password, "Long Session")
        .unwrap();
    f.store
        .change_member_role(
            &f.ctx,
            &actor.id,
            &MemberRoleChange {
                role: MemberRole::Developer,
                all_projects: true,
                project_ids: vec![],
                expected_revision: 0,
            },
        )
        .unwrap();
    let issued = f.store.login("long-session", &password).unwrap();
    let ready = f
        .store
        .identity_gate(&issued.access_token, "skip", "")
        .unwrap();
    assert_eq!(ready["expires_in"], json!(432000));
    let token = ready["access_token"].as_str().unwrap();
    let id = token
        .strip_prefix("nxs_")
        .and_then(|value| value.split_once('.'))
        .map(|(id, _)| id)
        .unwrap();
    let mut sql = test_sql::connect(&f.config, &f.namespace);
    let row = sql.query_one(
        "SELECT ceil(extract(epoch FROM expires_at-now()))::bigint,ceil(extract(epoch FROM absolute_expires_at-now()))::bigint FROM sessions WHERE id=$1",
        &[&id],
    ).unwrap();
    assert!(row.get::<_, i64>(0) > 431900);
    assert!(row.get::<_, i64>(1) > 431900);
}
