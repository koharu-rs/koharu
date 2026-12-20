//! Antigravity, the user's Google AI plan through the Antigravity CLI they
//! signed in to, their own or one Koharu downloads: Koharu starts its `acp` and
//! speaks the Agent Client Protocol to it, as rig's `rig-bridge` does, and
//! never sees its sign-in. The program runs its default agent in a folder of
//! Koharu's own, and each request is a session.
//! <https://antigravity.google/docs/ide/extensions/acp>

mod draw;
mod program;
mod session;
mod wire;

use std::sync::Arc;

use agent_client_protocol::{
    ErrorCode,
    v1::schema::{SessionConfigKind, SessionConfigSelect, SessionConfigSelectOptions},
};
use anyhow::{Result, bail};
use rig_core::{
    catalog::{ModelFacts, ModelSpec, ReasoningSupport},
    driver::{DynModel, Model},
    operation::Completion,
    providers::registry::ProviderId,
};

pub(super) use draw::{DRAW, draw};
pub(super) use program::{connected, sign_in, sign_out};
use session::{Agy, Process, Session};
use wire::{Acp, PROMPT};

use super::untimed;

pub(super) const PROVIDER_NAME: &str = "antigravity";

/// The tokens a conversation may hold so that it fits [`PROMPT`], at about four
/// bytes each. The models' own windows are far longer.
const WINDOW: u32 = PROMPT as u32 / 4;

/// The models the program offers the account, or none until it's signed in. A
/// session lists them with the thinking level apart, where `agy models` lists
/// each level as a model.
pub(super) async fn models() -> Result<Vec<ModelSpec>> {
    let Some(program) = program::installed() else {
        return Ok(Vec::new());
    };
    let process = Arc::new(Process::start(program).await?);
    let opened = match Session::open(process, "").await {
        Ok((_, opened)) => opened,
        Err(error) if error.code == ErrorCode::AUTH_REQUIRED => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let option = opened
        .config_options
        .into_iter()
        .flatten()
        .find(|option| &*option.id.0 == "model");
    let Some(SessionConfigKind::Select(SessionConfigSelect {
        options: SessionConfigSelectOptions::Ungrouped(models),
        ..
    })) = option.map(|option| option.kind)
    else {
        bail!("Antigravity listed no models");
    };
    models
        .into_iter()
        .map(|model| Ok(spec(&model.value.0)?.with_display_name(model.name)))
        .collect()
}

/// One of the program's models, which reads images and takes no tools of
/// Koharu's.
fn spec(id: &str) -> Result<ModelSpec> {
    let mut spec = ModelSpec::new(ProviderId::declare(PROVIDER_NAME)?, id)
        .with_reasoning(ReasoningSupport::Unknown { default: None })
        .with_context_window(WINDOW);
    spec.input.image = true;
    Ok(spec)
}

/// The model `id` names. The program starts with its first request, and ends
/// when the model is dropped.
pub(super) fn connect(id: &str) -> Result<DynModel<Completion>> {
    let wire = Acp {
        id: id.to_owned(),
        facts: ModelFacts::new(spec(id)?),
    };
    Ok(untimed(Model::new(wire, Agy::default())))
}
