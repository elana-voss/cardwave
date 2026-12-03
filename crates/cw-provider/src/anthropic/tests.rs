use serde_json::{Value, json};

use super::body;
use crate::caching::Marks;
use crate::messages::{Message, ThinkingBlock, Turn};
use crate::steps::{self, Step};
use crate::{Call, Provider, Request, Shape, Tool};

const ANTHROPIC: &str = "https://api.anthropic.com/v1";

/// Claude at Anthropic, its output limit known, its thinking off.
fn claude() -> Provider {
    let mut provider = Provider::new(ANTHROPIC, "", "claude-opus-5");
    provider.output_limit = Some(64000);
    provider.listed.thinks = Some(true);
    provider.thinking = steps::Thinking::Step(Step::Off);
    provider
}

fn sent(provider: &Provider, prompt: &[Message], request: &Request) -> Value {
    body(provider, prompt, request).unwrap()
}

fn call() -> Call {
    Call {
        id: "toolu_1".into(),
        name: "roll".into(),
        arguments: r#"{"sides":6}"#.into(),
    }
}

#[test]
fn leading_system_messages_are_the_system_and_a_later_one_joins_its_user_turn() {
    let prompt = [
        Message::system("Be kind."),
        Message::system("You are Ada."),
        Message::user("Hi"),
        Message::assistant("Hello"),
        Message::system("It is night."),
        Message::user("Bye"),
        Message::system("Stay in character."),
    ];
    let body = sent(&claude(), &prompt, &Request::default());
    let text = |text: &str| json!({ "type": "text", "text": text });
    assert_eq!(
        body["system"],
        json!([text("Be kind."), text("You are Ada.")])
    );
    assert_eq!(
        body["messages"],
        json!([
            { "role": "user", "content": [text("Hi")] },
            { "role": "assistant", "content": [text("Hello")] },
            { "role": "user", "content": [text("It is night."), text("Bye"), text("Stay in character.")] },
        ])
    );
    assert_eq!(body["stream"], true);
    assert_eq!(body["model"], "claude-opus-5");
}

/// A reply asked in a chat with no message yet: the prompt is system messages
/// alone, and Anthropic refuses an empty `messages`.
#[test]
fn a_prompt_of_only_system_messages_ends_on_its_last_as_the_user_turn() {
    let prompt = [
        Message::system("You are Ada."),
        Message::system("There is no message yet."),
        Message::system(" "),
    ];
    let body = sent(&claude(), &prompt, &Request::default());
    let text = |text: &str| json!({ "type": "text", "text": text });
    assert_eq!(body["system"], json!([text("You are Ada.")]));
    assert_eq!(
        body["messages"],
        json!([{ "role": "user", "content": [text("There is no message yet.")] }])
    );
}

/// A chat that opens on a card's greeting: the first turn after the leading
/// system messages is the model's, and goes as given. Anthropic's Messages
/// reference (api/messages/create, `messages`) asks only "a `role` and
/// `content`" of each message, "multiple `user` and `assistant` messages",
/// and names no first role; no user turn is made up before the greeting.
#[test]
fn a_prompt_opening_on_the_models_turn_sends_it_first() {
    let prompt = [
        Message::system("You are Ada."),
        Message::assistant("Welcome to the inn."),
        Message::user("Hi"),
    ];
    let body = sent(&claude(), &prompt, &Request::default());
    let text = |text: &str| json!({ "type": "text", "text": text });
    assert_eq!(body["system"], json!([text("You are Ada.")]));
    assert_eq!(
        body["messages"],
        json!([
            { "role": "assistant", "content": [text("Welcome to the inn.")] },
            { "role": "user", "content": [text("Hi")] },
        ])
    );
}

#[test]
fn pictures_go_as_image_blocks_after_the_words() {
    let prompt = [Message::User {
        text: "Look.".into(),
        pictures: vec![
            "data:image/png;base64,AA==".into(),
            "https://example.com/a.jpg".into(),
        ],
    }];
    let content = &sent(&claude(), &prompt, &Request::default())["messages"][0]["content"];
    assert_eq!(content[0], json!({ "type": "text", "text": "Look." }));
    assert_eq!(
        content[1],
        json!({ "type": "image", "source": { "type": "base64", "media_type": "image/png", "data": "AA==" } })
    );
    assert_eq!(
        content[2],
        json!({ "type": "image", "source": { "type": "url", "url": "https://example.com/a.jpg" } })
    );
}

