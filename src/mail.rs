// Outbound transactional email. The only consumer today is the registration
// OTP flow, which delivers a short-lived numeric code through Brevo's free
// tier. Tests swap in an in-memory mailer via AppState::with_config_ext.
//
// The mailer is deliberately strict: when email verification is enabled but
// no Brevo key is configured, sending fails loudly rather than pretending a
// code was delivered.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use crate::config::Config;

/// Boxed async send operation so the trait stays object-safe.
pub type SendOtpFut = Pin<Box<dyn Future<Output = anyhow::Result<()>> + Send>>;

pub trait Mailer: Send + Sync {
    fn send_otp(&self, email: &str, name: &str, code: &str) -> SendOtpFut;
}

pub struct BrevoMailer {
    client: reqwest::Client,
    api_key: String,
    from_name: String,
    from_email: String,
}

impl Mailer for BrevoMailer {
    fn send_otp(&self, email: &str, _name: &str, code: &str) -> SendOtpFut {
        let client = self.client.clone();
        let api_key = self.api_key.clone();
        let from_name = self.from_name.clone();
        let from_email = self.from_email.clone();
        let email = email.to_string();
        let code = code.to_string();
        Box::pin(async move {
            let body = serde_json::json!({
                "sender": { "name": from_name, "email": from_email },
                "to": [{ "email": email }],
                "subject": "Your RustDrive verification code",
                "htmlContent": format!(
                    "<p>Your RustDrive verification code is</p><h2>{code}</h2><p>The code expires in 10 minutes.</p>"
                ),
            });
            let resp = client
                .post("https://api.brevo.com/v3/smtp/email")
                .header("api-key", api_key)
                .header("Accept", "application/json")
                .json(&body)
                .send()
                .await?;
            if !resp.status().is_success() {
                let status = resp.status();
                let text = resp.text().await.unwrap_or_default();
                anyhow::bail!("Brevo send failed ({status}): {text}");
            }
            Ok(())
        })
    }
}

/// Used when email verification is disabled; any accidental send fails loudly.
pub struct NoopMailer;

impl Mailer for NoopMailer {
    fn send_otp(&self, _email: &str, _name: &str, _code: &str) -> SendOtpFut {
        Box::pin(async move { anyhow::bail!("email verification is disabled") })
    }
}

/// Used when verification is enabled but no API key is configured.
pub struct UnconfiguredMailer;

impl Mailer for UnconfiguredMailer {
    fn send_otp(&self, _email: &str, _name: &str, _code: &str) -> SendOtpFut {
        Box::pin(async move {
            anyhow::bail!("Brevo API key is not configured (RUSTDRIVE_BREVO_API_KEY)")
        })
    }
}

/// Choose the mailer for the deployment. Missing credentials produce an
/// error-throwing mailer instead of silence, so registration with email
/// verification never appears to succeed without delivering a code.
pub fn from_config(config: &Config) -> Arc<dyn Mailer> {
    if !config.email_verification_enabled {
        return Arc::new(NoopMailer);
    }
    let api_key = config.brevo_api_key.clone().unwrap_or_default();
    if !api_key.is_empty() && !config.mail_from_email.is_empty() {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        return Arc::new(BrevoMailer {
            client,
            api_key,
            from_name: config.mail_from_name.clone(),
            from_email: config.mail_from_email.clone(),
        });
    }
    tracing::warn!(
        "email verification is enabled but Brevo credentials are missing; signups will fail until RUSTDRIVE_BREVO_API_KEY and RUSTDRIVE_MAIL_FROM_EMAIL are set"
    );
    Arc::new(UnconfiguredMailer)
}
