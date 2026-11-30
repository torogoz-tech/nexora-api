use crate::{ApiState, api_error::ApiError};
use axum::{
    Extension, Json,
    extract::{Query, State, rejection::QueryRejection},
};
use nexora_platform::*;
pub(crate) struct VisibleTaskHandlers;
impl VisibleTaskHandlers {
    pub async fn list(
        State(state): State<ApiState>,
        Extension(ctx): Extension<AuthContext>,
        query: Result<Query<crate::visible_task_list_query::VisibleTaskListQuery>, QueryRejection>,
    ) -> Result<Json<VisibleTaskPage>, ApiError> {
        let Query(query) =
            query.map_err(|_| ApiError(PlatformError::Validation("invalid task query")))?;
        let (input, exclude_completed) = query.into_parts();
        state
            .run(move |store| {
                if exclude_completed {
                    store.visible_tasks_excluding_completed(&ctx, &input)
                } else {
                    store.visible_tasks(&ctx, &input)
                }
            })
            .await
            .map(Json)
    }
    pub async fn types(
        State(state): State<ApiState>,
        Extension(ctx): Extension<AuthContext>,
        query: Result<Query<crate::workflow_list_query::WorkflowListQuery>, QueryRejection>,
    ) -> Result<Json<VisibleTaskTypePage>, ApiError> {
        let Query(input) =
            query.map_err(|_| ApiError(PlatformError::Validation("invalid task type query")))?;
        state
            .run(move |store| {
                store.visible_task_types(&ctx, input.after.as_deref(), input.limit.unwrap_or(100))
            })
            .await
            .map(Json)
    }
}
