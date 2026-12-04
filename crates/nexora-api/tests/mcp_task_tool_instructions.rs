use serde_json::Value;

fn tool_description(tools: &str, name: &str) -> String {
    let tools: Vec<Value> = serde_json::from_str(tools).unwrap();
    tools.iter().find(|tool| tool["name"] == name).unwrap()["description"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn task_creation_instructs_agents_to_upload_or_confirm_evidence() {
    let description = tool_description(
        include_str!("../schemas/work_item_tools.json"),
        "nexora_task_create",
    );

    assert!(description.contains("screenshots, images, files, or other evidence"));
    assert!(description.contains("upload every provided item"));
    assert!(description.contains("ask the user whether they want it uploaded"));
}

#[test]
fn task_completion_tools_explain_parent_and_subtask_rules() {
    let transition = tool_description(
        include_str!("../schemas/work_item_tools.json"),
        "nexora_task_transition",
    );
    let general_complete = tool_description(
        include_str!("../schemas/task_lifecycle_tools.json"),
        "nexora_task_general_complete",
    );

    for description in [&transition, &general_complete] {
        let description = description.to_lowercase();

        assert!(description.contains("unfinished subtasks"));
        assert!(description.contains("subtasks can be completed independently"));
        assert!(description.contains("nexora_task_relations_get"));
    }
}
