use nexora_platform::{TaskLifecycle, VisibleTaskQuery};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct VisibleTaskListQuery {
    pub descending: bool,
    pub type_code: Option<String>,
    pub workflow_id: Option<String>,
    pub project_id: Option<String>,
    pub assignee_id: Option<String>,
    pub search: Option<String>,
    pub lifecycle: Option<TaskLifecycle>,
    pub after: Option<String>,
    pub limit: u16,
    pub exclude_completed: bool,
}

impl Default for VisibleTaskListQuery {
    fn default() -> Self {
        let query = VisibleTaskQuery::default();
        Self {
            descending: query.descending,
            type_code: query.type_code,
            workflow_id: query.workflow_id,
            project_id: query.project_id,
            assignee_id: query.assignee_id,
            search: query.search,
            lifecycle: query.lifecycle,
            after: query.after,
            limit: query.limit,
            exclude_completed: false,
        }
    }
}

impl VisibleTaskListQuery {
    pub fn into_parts(self) -> (VisibleTaskQuery, bool) {
        (
            VisibleTaskQuery {
                descending: self.descending,
                type_code: self.type_code,
                workflow_id: self.workflow_id,
                project_id: self.project_id,
                assignee_id: self.assignee_id,
                search: self.search,
                lifecycle: self.lifecycle,
                after: self.after,
                limit: self.limit,
            },
            self.exclude_completed,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::VisibleTaskListQuery;

    #[test]
    fn exclude_completed_is_an_independent_task_list_filter() {
        let query: VisibleTaskListQuery = serde_json::from_value(serde_json::json!({
            "limit": 20,
            "lifecycle": "active",
            "exclude_completed": true
        }))
        .unwrap();

        let (task_query, exclude_completed) = query.into_parts();

        assert_eq!(
            task_query.lifecycle,
            Some(nexora_platform::TaskLifecycle::Active)
        );
        assert!(exclude_completed);
    }
}
