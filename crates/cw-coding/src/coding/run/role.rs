//! A role at work (`Role`): `Ctx::work` asks its model round by round, at
//! most `ROUNDS`, runs each tool call it makes (`call`), asking the user first
//! where the team's permission is Ask (`ask`), and logs each call with what
//! its tool gave, shortened to `LOGGED`, or why it did not run; a stop ends
//! what it waits for at once. A reply cut at the model's limit ends no work, a
//! declined one fails it.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{anyhow, bail};
use cw_core::{Code, Fail};
use cw_library::settings::Permit;
use cw_provider::{self as provider, Call, Finish, Message, Provider, Tool};
use cw_sandbox::Reach;
use serde_json::{Value, json};
use tokio::sync::oneshot;

use super::{Asking, COMMAND_TIME, Ctx, Stopped};
use crate::coding::shown::{StepDetail, StepLine, StepTool};
use crate::tools::gave::Gave;
use crate::tools::{AskKind, ToolAsk, builtin, files, no_such_tool, not_an_object, unreadable};

/// The most rounds of a role's questions to its model.
const ROUNDS: usize = 30;

/// The most of a tool's result that goes into a step's output, in characters.
const LOGGED: usize = 2_000;

/// A role at work: who it is, its step, its model and its tools.
pub(super) struct Role {
    pub(super) who: String,
    pub(super) step: i64,
    pub(super) provider: Provider,
    pub(super) tools: Vec<Tool>,
    /// The tool that ends its work.
    pub(super) finish: &'static str,
    /// Whether words without a call end its work, as their report.
    pub(super) words_end: bool,
}

impl Ctx {
    /// Has `role` work on `task` until it calls its tool that ends, whose
    /// arguments are the answer; words alone end the work of a role that
    /// takes them, as its answer's `summary`.
    pub(super) async fn work(
        &self,
        role: &Role,
        system: &str,
        task: String,
    ) -> anyhow::Result<Value> {
        let provider = &role.provider;
        let http = self.app.http();
        let mut prompt = vec![Message::system(system), Message::user(task)];
        let marking = self
            .stopping(provider::caching::marks(http, provider))
            .await?;
        for _ in 0..ROUNDS {
            // Each round sends the last one's whole prompt again: the system
            // part and all so far are its steady start (`provider::caching`).
            let places = [0, prompt.len() - 1];
            let request = provider::Request {
                tools: &role.tools,
                marks: marking.at(&places),
                usage: true,
                ..provider::Request::default()
            };
            let asked = tokio::select! {
                _ = self.stop.cancelled() => bail!(Stopped),
                asked = provider::ask_request(http, provider, &prompt, request) => asked,
            };
            let mut reply = asked.map_err(|failure| failure.context(role.who.clone()))?;
            loop {
                let piece = tokio::select! {
                    _ = self.stop.cancelled() => bail!(Stopped),
                    piece = reply.next() => piece.map_err(|failure| failure.context(role.who.clone()))?,
                };
                if piece.is_none() {
                    break;
                }
            }
            // The words are the turn's, which goes back to the model as it is.
            let turn = reply.turn();
            let (words, calls) = (turn.text.clone(), turn.calls.clone());
            // Asked without a limit of its length, a cut is the model's own limit, which the step's output tells.
            let cut = reply.ending().finish == Finish::CutOff;
            // A cut with no words (the limit spent thinking or inside a call) is told all the same.
            if !words.trim().is_empty() || cut {
                let said = StepLine::Words {
                    text: words.trim().to_string(),
                    cut,
                };
                let step = role.step;
                self.keep(move |db| crate::coding::log(db, step, &said))
                    .await?;
            }
            if let Some(reason) = &reply.ending().declined {
                let declined = provider::form::declining(provider, reason);
                return Err(anyhow::Error::new(declined).context(role.who.clone()));
            }
            if calls.is_empty() {
                if role.words_end && !cut && !words.trim().is_empty() {
                    return Ok(json!({ "summary": words.trim() }));
                }
                prompt.push(Message::Assistant(turn));
                let nudge = format!("Call `{}` when you are done.", role.finish);
                prompt.push(Message::user(nudge));
                continue;
            }
            prompt.push(Message::Assistant(turn));
            for (at, call) in calls.iter().enumerate() {
                let last = at + 1 == calls.len() || call.name == role.finish;
                let result = match unread(cut, last, call) {
                    Some(why) => self.not_run(role, call, why).await?,
                    None if call.name == role.finish => {
                        // Read above: what fails here is "", a call without arguments.
                        return Ok(serde_json::from_str(&call.arguments).unwrap_or_default());
                    }
                    None => self.call(role, call).await?,
                };
                let call_id = call.id.clone();
                prompt.push(Message::Tool {
                    call_id,
                    text: result,
                });
            }
        }
        bail!(
            Fail::said(
                Code::ModelAnswer,
                format!("{} did not end its work in {ROUNDS} rounds", role.who)
            )
            .with("what", "rounds")
            .with("rounds", ROUNDS)
        )
    }

