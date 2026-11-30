#[path = "support/task_pool_fixture.rs"]
mod task_pool_fixture;
use nexora_platform::*;
use task_pool_fixture::TaskPoolFixture;
#[test]
#[ignore = "requires PostgreSQL"]
fn general_tasks_resume_without_workflow_and_complete_only_by_their_active_assignee() {
    let mut f = TaskPoolFixture::new(false);
    let task = f.create(Some(f.developer.actor_id().into()), None);
    let active = f
        .work
        .store
        .take_task(
            &f.developer,
            &task.id,
            &TaskTake {
                expected_revision: task.revision,
                workflow_id: None,
            },
            None,
        )
        .unwrap();
    assert!(active.workflow_id.is_none());
    let paused = f
        .work
        .store
        .set_task_paused(&f.developer, &task.id, active.revision, true)
        .unwrap();
    assert!(matches!(
        f.work
            .store
            .complete_general_task(&f.developer, &task.id, paused.revision),
        Err(PlatformError::Conflict(_))
    ));
    let active = f
        .work
        .store
        .set_task_paused(&f.developer, &task.id, paused.revision, false)
        .unwrap();
    assert!(matches!(
        f.work
            .store
            .complete_general_task(&f.other, &task.id, active.revision),
        Err(PlatformError::Forbidden)
    ));
    assert!(matches!(
        f.work
            .store
            .complete_general_task(&f.developer, &task.id, active.revision - 1),
        Err(PlatformError::Conflict(_))
    ));
    let done = f
        .work
        .store
        .complete_general_task(&f.developer, &task.id, active.revision)
        .unwrap();
    assert_eq!(done.lifecycle, TaskLifecycle::Completed);
    assert!(matches!(
        f.work
            .store
            .complete_general_task(&f.developer, &task.id, done.revision),
        Err(PlatformError::Conflict(_))
    ));
}

#[test]
#[ignore = "requires PostgreSQL"]
fn visible_task_filter_excludes_completed_before_counting_and_pagination() {
    let mut f = TaskPoolFixture::new(false);
    let completed = f.create(Some(f.developer.actor_id().into()), None);
    let active = f.create(Some(f.developer.actor_id().into()), None);
    let pending = f.create(Some(f.developer.actor_id().into()), None);
    let completed = f
        .work
        .store
        .take_task(
            &f.developer,
            &completed.id,
            &TaskTake {
                expected_revision: completed.revision,
                workflow_id: None,
            },
            None,
        )
        .unwrap();
    f.work
        .store
        .complete_general_task(&f.developer, &completed.id, completed.revision)
        .unwrap();
    f.work
        .store
        .take_task(
            &f.developer,
            &active.id,
            &TaskTake {
                expected_revision: active.revision,
                workflow_id: None,
            },
            None,
        )
        .unwrap();

    let page = f
        .work
        .store
        .visible_tasks_excluding_completed(
            &f.developer,
            &VisibleTaskQuery {
                limit: 1,
                ..Default::default()
            },
        )
        .unwrap();

    assert_eq!(page.total, 2);
    assert_eq!(page.items.len(), 1);
    assert!(page.next_after.is_some());
    assert!(
        page.participants
            .iter()
            .all(|participant| participant.total == 2)
    );
    let next = f
        .work
        .store
        .visible_tasks_excluding_completed(
            &f.developer,
            &VisibleTaskQuery {
                after: page.next_after,
                limit: 1,
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(next.total, 2);
    assert_eq!(next.items.len(), 1);
    let mut listed_ids = vec![page.items[0].task.id.clone(), next.items[0].task.id.clone()];
    listed_ids.sort();
    let mut expected_ids = vec![active.id, pending.id];
    expected_ids.sort();
    assert_eq!(listed_ids, expected_ids);
}
