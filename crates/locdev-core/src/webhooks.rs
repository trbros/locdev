//! Webhooks a site received: what came, what the site answered, and whether
//! the signature is right. They can be sent again, edited, or made up from a
//! sample, without the service that sends them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Who signs a webhook, told apart by the headers it carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WebhookProvider {
    Stripe,
    Github,
    MercadoPago,
    Shopify,
    Paddle,
    Slack,
    /// <https://www.standardwebhooks.com>, and Svix, which it comes from
    /// (Clerk, Resend…).
    Standard,
    /// No signature LocDev knows.
    Other,
}

impl WebhookProvider {
    pub const ALL: [Self; 8] = [
        Self::Stripe,
        Self::Github,
        Self::MercadoPago,
        Self::Shopify,
        Self::Paddle,
        Self::Slack,
        Self::Standard,
        Self::Other,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Stripe => "stripe",
            Self::Github => "github",
            Self::MercadoPago => "mercado_pago",
            Self::Shopify => "shopify",
            Self::Paddle => "paddle",
            Self::Slack => "slack",
            Self::Standard => "standard",
            Self::Other => "other",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Stripe => "Stripe",
            Self::Github => "GitHub",
            Self::MercadoPago => "Mercado Pago",
            Self::Shopify => "Shopify",
            Self::Paddle => "Paddle",
            Self::Slack => "Slack",
            Self::Standard => "Standard Webhooks",
            Self::Other => "Other",
        }
    }
}

impl std::str::FromStr for WebhookProvider {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        let s = s.replace('-', "_");
        Self::ALL.into_iter().find(|p| p.id() == s).ok_or_else(|| {
            format!(
                "unknown provider `{s}` (stripe, github, mercado-pago, shopify, paddle, slack, standard, other)"
            )
        })
    }
}

/// What the user decided for a site.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhookSettings {
    /// Paths kept even without a signature LocDev knows (`/hooks/pix`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paths: Vec<String>,
    /// The variable with each provider's signing secret, when it isn't one
    /// of the usual names. The secret itself stays in the environment.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub secrets: BTreeMap<WebhookProvider, String>,
}

impl WebhookSettings {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// Where a webhook came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WebhookSource {
    /// The site's public address.
    Tunnel,
    /// This computer (`stripe listen`, curl…).
    Local,
    /// One of LocDev's samples.
    Sample,
    /// An earlier one, with changes.
    Edited,
}

/// One time the site got it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhookDelivery {
    pub at: u64,
    /// Sent again from LocDev.
    #[serde(default)]
    pub replay: bool,
    /// LocDev signed it, with the time it was sent.
    #[serde(default)]
    pub signed: bool,
    /// `None`: no answer (yet).
    #[serde(default)]
    pub status: Option<u16>,
    #[serde(default)]
    pub ms: u64,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub headers: Vec<(String, String)>,
    /// The answer's first bytes, as text.
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub truncated: bool,
}

/// A line of the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhookSummary {
    pub id: String,
    pub site: String,
    pub at: u64,
    pub provider: WebhookProvider,
    /// `checkout.session.completed`.
    #[serde(default)]
    pub event: Option<String>,
    pub method: String,
    /// Path and query.
    pub path: String,
    pub size: u64,
    pub source: WebhookSource,
    pub deliveries: usize,
    /// How the last delivery went.
    #[serde(default)]
    pub status: Option<u16>,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignatureState {
    Valid,
    /// It isn't what the secret makes for this body.
    Invalid,
    /// The site has no secret for this provider.
    NoSecret,
    /// It came without one.
    Unsigned,
    /// Not a signature LocDev can check.
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignatureCheck {
    pub state: SignatureState,
    /// The variable whose value was used.
    #[serde(default)]
    pub variable: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhookDetail {
    pub summary: WebhookSummary,
    /// The service's own id for it: the same in every retry.
    #[serde(default)]
    pub event_id: Option<String>,
    /// The one it was made from.
    #[serde(default)]
    pub of: Option<String>,
    /// Credentials are masked.
    pub headers: Vec<(String, String)>,
    /// `None`: not text.
    #[serde(default)]
    pub body: Option<String>,
    pub signature: SignatureCheck,
    /// Newest first.
    pub deliveries: Vec<WebhookDelivery>,
}

/// An event LocDev can make up.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhookSample {
    pub provider: WebhookProvider,
    pub event: String,
    pub body: String,
}

/// The variable a provider's secret was found in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhookSecret {
    pub provider: WebhookProvider,
    pub variable: String,
    /// It has a value.
    pub found: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhookSite {
    pub name: String,
    /// `https://shop.test`.
    pub url: String,
    pub running: bool,
    pub settings: WebhookSettings,
    pub secrets: Vec<WebhookSecret>,
    pub count: usize,
    /// The last path each provider used, to send a sample to.
    pub paths: BTreeMap<WebhookProvider, String>,
    /// The site's public address, when it's shared.
    #[serde(default)]
    pub public_url: Option<String>,
    /// The tunnel asks visitors for an e-mail, which no service can answer.
    #[serde(default)]
    pub public_blocked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhookStatus {
    pub sites: Vec<WebhookSite>,
    pub samples: Vec<WebhookSample>,
}

/// `/hooks/pix`, without a query; `None` when it isn't a path.
pub fn check_path(path: &str) -> Option<String> {
    let path = path.trim();
    let ok = path.starts_with('/')
        && path.len() <= 500
        && path.bytes().all(|b| b.is_ascii_graphic())
        && !path.contains(['?', '#']);
    ok.then(|| match path.trim_end_matches('/') {
        "" => "/".to_string(),
        path => path.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_checked() {
        assert_eq!(check_path(" /hooks/pix/ ").as_deref(), Some("/hooks/pix"));
        assert_eq!(check_path("/").as_deref(), Some("/"));
        for bad in ["", "hooks", "https://a.test/x", "/a?b", "/a b"] {
            assert_eq!(check_path(bad), None, "{bad}");
        }
    }

    #[test]
    fn settings_survive_toml() {
        let settings = WebhookSettings {
            paths: vec!["/pix".into()],
            secrets: [(WebhookProvider::MercadoPago, "MP_KEY".into())].into(),
        };
        let text = toml::to_string(&settings).unwrap();
        assert_eq!(toml::from_str::<WebhookSettings>(&text).unwrap(), settings);
        assert_eq!("mercado-pago".parse(), Ok(WebhookProvider::MercadoPago));
    }
}