#[test]
fn the_models_turn_goes_back_with_its_thinking_and_calls_and_the_answers_lead_the_next_turn() {
    let turn = Turn {
        text: "Let me roll.".into(),
        thinking: vec![
            ThinkingBlock::Signed {
                text: "A die decides.".into(),
                signature: "sig".into(),
            },
            ThinkingBlock::Redacted {
                data: "opaque".into(),
            },
        ],
        calls: vec![call()],
    };
    let prompt = [
        Message::user("Roll."),
        Message::Assistant(turn),
        Message::Tool {
            call_id: "toolu_1".into(),
            text: "4".into(),
        },
        Message::system("Answer in a word."),
    ];
    let messages = &sent(&claude(), &prompt, &Request::default())["messages"];
    assert_eq!(
        messages[1]["content"],
        json!([
            { "type": "thinking", "thinking": "A die decides.", "signature": "sig" },
            { "type": "redacted_thinking", "data": "opaque" },
            { "type": "text", "text": "Let me roll." },
            { "type": "tool_use", "id": "toolu_1", "name": "roll", "input": { "sides": 6 } },
        ])
    );
    assert_eq!(
        messages[2]["content"],
        json!([
            { "type": "tool_result", "tool_use_id": "toolu_1", "content": "4" },
            { "type": "text", "text": "Answer in a word." },
        ])
    );
}

#[test]
fn a_last_round_lists_its_tools_not_to_be_called() {
    let tools = [Tool {
        name: "roll".into(),
        description: "Rolls a die.".into(),
        parameters: json!({ "type": "object", "properties": {} }),
    }];
    let last = Request {
        tools: &tools,
        tools_off: true,
        ..Request::default()
    };
    let body = sent(&claude(), &[Message::user("Roll.")], &last);
    assert_eq!(
        body["tools"],
        json!([{ "name": "roll", "description": "Rolls a die.",
            "input_schema": { "type": "object", "properties": {} } }])
    );
    assert_eq!(body["tool_choice"], json!({ "type": "none" }));
}

#[test]
fn a_step_of_thinking_is_sent_as_the_model_takes_it() {
    let at = |step: Step, adaptive: Option<bool>, efforts: Option<&[&str]>| {
        let mut provider = claude();
        provider.thinking = steps::Thinking::Step(step);
        provider.listed.adaptive = adaptive;
        provider.listed.efforts =
            efforts.map(|efforts| efforts.iter().map(|e| e.to_string()).collect());
        sent(&provider, &[Message::user("Hi")], &Request::default())
    };
    let all: &[&str] = &["low", "medium", "high", "xhigh", "max"];
    // Claude 5: adaptive, its summary shown, the effort it lists.
    let five = at(Step::Deep, Some(true), Some(all));
    assert_eq!(
        five["thinking"],
        json!({ "type": "adaptive", "display": "summarized" })
    );
    assert_eq!(five["output_config"], json!({ "effort": "high" }));
    // Claude 4.5 without effort: a budget, no effort.
    let older = at(Step::Light, Some(false), Some(&[]));
    assert_eq!(
        older["thinking"],
        json!({ "type": "enabled", "budget_tokens": 1024 })
    );
    assert!(older.get("output_config").is_none());
    // Unknown to the list: adaptive, the effort of its level.
    let unknown = at(Step::Normal, None, None);
    assert_eq!(unknown["thinking"]["type"], "adaptive");
    assert_eq!(unknown["output_config"], json!({ "effort": "medium" }));
    let off = at(Step::Off, Some(true), Some(all));
    assert_eq!(off["thinking"], json!({ "type": "disabled" }));
    // A model that refuses thinking turned off (Opus 5.5) is offered no Off
    // and, kept at Off, is sent its middle step.
    let mut always = claude();
    always.listed.adaptive = Some(true);
    always.listed.mandatory = true;
    let steps::Offer::Steps(offered) = steps::offer(&always) else {
        panic!("no steps");
    };
    assert!(!offered.contains(&Step::Off));
    let sent = sent(&always, &[Message::user("Hi")], &Request::default());
    assert_eq!(sent["thinking"]["type"], "adaptive");
}