    /// Tells the model, and the step's output, why `call` did not run.
    async fn not_run(&self, role: &Role, call: &Call, why: Fail) -> anyhow::Result<String> {
        let gave = Gave::of(Err(why.into()));
        let result = gave.for_model();
        let said = StepLine::Called {
            tool: StepTool::Other,
            target: call.name.clone(),
            gave,
            cut: false,
        };
        let step = role.step;
        self.keep(move |db| crate::coding::log(db, step, &said))
            .await?;
        Ok(result)
    }

    /// Runs a tool's call whose arguments can be read, asking the user first
    /// where the team says so. What went wrong is the model's to read, as the
    /// call's result.
    async fn call(&self, role: &Role, call: &Call) -> anyhow::Result<String> {
        // Read by the caller: what fails here is "", a call without arguments.
        let arguments: Value = serde_json::from_str(&call.arguments).unwrap_or_default();
        let permit = self.permit(&call.name);
        let offered = asked(&call.name, &arguments).filter(|_| permit != Permit::Never);
        let Some((kind, what, detail, doing)) = offered else {
            return self.not_run(role, call, no_such_tool()).await;
        };
        let step = role.step;
        let (tool, target) = doing;
        let shown = StepDetail::Tool {
            tool,
            target: target.clone(),
        };
        self.keep(move |db| crate::coding::set_detail(db, step, &shown))
            .await?;
        let refused = permit == Permit::Ask && !self.ask(ToolAsk { kind, what, detail }).await?;
        let gave = match refused {
            true => Gave::Refused,
            false => Gave::of(self.run(call, &arguments).await?),
        };
        let result = gave.for_model();
        let (gave, cut) = gave.shortened(LOGGED);
        let said = StepLine::Called {
            tool,
            target,
            gave,
            cut,
        };
        self.keep(move |db| crate::coding::log(db, step, &said))
            .await?;
        Ok(result)
    }

    /// Runs a call; the outer error is a stop.
    async fn run(&self, call: &Call, arguments: &Value) -> anyhow::Result<anyhow::Result<Gave>> {
        let argument = |name: &str| arguments[name].as_str().unwrap_or_default().to_string();
        let folder = self.started.folder.clone();
        let web = self.app.web();
        let done = match call.name.as_str() {
            builtin::LIST_FILES => files::list(&folder, &argument("path")),
            builtin::READ_FILE => files::read(&folder, &argument("path")),
            builtin::WRITE_FILE => files::write(&folder, &argument("path"), &argument("content")),
            builtin::WEB_SEARCH => self.stopping(web.search(&argument("query"))).await?,
            builtin::READ_WEB_PAGE => self.stopping(web.read(&argument("url"))).await?,
            name => {
                let reach = Reach {
                    network: name == builtin::INSTALL_PACKAGES,
                    programs: true,
                    data: self.app.data_dir().to_path_buf(),
                };
                let command = argument("command");
                let stopped = Arc::new(AtomicBool::new(false));
                let flag = stopped.clone();
                let mut running = tokio::task::spawn_blocking(move || {
                    cw_sandbox::run_with(&folder, &command, COMMAND_TIME, &flag, reach)
                });
                let ran = tokio::select! {
                    _ = self.stop.cancelled() => None,
                    ran = &mut running => Some(ran),
                };
                let Some(ran) = ran else {
                    stopped.store(true, Ordering::Relaxed);
                    // The command ends at once, then the step's folder is
                    // read: what it wrote till then is in the checkpoint.
                    // Ignored: what it ran to does not matter once stopped.
                    let _ = running.await;
                    bail!(Stopped)
                };
                let ran = ran?;
                ran.map(|ran| Gave::ran(ran, COMMAND_TIME))
            }
        };
        Ok(done)
    }

