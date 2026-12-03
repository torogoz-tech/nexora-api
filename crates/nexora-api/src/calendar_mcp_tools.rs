use crate::{ApiState, api_error::ApiError, mcp_tool_result::McpToolResult};
use nexora_platform::AuthContext;
use serde_json::{Value, json};

pub(crate) struct CalendarMcpTools;

impl CalendarMcpTools {
    pub fn list() -> Vec<Value> {
        serde_json::from_str(include_str!("../schemas/calendar_tools.json"))
            .expect("calendar MCP schemas")
    }

    pub fn supports(name: &str) -> bool {
        Self::list().iter().any(|tool| tool["name"] == name)
    }

    pub async fn call(
        state: ApiState,
        ctx: AuthContext,
        name: &str,
        args: Value,
        structured: bool,
    ) -> Result<Value, (i64, &'static str)> {
        let schema = Self::list()
            .into_iter()
            .find(|tool| tool["name"] == name)
            .ok_or((-32601, "Unknown calendar tool"))?;
        let object = args
            .as_object()
            .ok_or((-32602, "Arguments must be an object"))?;
        if object
            .keys()
            .any(|key| schema["inputSchema"]["properties"].get(key).is_none())
        {
            return Err((-32602, "Unknown calendar argument"));
        }
        let text = |key: &str| {
            args[key]
                .as_str()
                .map(str::to_owned)
                .ok_or((-32602, "Required string argument missing"))
        };
        let result: Result<Value, ApiError> = match name {
            "nexora_calendar_get" => {
                if !object.is_empty() {
                    return Err((-32602, "Calendar lookup takes no arguments"));
                }
                state.run(move |store| store.labor_calendar(&ctx)).await
            }
            "nexora_calendar_activity_list" => {
                let from = text("from")?;
                let to = text("to")?;
                let after = args["after"].as_str().map(str::to_owned);
                let limit = args["limit"].as_u64().unwrap_or(100) as u32;
                state
                    .run(move |store| {
                        store.calendar_activities(&ctx, &from, &to, after.as_deref(), limit)
                    })
                    .await
            }
            "nexora_calendar_activity_get" => {
                let id = text("activity_id")?;
                state
                    .run(move |store| store.calendar_activity(&ctx, &id))
                    .await
            }
            "nexora_calendar_activity_create" | "nexora_calendar_activity_change" => {
                let id = if name.ends_with("_change") {
                    Some(text("activity_id")?)
                } else {
                    None
                };
                let request = text("request_id")?;
                let input = args
                    .get("input")
                    .filter(|value| value.is_object())
                    .cloned()
                    .ok_or((-32602, "Calendar input object required"))?;
                let op = if id.is_some() {
                    "calendar.activity.change"
                } else {
                    "calendar.activity.create"
                };
                let canonical = json!({"activity_id":id,"input":input});
                state
                    .mutate(ctx, op, request, canonical, move |store, actor| {
                        store.save_calendar_activity(actor, id.as_deref(), &input, false)
                    })
                    .await
            }
            "nexora_calendar_activity_cancel" => {
                let id = text("activity_id")?;
                let request = text("request_id")?;
                let revision = args["expected_revision"]
                    .as_i64()
                    .ok_or((-32602, "Expected revision required"))?;
                let input = json!({"expected_revision":revision});
                let canonical = json!({"activity_id":id,"input":input});
                state
                    .mutate(
                        ctx,
                        "calendar.activity.cancel",
                        request,
                        canonical,
                        move |store, actor| {
                            store.save_calendar_activity(actor, Some(&id), &input, true)
                        },
                    )
                    .await
            }
            "nexora_calendar_attendance_respond" => {
                let id = text("activity_id")?;
                let request = text("request_id")?;
                let response = text("response")?;
                let revision = args["expected_revision"]
                    .as_i64()
                    .ok_or((-32602, "Expected revision required"))?;
                let input = json!({"response":response,"expected_revision":revision});
                let canonical = json!({"activity_id":id,"input":input});
                state
                    .mutate(
                        ctx,
                        "calendar.activity.attendance",
                        request,
                        canonical,
                        move |store, actor| store.respond_calendar_activity(actor, &id, &input),
                    )
                    .await
            }
            "nexora_labor_leave_create"
            | "nexora_labor_holiday_propose"
            | "nexora_overtime_create" => {
                let request = text("request_id")?;
                let input = args
                    .get("input")
                    .filter(|value| value.is_object())
                    .cloned()
                    .ok_or((-32602, "Calendar input object required"))?;
                let (op, kind) = match name {
                    "nexora_labor_leave_create" => ("labor.request.create", 0),
                    "nexora_labor_holiday_propose" => ("labor.holiday.propose", 1),
                    _ => ("overtime.request.create", 2),
                };
                state
                    .mutate(
                        ctx,
                        op,
                        request,
                        input.clone(),
                        move |store, actor| match kind {
                            0 => store.create_labor_leave_request(actor, &input),
                            1 => store.propose_labor_holiday(actor, &input),
                            _ => store.create_overtime_request(actor, &input),
                        },
                    )
                    .await
            }
            "nexora_labor_leave_decide"
            | "nexora_labor_holiday_decide"
            | "nexora_overtime_decide" => {
                let id_field = match name {
                    "nexora_labor_leave_decide" => "leave_id",
                    "nexora_labor_holiday_decide" => "holiday_id",
                    _ => "overtime_id",
                };
                let id = text(id_field)?;
                let request = text("request_id")?;
                let input = args
                    .get("input")
                    .filter(|value| value.is_object())
                    .cloned()
                    .ok_or((-32602, "Decision input object required"))?;
                let (op, kind) = match name {
                    "nexora_labor_leave_decide" => ("labor.request.decide", 0),
                    "nexora_labor_holiday_decide" => ("labor.holiday.decide", 1),
                    _ => ("overtime.request.decide", 2),
                };
                let canonical = json!({"id":id,"input":input});
                state
                    .mutate(
                        ctx,
                        op,
                        request,
                        canonical,
                        move |store, actor| match kind {
                            0 => store.decide_labor_request(actor, &id, &input),
                            1 => store.decide_labor_holiday(actor, &id, &input),
                            _ => store.decide_overtime_request(actor, &id, &input),
                        },
                    )
                    .await
            }
            "nexora_calendar_work_blocks_list" => {
                let from = text("from")?;
                let to = text("to")?;
                state
                    .run(move |store| store.personal_work_blocks(&ctx, &from, &to))
                    .await
            }
            "nexora_calendar_work_block_create"
            | "nexora_calendar_work_block_change"
            | "nexora_calendar_work_block_remove" => {
                let id = if name.ends_with("_create") {
                    None
                } else {
                    Some(text("block_id")?)
                };
                let request = text("request_id")?;
                let input = args
                    .get("input")
                    .filter(|value| value.is_object())
                    .cloned()
                    .ok_or((-32602, "Calendar input object required"))?;
                let remove = name.ends_with("_remove");
                let op = if remove {
                    "calendar.work_block.remove"
                } else if id.is_some() {
                    "calendar.work_block.change"
                } else {
                    "calendar.work_block.create"
                };
                let canonical = json!({"block_id":id,"input":input,"remove":remove});
                state
                    .mutate(ctx, op, request, canonical, move |store, actor| {
                        store.save_personal_work_block(actor, id.as_deref(), &input, remove)
                    })
                    .await
            }
            "nexora_overtime_list" => {
                if !object.is_empty() {
                    return Err((-32602, "Overtime lookup takes no arguments"));
                }
                state.run(move |store| store.overtime(&ctx)).await
            }
            _ => return Err((-32601, "Unknown calendar tool")),
        };
        McpToolResult::output(result, structured)
    }
}
