//! The transport: the program running, and a session of it for each request.
#![expect(clippy::result_large_err, reason = "rig's provider error is rig's")]

use std::{path::PathBuf, sync::Arc};

use agent_client_protocol::{
    AcpAgent, AcpAgentConfig, Agent, Client, ConnectTo, Error, ErrorCode,
    schema::ProtocolVersion,
    util::MatchDispatch,
    v1::{
        ActiveSession, ConnectionTo, Dispatch, SessionMessage,
        schema::{
            CloseSessionRequest, ContentBlock, ContentChunk, Implementation, InitializeRequest,
            NewSessionRequest, NewSessionResponse, PromptResponse, SessionConfigValueId,
            SessionNotification, SessionUpdate, SetSessionConfigOptionRequest, StopReason,
            ToolCall,
        },
    },
};
use anyhow::{Context as _, Result, bail};
use rig_core::{
    completion::Usage,
    driver::{Exchange, Opened, Opening, Transport},
    error::{ErrorKind, ErrorReport, ProviderError},
};
use serde_json::json;
use tempfile::TempDir;
use tokio::sync::{Mutex, oneshot};

use super::{
    program,
    wire::{Acp, Ask},
};
use crate::reply::Part;

/// A model's process, started for its first request and again for the next one
/// after it ends.
#[derive(Clone, Default)]
pub(super) struct Agy(Arc<Mutex<Option<Arc<Process>>>>);

impl Agy {
    async fn process(&self) -> Result<Arc<Process>> {
        let mut held = self.0.lock().await;
        if let Some(process) = &*held
            && !process.connection.is_incoming_closed()
        {
            return Ok(Arc::clone(process));
        }
        let process = Arc::new(Process::start(program::get().await?).await?);
        Ok(Arc::clone(held.insert(process)))
    }
}

impl Transport<Acp> for Agy {
    fn send(&self, ask: Ask, _exchange: Exchange) -> Opening<Part> {
        let agy = self.clone();
        Opening::new(async move {
            let process = agy
                .process()
                .await
                .map_err(|error| ProviderError::Provider(format!("{error:#}")))?;
            let session = Session::ask(process, ask).await.map_err(failed)?;
            Ok(Opened::new(futures::stream::unfold(
                session,
                async |mut session| Some((session.next().await, session)),
            )))
        })
    }
}

/// Why the program refused a request.
pub(super) fn failed(error: Error) -> ProviderError {
    ProviderError::Provider(match error.code == ErrorCode::AUTH_REQUIRED {
        true => "Antigravity isn't signed in".to_owned(),
        false => format!("Antigravity: {error}"),
    })
}

/// A running program, which ends when this is dropped, and its folder with it.
/// Its input closes with Koharu, however Koharu ends, which ends it too.
pub(super) struct Process {
    connection: ConnectionTo<Agent>,
    folder: PathBuf,
    /// The tool its agent may reach for, if any.
    tool: Option<&'static str>,
    _running: oneshot::Sender<()>,
}

impl Process {
    /// Starts `program` in a new folder, whose `gemini` it has in place of the
    /// user's `~/.gemini`: their rules, hooks and MCP servers stay out of it,
    /// and the conversations it saves out of their history. Their sign-in is
    /// in the OS credential store, where the program finds it.
    pub(super) async fn start(program: PathBuf) -> Result<Self> {
        Self::launch(program, tempfile::tempdir()?, &[]).await
    }

    /// Starts `program` as [`Process::start`] does, but as the agent `name`
    /// that `folder` describes, whose one tool is `tool`.
    pub(super) async fn agent(
        program: PathBuf,
        folder: TempDir,
        name: &str,
        tool: &'static str,
    ) -> Result<Self> {
        let process = Self::launch(program, folder, &["--agent", name, "--sandbox"]).await?;
        Ok(Self {
            tool: Some(tool),
            ..process
        })
    }

    async fn launch(program: PathBuf, folder: TempDir, arguments: &[&str]) -> Result<Self> {
        let path = folder.path().to_str().context("a path isn't Unicode")?;
        let config = AcpAgentConfig::new(program)
            .args(["acp", "--disable-telemetry"])
            .args(arguments.iter().copied())
            .arg(format!("--gemini-dir={path}/gemini"))
            .env("AGY_CLI_DISABLE_AUTO_UPDATE", "true")
            // The sign-in answers, not a key of the user's environment.
            .env("GEMINI_API_KEY", "")
            .env("GOOGLE_API_KEY", "");
        Self::connect(AcpAgent::new(config), folder).await
    }

