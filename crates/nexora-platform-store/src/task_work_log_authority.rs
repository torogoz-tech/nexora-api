use crate::{PlatformStore, task_scope_authority::TaskScopeAuthority};
use nexora_platform::{AuthContext, Capability, PlatformError, WorkTask};
use postgres::Transaction;

pub(crate) struct TaskWorkLogAuthority;

impl TaskWorkLogAuthority {
    pub fn task(
        tx: &mut Transaction<'_>,
        ctx: &AuthContext,
        id: &str,
    ) -> Result<WorkTask, PlatformError> {
        let value = tx
            .query_opt(
                "SELECT to_jsonb(t) FROM tasks t WHERE id=$1 FOR UPDATE",
                &[&id],
            )
            .map_err(PlatformStore::database_error)?
            .ok_or(PlatformError::NotFound)?
            .get(0);
        let task: WorkTask = PlatformStore::decode(value)?;
        TaskScopeAuthority::require(tx, ctx, Capability::TasksWrite, task.project_id.as_deref())?;
        tx.query_opt(
            "SELECT id FROM actors WHERE id=$1 AND active AND kind='human' FOR SHARE",
            &[&ctx.actor_id()],
        )
        .map_err(PlatformStore::database_error)?
        .ok_or(PlatformError::Forbidden)?;
        Ok(task)
    }
}
