//! A coding role's replies that are no answer: cut at the model's limit,
//! declined, a call that cannot be taken; and what its step's output keeps.
//! The stand-in for the model's server is `common/team.rs`.

use crate::common::Folder;
use crate::common::server::start;
use crate::common::team::{Team, calls, calls_with, chat_at, ended, report, start_task, tools_on};
use serde_json::{Value, json};

/// A stream of one `choice`.
fn said(choice: Value) -> String {
    let piece = json!({ "choices": [choice] });
    format!("data: {piece}\n\ndata: [DONE]\n\n")
}

fn plan() -> String {
    calls(
        "plan",
        json!({ "steps": ["Write b.txt"], "test_command": "" }),
    )
}

fn verdict() -> String {
    calls("verdict", json!({ "passed": true, "notes": "Well made." }))
}

/// A task run to its end by the answers of each role, in a folder whose
/// `a.txt` is longer than a call's result is logged.
async fn run(
    name: &str,
    planner: Vec<String>,
    worker: Vec<String>,
    auditor: Vec<String>,
) -> (Value, Team) {
    let server = start().await;
    let folder = Folder::new(name);
    std::fs::write(folder.0.join("a.txt"), "a".repeat(3_000)).unwrap();
    let ok = said(json!({ "delta": { "content": "OK" } }));
    let team = Team::start(vec![
        ("planner", planner),
        ("worker", worker),
        ("auditor", auditor),
        // The small question that turns thinking off.
        ("other", vec![ok]),
    ])
    .await;
    tools_on(&server, &folder, false).await;
    let chat = chat_at(&server, &team).await;
    let task = start_task(&server, &chat, &folder, None).await;
    (ended(&server, &task).await, team)
}

#[tokio::test]
async fn role_a_workers_words_cut_at_the_limit_do_not_end_its_step() {
    let cut = said(json!({ "delta": { "content": "Now I wri" }, "finish_reason": "length" }));
    let (task, team) = run(
        "role-cut",
        vec![plan()],
        vec![cut, report("Wrote it.")],
        vec![verdict()],
    )
    .await;
    assert_eq!(task["state"], "done", "{task:#}");
    let worker = team.asked("worker");
    assert_eq!(worker.len(), 2);
    assert!(worker[1]["messages"].to_string().contains("Call `report`"));
    assert!(
        team.asked("auditor")[0]["messages"]
            .to_string()
            .contains("Wrote it.")
    );
}

#[tokio::test]
async fn role_a_finishing_call_that_cannot_be_read_is_asked_for_again() {
    // Cut before its first argument: no arguments at all.
    let call = json!({ "index": 0, "id": "call_1", "type": "function", "function": { "name": "verdict", "arguments": "" } });
    let none = said(json!({ "delta": { "tool_calls": [call] }, "finish_reason": "length" }));
    let (task, team) = run(
        "role-finish",
        vec![calls_with("plan", r#"{"steps": ["Wri"#), plan()],
        vec![
            calls_with("report", r#"{"summary": "Wr"#),
            report("Wrote it."),
        ],
        vec![none, verdict()],
    )
    .await;
    assert_eq!(task["state"], "done", "{task:#}");
    for role in ["planner", "worker", "auditor"] {
        let asked = team.asked(role);
        assert_eq!(asked.len(), 2, "{role}");
        let told = asked[1]["messages"].to_string();
        assert!(told.contains("not valid JSON"), "{role}: {told}");
    }
}

#[tokio::test]
async fn role_a_call_cut_before_its_first_argument_is_no_answer_as_an_empty_object_either() {
    // As Anthropic's form gives it, after a whole call of a tool without arguments.
    let cut = |names: &[&str]| {
        let calls: Vec<Value> = names
            .iter()
            .enumerate()
            .map(|(at, name)| json!({ "index": at, "id": format!("call_{at}"), "type": "function", "function": { "name": name, "arguments": "{}" } }))
            .collect();
        said(json!({ "delta": { "tool_calls": calls }, "finish_reason": "length" }))
    };
    let (task, team) = run(
        "role-empty-object",
        vec![cut(&["list_files", "plan"]), plan()],
        vec![cut(&["report"]), report("Wrote it.")],
        vec![cut(&["verdict"]), verdict()],
    )
    .await;
    assert_eq!(task["state"], "done", "{task:#}");
    for role in ["planner", "worker", "auditor"] {
        let asked = team.asked(role);
        assert_eq!(asked.len(), 2, "{role}");
        let messages = asked[1]["messages"].as_array().unwrap();
        let told = messages.last().unwrap().to_string();
        assert!(told.contains("not valid JSON"), "{role}: {told}");
    }
    let planner = &team.asked("planner")[1]["messages"];
    let listed = &planner.as_array().unwrap()[planner.as_array().unwrap().len() - 2];
    assert!(listed.to_string().contains("a.txt"), "{listed}");
}

#[tokio::test]
async fn role_a_declined_reply_fails_the_task_at_once_as_the_models_refusal() {
    let declined = said(json!({ "delta": {}, "finish_reason": "content_filter" }));
    let (task, team) = run("role-declined", vec![declined], vec![], vec![]).await;
    assert_eq!(task["state"], "failed");
    assert_eq!(task["error"]["code"], "model_declined", "{task:#}");
    assert_eq!(task["error"]["details"]["model"], "big-model", "{task:#}");
    assert_eq!(team.asked("planner").len(), 1);
}

#[tokio::test]
async fn role_a_call_that_does_not_run_is_a_line_of_its_step() {
    let (task, _) = run(
        "role-call",
        vec![
            calls("fly", json!({ "path": "b.txt" })),
            calls_with("read_file", r#"{"pa"#),
            plan(),
        ],
        vec![report("Wrote it.")],
        vec![verdict()],
    )
    .await;
    let output = task["steps"][0]["output"].as_array().unwrap();
    for (line, (name, code)) in [("fly", "not_found"), ("read_file", "not_readable")]
        .into_iter()
        .enumerate()
    {
        let said = &output[line];
        assert_eq!(said["kind"], "called", "{said}");
        assert_eq!(said["target"], name, "{said}");
        assert_eq!(said["gave"]["error"]["code"], code, "{said}");
    }
}

#[tokio::test]
async fn role_the_plan_and_the_notes_are_kept_past_the_output_limit() {
    let reads: Vec<Value> = (0..60)
        .map(|at| json!({ "index": at, "id": format!("call_{at}"), "type": "function", "function": { "name": "read_file", "arguments": r#"{"path": "a.txt"}"# } }))
        .collect();
    let reads = said(json!({ "delta": { "tool_calls": reads } }));
    let (task, _) = run(
        "role-full",
        vec![reads.clone(), reads.clone(), plan()],
        vec![report("Wrote it.")],
        vec![reads.clone(), reads, verdict()],
    )
    .await;
    let output = |step: usize| task["steps"][step]["output"].as_array().unwrap();
    // The limit was reached: not each call is kept.
    assert!(output(0).len() < 120, "{}", output(0).len());
    let last = |step: usize| output(step).last().unwrap();
    assert_eq!(last(0)["kind"], "plan", "{}", last(0));
    assert_eq!(last(2)["text"], "Well made.", "{}", last(2));
}