    /// Speaks to `agent`, which works in `folder`.
    async fn connect(agent: impl ConnectTo<Client> + 'static, folder: TempDir) -> Result<Self> {
        let path = folder.path().to_owned();
        let (ready, connected) = oneshot::channel();
        let (running, dropped) = oneshot::channel::<()>();
        let hello = InitializeRequest::new(ProtocolVersion::V1)
            .client_info(Implementation::new("koharu", env!("CARGO_PKG_VERSION")));
        let serve = async move |connection: ConnectionTo<Agent>| {
            connection.send_request(hello).block_task().await?;
            let _ = ready.send(connection.clone());
            tokio::select! {
                _ = dropped => {}
                () = connection.incoming_closed() => {}
            }
            Ok(())
        };
        let process = tokio::spawn(async move {
            let ended = Client.v1().connect_with(agent, serve).await;
            drop(folder);
            ended.inspect_err(|error| tracing::warn!("Antigravity ended: {error}"))
        });
        let Ok(connection) = connected.await else {
            process.await??;
            bail!("Antigravity ended as it started");
        };
        Ok(Self {
            connection,
            folder: path,
            tool: None,
            _running: running,
        })
    }
}

/// A request's session, which closes when this is dropped, ending its reply.
pub(super) struct Session {
    active: ActiveSession<'static, Agent>,
    /// Kept running while the session is read.
    process: Arc<Process>,
}

impl Drop for Session {
    fn drop(&mut self) {
        let close = CloseSessionRequest::new(self.active.session_id().clone());
        let _ = self
            .active
            .connection()
            .prepare_request_to(Agent, close)
            .detach();
    }
}

impl Session {
    /// A new session with `system` as its system prompt.
    pub(super) async fn open(
        process: Arc<Process>,
        system: &str,
    ) -> Result<(Self, NewSessionResponse), Error> {
        let mut request = NewSessionRequest::new(&process.folder);
        request.meta = json!({"antigravity": {"systemPrompt": {"append": system}}})
            .as_object()
            .cloned();
        let opened = process
            .connection
            .build_session_from(request)
            .block_task()
            .start_session()
            .await?;
        let session = Self {
            active: opened.session,
            process,
        };
        Ok((session, opened.response))
    }

    /// `ask` in a session of its own.
    async fn ask(process: Arc<Process>, ask: Ask) -> Result<Self, Error> {
        let (mut session, _) = Self::open(process, &ask.system).await?;
        let active = &mut session.active;
        for (option, value) in ask.options {
            let set = SetSessionConfigOptionRequest::new(
                active.session_id().clone(),
                option,
                SessionConfigValueId::from(value),
            );
            active
                .connection()
                .send_request_to(Agent, set)
                .block_task()
                .await?;
        }
        session.prompt(ask.prompt)?;
        Ok(session)
    }

    /// Asks `prompt`, whose reply is read next.
    pub(super) fn prompt(&mut self, prompt: Vec<ContentBlock>) -> Result<(), Error> {
        self.active.send_prompt_blocks(prompt)
    }

    /// The reply's next part.
    pub(super) async fn next(&mut self) -> Result<Part, ProviderError> {
        loop {
            let part = match self.active.read_update().await.map_err(failed)? {
                SessionMessage::PromptResponse(ended) => Some(end(&ended.map_err(failed)?)?),
                SessionMessage::Message(message) => {
                    said(message, self.process.tool).await.map_err(failed)?
                }
                _ => None,
            };
            if let Some(part) = part {
                return Ok(part);
            }
        }
    }
}

/// What `message` adds to the reply, if anything. What the agent asks for, such
/// as a permission, is refused, and a tool it reaches for, but its own `tool`,
/// ends the reply, as a page's text isn't to be trusted with one.
async fn said(message: Dispatch, tool: Option<&str>) -> Result<Option<Part>, Error> {
    let mut part = None;
    MatchDispatch::new(message.into_raw())
        .if_notification(async |said: SessionNotification| {
            part = match said.update {
                SessionUpdate::AgentMessageChunk(ContentChunk {
                    content: ContentBlock::Text(text),
                    ..
                }) => Some(Part::Text(text.text)),
                SessionUpdate::AgentThoughtChunk(ContentChunk {
                    content: ContentBlock::Text(text),
                    ..
                }) => Some(Part::Reasoning(text.text)),
                SessionUpdate::ToolCall(ToolCall {
                    name: Some(name), ..
                }) if Some(name.as_str()) == tool => None,
                // One of a call let through above, as any other ended the reply.
                SessionUpdate::ToolCallUpdate(_) if tool.is_some() => None,
                SessionUpdate::ToolCall(_) | SessionUpdate::ToolCallUpdate(_) => {
                    return Err(Error::internal_error().data("it reached for a tool"));
                }
                _ => None,
            };
            Ok(())
        })
        .await
        .otherwise_ignore()?;
    Ok(part)
}