#[test]
fn off_is_between_tools_where_the_list_says_so_and_no_level_sends_enabled_to_an_adaptive_only_model()
 {
    // Sonnet 5.5 as Anthropic's list tells it: adaptive only, Off by `between_tools`.
    let at = |step: Step| {
        let mut provider = claude();
        provider.thinking = steps::Thinking::Step(step);
        provider.listed.adaptive = Some(true);
        provider.listed.between_tools = true;
        provider.listed.efforts = Some(
            ["low", "medium", "high", "xhigh", "max"]
                .map(String::from)
                .to_vec(),
        );
        sent(&provider, &[Message::user("Hi")], &Request::default())
    };
    let steps::Offer::Steps(offered) = steps::offer(&{
        let mut provider = claude();
        provider.listed.adaptive = Some(true);
        provider.listed.between_tools = true;
        provider
    }) else {
        panic!("no steps");
    };
    assert!(offered.contains(&Step::Off));
    let off = at(Step::Off);
    assert_eq!(off["thinking"], json!({ "type": "between_tools" }));
    // No effort goes with it: `xhigh` and `max` are refused with thinking off.
    assert!(off.get("output_config").is_none(), "{off}");
    for step in [Step::Light, Step::Normal, Step::Deep] {
        let sent = at(step);
        assert_eq!(sent["thinking"]["type"], "adaptive", "{step:?}");
        assert!(sent["thinking"].get("budget_tokens").is_none(), "{step:?}");
    }
}

#[test]
fn a_reply_shape_and_an_effort_share_the_output_config_and_no_sampling_is_sent() {
    let mut provider = claude();
    provider.thinking = steps::Thinking::Step(Step::Normal);
    provider.listed.efforts = Some(vec!["medium".into()]);
    provider.sampling.temperature = Some(0.8);
    provider.sampling.top_p = Some(0.9);
    let schema = json!({ "type": "object" });
    let shape = Shape {
        name: "rank",
        schema: &schema,
    };
    let shaped = Request {
        shape: Some(shape),
        ..Request::default()
    };
    let body = sent(&provider, &[Message::user("Rank.")], &shaped);
    assert_eq!(
        body["output_config"],
        json!({ "format": { "type": "json_schema", "schema": schema }, "effort": "medium" })
    );
    for sampling in ["temperature", "top_p", "response_format"] {
        assert!(body.get(sampling).is_none(), "{sampling}");
    }
}

#[test]
fn max_tokens_is_the_reply_limit_with_the_budget_else_the_output_limit() {
    let hi = [Message::user("Hi")];
    let mut limited = claude();
    limited.reply_limit = Some(300);
    assert_eq!(sent(&limited, &hi, &Request::default())["max_tokens"], 300);
    let mut budgeted = limited.clone();
    budgeted.thinking = steps::Thinking::Step(Step::Light);
    budgeted.listed.adaptive = Some(false);
    let both = sent(&budgeted, &hi, &Request::default());
    assert_eq!(both["max_tokens"], 1324);
    assert_eq!(both["thinking"]["budget_tokens"], 1024);
    // Adaptive thinking is given the step's budget as room too, sending none.
    budgeted.listed.adaptive = Some(true);
    let adaptive = sent(&budgeted, &hi, &Request::default());
    assert_eq!(adaptive["max_tokens"], 1324);
    assert_eq!(adaptive["thinking"].get("budget_tokens"), None);
    // The model's own limit, the budget below it.
    let mut deep = claude();
    deep.output_limit = Some(8000);
    deep.thinking = steps::Thinking::Step(Step::Deep);
    deep.listed.adaptive = Some(false);
    let within = sent(&deep, &hi, &Request::default());
    assert_eq!(within["max_tokens"], 8000);
    assert_eq!(within["thinking"]["budget_tokens"], 7999);
    let mut unknown = claude();
    unknown.output_limit = None;
    let error = body(&unknown, &hi, &Request::default()).unwrap_err();
    let failed = cw_core::coded(&error).unwrap();
    assert!(failed.has("what", "output_limit"));
    assert!(failed.has("model", "claude-opus-5"));
}

