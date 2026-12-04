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
            "SELECT r.actor_id FROM actor_roles r JOIN actors a ON a.id=r.actor_id WHERE r.actor_id=$1 AND a.active AND a.kind='human' AND r.role IN ('developer','technical_lead') FOR SHARE OF r,a",
            &[&ctx.actor_id()],
        )
        .map_err(PlatformStore::database_error)?
        .ok_or(PlatformError::Forbidden)?;
        Ok(task)
    }
}