/// The reply's end. The program counts its own prompt with the request's, some
/// 13,000 tokens more, so its count says nothing of how much a conversation
/// holds.
fn end(ended: &PromptResponse) -> Result<Part, ProviderError> {
    if ended.stop_reason == StopReason::Refusal {
        let refused = ErrorReport::new(ErrorKind::Provider, "the model refused to answer");
        return Err(ProviderError::Relayed(Box::new(refused.refused())));
    }
    Ok(Part::End {
        length: ended.stop_reason == StopReason::MaxTokens,
        usage: Usage::default(),
    })
}

#[cfg(test)]
mod tests {
    use agent_client_protocol::{
        on_receive_request,
        v1::schema::{
            CloseSessionResponse, InitializeResponse, PromptRequest, SetSessionConfigOptionResponse,
        },
    };
    use futures::StreamExt as _;
    use rig_core::{
        catalog::ModelFacts,
        completion::CompletionRequest,
        driver::{DynModel, Model},
        operation::Completion,
    };
    use tokio::sync::mpsc;

    use super::*;
    use crate::hosted::{
        antigravity::{spec, wire::PROMPT},
        untimed,
    };

    /// A model on an agent in this process, which answers a prompt with
    /// `update` and never ends its turn; and the sessions closed.
    async fn model(update: SessionUpdate) -> (DynModel<Completion>, mpsc::UnboundedReceiver<()>) {
        let (closed, closes) = mpsc::unbounded_channel();
        let agent = Agent
            .v1()
            .on_receive_request(
                async move |hello: InitializeRequest, responder, _| {
                    responder.respond(InitializeResponse::new(hello.protocol_version))
                },
                on_receive_request!(),
            )
            .on_receive_request(
                async move |_: NewSessionRequest, responder, _| {
                    responder.respond(NewSessionResponse::new("session"))
                },
                on_receive_request!(),
            )
            .on_receive_request(
                async move |_: SetSessionConfigOptionRequest, responder, _| {
                    responder.respond(SetSessionConfigOptionResponse::new(Vec::new()))
                },
                on_receive_request!(),
            )
            .on_receive_request(
                async move |asked: PromptRequest, responder, connection: ConnectionTo<Client>| {
                    connection.send_notification(SessionNotification::new(
                        asked.session_id,
                        update.clone(),
                    ))?;
                    connection.spawn(async move {
                        let _unanswered = responder;
                        std::future::pending().await
                    })
                },
                on_receive_request!(),
            )
            .on_receive_request(
                async move |_: CloseSessionRequest, responder, _| {
                    let _ = closed.send(());
                    responder.respond(CloseSessionResponse::new())
                },
                on_receive_request!(),
            );
        let folder = tempfile::tempdir().expect("a folder");
        let process = Process::connect(agent, folder).await.expect("an agent");
        let wire = Acp {
            id: "model".to_owned(),
            facts: ModelFacts::new(spec("model").expect("a spec")),
        };
        let agy = Agy(Arc::new(Mutex::new(Some(Arc::new(process)))));
        (untimed(Model::new(wire, agy)), closes)
    }

    fn said(text: &str) -> SessionUpdate {
        SessionUpdate::AgentMessageChunk(ContentChunk::new(text.into()))
    }

    /// What translation answers with fewer of the pages before.
    #[tokio::test]
    async fn a_prompt_the_program_would_cut_is_too_long() {
        let (model, _) = model(said("Hi.")).await;
        let error = model
            .call(CompletionRequest::new("あ".repeat(PROMPT / 3 + 1)))
            .await
            .expect_err("a prompt too long");
        assert!(error.report().is_context_overflow());
    }

    #[tokio::test]
    async fn a_dropped_reply_closes_its_session() {
        let (model, mut closes) = model(said("Hi.")).await;
        let mut reply = model
            .stream(CompletionRequest::new("Hello."))
            .expect("a reply");
        reply.next().await.expect("a part").expect("a part");
        assert!(closes.try_recv().is_err());
        drop(reply);
        closes.recv().await.expect("a closed session");
    }

    #[tokio::test]
    async fn a_reply_that_reaches_for_a_tool_fails() {
        let tool = SessionUpdate::ToolCall(ToolCall::new("call", "File secret.txt"));
        let (model, mut closes) = model(tool).await;
        let error = model
            .call(CompletionRequest::new("Hello."))
            .await
            .expect_err("a tool call");
        assert!(error.to_string().contains("tool"), "{error}");
        closes.recv().await.expect("a closed session");
    }
}