#[test]
fn a_mark_lands_on_the_last_block_that_is_neither_thinking_nor_empty() {
    let thought = Turn {
        text: String::new(),
        thinking: vec![ThinkingBlock::Signed {
            text: "Hm.".into(),
            signature: "sig".into(),
        }],
        calls: vec![call()],
    };
    let only_thought = Turn {
        thinking: thought.thinking.clone(),
        ..Turn::default()
    };
    let prompt = [
        Message::system("Be kind."),
        Message::user("Roll."),
        Message::Assistant(thought),
        Message::Tool {
            call_id: "toolu_1".into(),
            text: "4".into(),
        },
        Message::Assistant(only_thought),
        Message::user("Bye"),
    ];
    let marked = Request {
        marks: Marks(&[0, 2, 4]),
        ..Request::default()
    };
    let body = sent(&claude(), &prompt, &marked);
    let ephemeral = json!({ "type": "ephemeral" });
    assert_eq!(body["system"][0]["cache_control"], ephemeral);
    let messages = &body["messages"];
    assert!(messages[0]["content"][0]["cache_control"].is_null());
    let called = &messages[1]["content"];
    assert!(called[0]["cache_control"].is_null());
    assert_eq!(called[1]["type"], "tool_use");
    assert_eq!(called[1]["cache_control"], ephemeral);
    let thought_only = &messages[3]["content"];
    assert!(thought_only[0]["cache_control"].is_null());
}

/// A continued reply's prompt ends on the instruction to go on, a user turn,
/// which is only in the request.
#[test]
fn a_continued_reply_ends_on_a_user_turn() {
    let prompt = [
        Message::system("Be kind."),
        Message::user("Tell a tale."),
        Message::assistant("Once upon"),
        Message::user("[Continue your last message without repeating its original content.]"),
        Message::system("Stay in character."),
    ];
    let messages = &sent(&claude(), &prompt, &Request::default())["messages"];
    let last = &messages[messages.as_array().unwrap().len() - 1];
    assert_eq!(last["role"], "user");
    assert_eq!(last["content"][1]["text"], "Stay in character.");
}

#[test]
fn a_call_cut_off_goes_back_with_no_arguments_and_blank_words_go_as_none() {
    let cut = Turn {
        text: "

"
        .into(),
        calls: vec![Call {
            arguments: r#"{"sides":"#.into(),
            ..call()
        }],
        ..Turn::default()
    };
    let prompt = [Message::user("Roll"), Message::Assistant(cut)];
    let body = sent(&claude(), &prompt, &Request::default());
    let blocks = &body["messages"][1]["content"];
    assert_eq!(blocks.as_array().map(Vec::len), Some(1), "{blocks}");
    assert_eq!(blocks[0]["input"], json!({}));
}

#[test]
fn a_claude_model_whose_list_is_unread_takes_each_level_s_effort() {
    // Its list not read: taken for the newest Claude, adaptive and taking every effort,
    // so Light, Normal and Deep each send their own effort, as the levels it is offered.
    let mut unread = claude();
    unread.listed = steps::Listed::default();
    assert_eq!(
        steps::offer(&unread),
        steps::Offer::Steps(vec![Step::Off, Step::Light, Step::Normal, Step::Deep])
    );
    for (step, effort) in [
        (Step::Light, "low"),
        (Step::Normal, "medium"),
        (Step::Deep, "high"),
    ] {
        unread.thinking = steps::Thinking::Step(step);
        let sent = sent(&unread, &[Message::user("Hi")], &Request::default());
        assert_eq!(sent["thinking"]["type"], "adaptive", "{step:?}");
        assert_eq!(
            sent["output_config"],
            json!({ "effort": effort }),
            "{step:?}"
        );
    }
    // Its list read and naming no effort, an adaptive model offers no levels that would send the same.
    let mut none = claude();
    none.listed.adaptive = Some(true);
    none.listed.efforts = Some(Vec::new());
    assert_eq!(steps::offer(&none), steps::Offer::Switch);
}