    async fn stopping<T>(&self, work: impl Future<Output = T>) -> anyhow::Result<T> {
        tokio::select! {
            _ = self.stop.cancelled() => bail!(Stopped),
            done = work => Ok(done),
        }
    }

    /// Asks the user whether a call may run, and waits for the answer.
    async fn ask(&self, ask: ToolAsk) -> anyhow::Result<bool> {
        let (answer, answered) = oneshot::channel();
        if let Some(running) = self.app.tasks().get_mut(&self.started.id) {
            running.asking = Some(Asking { ask, answer });
        }
        self.tell();
        let allowed = tokio::select! {
            _ = self.stop.cancelled() => Err(anyhow!(Stopped)),
            allowed = answered => Ok(allowed.unwrap_or(false)),
        };
        if let Some(running) = self.app.tasks().get_mut(&self.started.id) {
            running.asking = None;
        }
        self.tell();
        allowed
    }
}

/// What the tool call `name` with `arguments` asks: the kind of ask, what it is
/// called on, its detail (a file's content) and the step it shows. None where
/// the team has no such tool.
fn asked(name: &str, arguments: &Value) -> Option<(AskKind, String, String, (StepTool, String))> {
    let (kind, tool, key) = match name {
        builtin::LIST_FILES => (AskKind::Read, StepTool::ListFiles, "path"),
        builtin::READ_FILE => (AskKind::Read, StepTool::ReadFile, "path"),
        builtin::WRITE_FILE => (AskKind::Write, StepTool::WriteFile, "path"),
        builtin::RUN_COMMAND => (AskKind::Command, StepTool::RunCommand, "command"),
        builtin::INSTALL_PACKAGES => (AskKind::Install, StepTool::InstallPackages, "command"),
        builtin::WEB_SEARCH => (AskKind::Web, StepTool::WebSearch, "query"),
        builtin::READ_WEB_PAGE => (AskKind::Web, StepTool::ReadWebPage, "url"),
        _ => return None,
    };
    let argument = |name: &str| arguments[name].as_str().unwrap_or_default().to_string();
    let target = argument(key);
    let detail = match name {
        builtin::WRITE_FILE => argument("content"),
        _ => String::new(),
    };
    Some((kind, target.clone(), detail, (tool, target)))
}

/// Why `call` is not run, where its arguments cannot be read. Cut before its
/// first argument, a call has none, which is no answer: "", or on Anthropic's
/// form the "{}" its start gave. Only the `last` call (or the finishing one)
/// of a `cut` reply can be cut so; an earlier one of a tool without arguments
/// is whole.
fn unread(cut: bool, last: bool, call: &Call) -> Option<Fail> {
    let none = match call.arguments.trim() {
        "" => true,
        "{}" => last,
        _ => false,
    };
    match cut && none {
        true => not_an_object(""),
        false => unreadable(call),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cut_reply_fails_only_its_last_call_without_arguments() {
        let call = |arguments: &str| Call {
            arguments: arguments.to_string(),
            ..Call::default()
        };
        let failed = |cut, last, arguments| unread(cut, last, &call(arguments)).is_some();
        // Cut: "" fails anywhere, "{}" only as the last call.
        assert!(failed(true, false, ""));
        assert!(failed(true, true, "{}"));
        assert!(!failed(true, false, "{}"));
        // Whole: a tool without arguments runs; only what is no object fails.
        assert!(!failed(false, true, ""));
        assert!(!failed(false, true, "{}"));
        assert!(failed(false, false, "{\"path\":"));
        assert!(!failed(true, true, "{\"path\":\"a\"}"));
    }
}
