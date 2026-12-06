//! Deserializable provider configuration (`config` feature).
//!
//! Lets an application load its mail settings from TOML, env, or any other
//! `serde` source and turn them into a ready [`Mailer`] without hand-writing
//! the per-provider match. The application owns the loading; this is only the
//! schema plus the glue.

use std::fmt;

use serde::Deserialize;

use crate::error::SendError;
use crate::mailer::Mailer;

/// A single mail provider, as loaded from configuration.
///
/// Internally tagged on `provider`, so a TOML table reads:
///
/// ```toml
/// provider = "lettermint"
/// token = "your-api-token"
/// ```
///
/// Only variants whose provider feature is enabled at compile time exist. A
/// config naming a provider that wasn't compiled in fails to deserialize with
/// an "unknown variant" error that lists the ones that are available.
///
/// Build it with [`ProviderConfig::build`]; for a fallback chain, pass several
/// to [`FallbackMailer::from_configs`](crate::FallbackMailer::from_configs).
#[derive(Clone, Deserialize)]
#[serde(tag = "provider", rename_all = "snake_case")]
pub enum ProviderConfig {
    #[cfg(feature = "lettermint")]
    Lettermint { token: String },

    #[cfg(feature = "postmark")]
    Postmark { token: String },

    #[cfg(feature = "sendgrid")]
    Sendgrid { api_key: String },

    #[cfg(feature = "ses")]
    Ses {
        region: String,
        /// Static keys; when both are omitted, credentials come from the AWS
        /// default chain (env, profile, SSO, web identity, ECS, IMDS).
        #[serde(default)]
        access_key_id: Option<String>,
        #[serde(default)]
        secret_access_key: Option<String>,
        #[serde(default)]
        configuration_set: Option<String>,
    },

    #[cfg(feature = "smtp")]
    Smtp {
        host: String,
        /// Defaults to the provider default for the chosen TLS mode when omitted
        /// (465 for `implicit`, 587 for `start_tls`).
        #[serde(default)]
        port: Option<u16>,
        #[serde(default)]
        tls: crate::provider::smtp::SmtpTls,
        #[serde(default)]
        user: Option<String>,
        #[serde(default)]
        pass: Option<String>,
    },
}

// No variant exists without a provider feature.
#[allow(dead_code)]
const REDACTED: &str = "***";

/// Prints secrets as `"***"` so configs can be logged.
impl fmt::Debug for ProviderConfig {
    #[allow(unused_variables)]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            #[cfg(feature = "lettermint")]
            ProviderConfig::Lettermint { .. } => f
                .debug_struct("Lettermint")
                .field("token", &REDACTED)
                .finish(),
            #[cfg(feature = "postmark")]
            ProviderConfig::Postmark { .. } => f
                .debug_struct("Postmark")
                .field("token", &REDACTED)
                .finish(),
            #[cfg(feature = "sendgrid")]
            ProviderConfig::Sendgrid { .. } => f
                .debug_struct("Sendgrid")
                .field("api_key", &REDACTED)
                .finish(),
            #[cfg(feature = "ses")]
            ProviderConfig::Ses {
                ref region,
                ref access_key_id,
                ref secret_access_key,
                ref configuration_set,
            } => f
                .debug_struct("Ses")
                .field("region", region)
                .field("access_key_id", access_key_id)
                .field(
                    "secret_access_key",
                    &secret_access_key.as_ref().map(|_| REDACTED),
                )
                .field("configuration_set", configuration_set)
                .finish(),
            #[cfg(feature = "smtp")]
            ProviderConfig::Smtp {
                ref host,
                ref port,
                ref tls,
                ref user,
                ref pass,
            } => f
                .debug_struct("Smtp")
                .field("host", host)
                .field("port", port)
                .field("tls", tls)
                .field("user", user)
                .field("pass", &pass.as_ref().map(|_| REDACTED))
                .finish(),
        }
    }
}

impl ProviderConfig {
    /// Build the configured provider into a ready-to-use mailer.
    pub fn build(self) -> Result<Box<dyn Mailer>, SendError> {
        match self {
            #[cfg(feature = "lettermint")]
            ProviderConfig::Lettermint { token } => Ok(Box::new(
                crate::provider::lettermint::LettermintMailer::new(token),
            )),
            #[cfg(feature = "postmark")]
            ProviderConfig::Postmark { token } => Ok(Box::new(
                crate::provider::postmark::PostmarkMailer::new(token),
            )),
            #[cfg(feature = "sendgrid")]
            ProviderConfig::Sendgrid { api_key } => Ok(Box::new(
                crate::provider::sendgrid::SendgridMailer::new(api_key),
            )),
            #[cfg(feature = "ses")]
            ProviderConfig::Ses {
                region,
                access_key_id,
                secret_access_key,
                configuration_set,
            } => {
                use crate::provider::ses::SesMailer;
                let mut m = match (access_key_id, secret_access_key) {
                    (Some(id), Some(secret)) => SesMailer::new(region, id, secret),
                    (None, None) => SesMailer::with_default_credentials(region),
                    _ => {
                        return Err(SendError::Authentication(
                            "ses: access_key_id and secret_access_key must be set together".into(),
                        ));
                    }
                };
                if let Some(cs) = configuration_set {
                    m = m.configuration_set(cs);
                }
                Ok(Box::new(m))
            }
            #[cfg(feature = "smtp")]
            ProviderConfig::Smtp {
                host,
                port,
                tls,
                user,
                pass,
            } => {
                let mut b = crate::provider::smtp::SmtpMailer::builder(host).tls(tls);
                if let Some(p) = port {
                    b = b.port(p);
                }
                if let (Some(u), Some(pw)) = (user, pass) {
                    b = b.credentials(u, pw);
                }
                Ok(Box::new(b.build()?))
            }
        }
    }
}
