//! GitHub Copilot sign-in through rig's Copilot provider: a GitHub device
//! code, exchanged for a Copilot session whenever the last one expires, with
//! rig's record kept in Koharu's encrypted secrets. rig sends Copilot the
//! editor headers VS Code's Copilot Chat sends.

use anyhow::Result;
use futures::future::BoxFuture;
use http::{HeaderValue, header::AUTHORIZATION, request::Parts};
use koharu_config::secrets;
use rig_core::providers::{
    auth::{DeviceCodeHandler, DeviceCodePrompt},
    copilot::auth::{AuthSource, Authenticator},
};
use rig_reqwest::ReqwestClient;

use super::{Http, Secrets, SignIn, SignInPrompt};

pub(super) use rig_core::providers::copilot::PROVIDER_NAME;

/// rig's authenticator over Koharu's secrets, which signs in to GitHub only
/// when `device_code` is there to show the code: a request that finds the
/// sign-in gone fails, rather than waiting on a code nobody sees.
fn authenticator(device_code: Option<DeviceCodeHandler>) -> Authenticator {
    let signs_in = device_code.is_some();
    Authenticator::new(
        AuthSource::OAuth,
        Secrets,
        device_code.unwrap_or_default(),
        signs_in,
    )
}

/// Signs in to GitHub with a device code `prompt` hears, and exchanges the
/// sign-in for a Copilot session. rig keeps GitHub's token before the
/// exchange, which fails for an account without Copilot, so a failed sign-in
/// is deleted.
pub(super) async fn sign_in(prompt: impl Fn(SignInPrompt) + Send + Sync + 'static) -> Result<()> {
    let device_code = DeviceCodeHandler::new(move |code: DeviceCodePrompt| {
        prompt(SignInPrompt {
            url: code.verification_uri,
            opened: false,
            code: Some(code.user_code),
        });
    });
    match authenticator(Some(device_code))
        .auth_context(&Http::default())
        .await
    {
        Ok(_) => Ok(()),
        Err(error) => {
            secrets::delete(PROVIDER_NAME).await?;
            Err(error.into())
        }
    }
}

/// Signs out by deleting the sign-in. GitHub takes back an app's access only
/// from the user, in their GitHub settings.
pub(super) async fn sign_out() -> Result<()> {
    Ok(secrets::delete(PROVIDER_NAME).await?)
}

/// The current Copilot session's key on each request.
struct Plan(Authenticator);

impl SignIn for Plan {
    fn authorize<'a>(&'a self, parts: &'a mut Parts) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            let session = self.0.auth_context(&ReqwestClient::default()).await?;
            let bearer = format!("Bearer {}", session.api_key.expose());
            parts
                .headers
                .insert(AUTHORIZATION, HeaderValue::try_from(bearer)?);
            Ok(())
        })
    }
}

/// The HTTP client for the signed-in plan's models and the API root its
/// session names, or none while nobody is signed in.
pub(super) async fn http() -> Result<Option<(Http, Option<String>)>> {
    if secrets::get(PROVIDER_NAME).await?.is_none() {
        return Ok(None);
    }
    let plan = authenticator(None);
    let api_base = plan.auth_context(&ReqwestClient::default()).await?.api_base;
    Ok(Some((Http::signed_in(Plan(plan)), api_base)))
}
