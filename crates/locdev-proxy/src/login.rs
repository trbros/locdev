//! "Sign in with…" on a local site, at `http://localhost/_locdev/…`:
//!
//! - `callback/<site>/<path>`: Google and others refuse `.test` as a return
//!   address but take `http://localhost`. Registered there, the browser
//!   comes back here and is sent on to `https://<site>.test/<path>`.
//! - `login/`: an OpenID Connect provider with made-up people, to test
//!   sign-in with no account, no keys and no internet. Its tokens are signed
//!   for real, with a key that lives as long as the daemon.
//!
//! Only this computer reaches either, and the provider only sends people
//! back to local addresses.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::rsa::{KeyPair, KeySize};
use aws_lc_rs::signature::{KeyPair as _, RSA_PKCS1_SHA256};
use aws_lc_rs::{digest, rand};
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD as B64};

use crate::pages;

pub const PREFIX: &str = "/_locdev/";

const PEOPLE: [(&str, &str); 3] = [
    ("Ana Souza", "ana@example.com"),
    ("Bruno Lima", "bruno@example.com"),
    ("Chloé Martin", "chloe@example.com"),
];
const CODE_LIFE: Duration = Duration::from_secs(300);
const TOKEN_LIFE: Duration = Duration::from_secs(3600);
/// Codes and tokens kept at once.
const MOST: usize = 500;

#[derive(Clone)]
struct Grant {
    client: String,
    redirect: String,
    nonce: Option<String>,
    challenge: Option<(String, bool)>,
    name: String,
    email: String,
    until: Instant,
}

#[derive(Default)]
pub struct Login {
    key: OnceLock<Option<Arc<KeyPair>>>,
    codes: Mutex<HashMap<String, Grant>>,
    tokens: Mutex<HashMap<String, Grant>>,
}

pub enum Answer {
    Page(u16, String),
    Json(u16, String),
    Redirect(String),
}

pub fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                i += 3;
            }
            (b'+', _) => {
                out.push(b' ');
                i += 1;
            }
            (byte, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn encode(text: &str) -> String {
    let mut out = String::new();
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(b as char);
            }
            b => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn form(text: &str) -> HashMap<String, String> {
    text.split('&')
        .filter_map(|pair| pair.split_once('='))
        .map(|(k, v)| (decode(k), decode(v)))
        .collect()
}

/// An address on this computer: LocDev's names and loopback.
fn is_local(url: &str) -> bool {
    let Some((scheme, rest)) = url.split_once("://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#', '\\']).next().unwrap_or("");
    let host = locdev_core::host::strip_port(authority);
    matches!(scheme, "http" | "https")
        && !authority.contains('@')
        && !matches!(
            locdev_core::host::target(&host.to_ascii_lowercase()),
            locdev_core::host::Target::Unknown
        )
}

/// The site a return address leads to, also through `callback/`.
fn site_of(redirect: &str) -> String {
    let rest = redirect.split("://").nth(1).unwrap_or(redirect);
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let site = format!("/{path}")
        .strip_prefix(&format!("{PREFIX}callback/"))
        .and_then(|p| p.split('/').next().map(|name| format!("{name}.test")));
    site.unwrap_or_else(|| locdev_core::host::strip_port(host).to_string())
}

fn token() -> String {
    let mut bytes = [0u8; 32];
    rand::fill(&mut bytes).expect("the system has random numbers");
    B64.encode(bytes)
}

fn sha256(bytes: &[u8]) -> Vec<u8> {
    digest::digest(&digest::SHA256, bytes).as_ref().to_vec()
}

fn keep(map: &Mutex<HashMap<String, Grant>>, grant: Grant) -> String {
    let id = token();
    let mut map = map.lock().unwrap();
    let now = Instant::now();
    map.retain(|_, g| g.until > now);
    if map.len() >= MOST {
        map.clear();
    }
    map.insert(id.clone(), grant);
    id
}

fn back(redirect: &str, params: &[(&str, &str)]) -> Answer {
    let query: Vec<String> = params
        .iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(k, v)| format!("{k}={}", encode(v)))
        .collect();
    let join = if redirect.contains('?') { '&' } else { '?' };
    Answer::Redirect(format!("{redirect}{join}{}", query.join("&")))
}

fn problem(status: u16, error: &str, why: &str) -> Answer {
    let body = serde_json::json!({ "error": error, "error_description": why });
    Answer::Json(status, body.to_string())
}

impl Login {
    fn key(&self) -> Option<Arc<KeyPair>> {
        self.key
            .get_or_init(|| KeyPair::generate(KeySize::Rsa2048).ok().map(Arc::new))
            .clone()
    }

    /// Answers `path` (under `/_locdev/login/`) for the provider at `issuer`.
    pub fn answer(
        &self,
        issuer: &str,
        method: &str,
        path: &str,
        query: &str,
        body: &str,
        authorization: Option<&str>,
    ) -> Answer {
        match (method, path) {
            (_, ".well-known/openid-configuration") => Answer::Json(
                200,
                serde_json::json!({
                    "issuer": issuer,
                    "authorization_endpoint": format!("{issuer}/authorize"),
                    "token_endpoint": format!("{issuer}/token"),
                    "userinfo_endpoint": format!("{issuer}/userinfo"),
                    "jwks_uri": format!("{issuer}/jwks"),
                    "response_types_supported": ["code"],
                    "response_modes_supported": ["query"],
                    "grant_types_supported": ["authorization_code"],
                    "subject_types_supported": ["public"],
                    "id_token_signing_alg_values_supported": ["RS256"],
                    "scopes_supported": ["openid", "email", "profile"],
                    "token_endpoint_auth_methods_supported":
                        ["client_secret_basic", "client_secret_post", "none"],
                    "code_challenge_methods_supported": ["S256", "plain"],
                    "claims_supported": ["sub", "name", "email", "email_verified"],
                })
                .to_string(),
            ),
            (_, "jwks") => self.jwks(),
            ("GET", "authorize") => self.authorize(query),
            ("POST", "token") => self.token(issuer, body, authorization),
            ("GET" | "POST", "userinfo") => self.userinfo(authorization),
            _ => Answer::Page(
                404,
                pages::login_problem("There is nothing at this address."),
            ),
        }
    }

    fn jwks(&self) -> Answer {
        let Some(key) = self.key() else {
            return problem(500, "server_error", "no signing key");
        };
        let public = key.public_key();
        let n = public.modulus().big_endian_without_leading_zero().to_vec();
        let e = public.exponent().big_endian_without_leading_zero().to_vec();
        let keys = serde_json::json!({ "keys": [{
            "kty": "RSA", "use": "sig", "alg": "RS256", "kid": "locdev",
            "n": B64.encode(n), "e": B64.encode(e),
        }]});
        Answer::Json(200, keys.to_string())
    }

    fn authorize(&self, query: &str) -> Answer {
        let asked = form(query);
        let get = |k: &str| asked.get(k).map_or("", String::as_str);
        let redirect = get("redirect_uri");
        if !is_local(redirect) {
            return Answer::Page(
                400,
                pages::login_problem(
                    "The redirect_uri must be on this computer: a .test address or localhost.",
                ),
            );
        }
        let state = get("state");
        if get("response_type") != "code" {
            return back(
                redirect,
                &[("error", "unsupported_response_type"), ("state", state)],
            );
        }
        if get("as") == "nobody" {
            return back(redirect, &[("error", "access_denied"), ("state", state)]);
        }
        if get("as").is_empty() {
            let page = pages::login(&asked, &PEOPLE, &site_of(redirect));
            return Answer::Page(200, page);
        }
        let email = get("as").trim().to_lowercase();
        let known = PEOPLE.iter().find(|p| p.1 == email).map(|p| p.0);
        let name = match known {
            Some(name) => name.to_string(),
            None => email.split('@').next().unwrap_or("").to_string(),
        };
        let some = |k: &str| Some(get(k).to_string()).filter(|v| !v.is_empty());
        let code = keep(
            &self.codes,
            Grant {
                client: get("client_id").into(),
                redirect: redirect.into(),
                nonce: some("nonce"),
                challenge: some("code_challenge")
                    .map(|c| (c, get("code_challenge_method") == "S256")),
                name,
                email,
                until: Instant::now() + CODE_LIFE,
            },
        );
        back(redirect, &[("code", &code), ("state", state)])
    }

    fn token(&self, issuer: &str, body: &str, authorization: Option<&str>) -> Answer {
        let asked = form(body);
        let get = |k: &str| asked.get(k).map_or("", String::as_str);
        if get("grant_type") != "authorization_code" {
            return problem(400, "unsupported_grant_type", "only authorization_code");
        }
        // Any secret is right; the client only has to be the same.
        let basic = authorization
            .and_then(|a| a.strip_prefix("Basic "))
            .and_then(|a| STANDARD.decode(a).ok())
            .and_then(|b| String::from_utf8(b).ok())
            .and_then(|b| b.split_once(':').map(|(id, _)| decode(id)));
        let client = basic.unwrap_or_else(|| get("client_id").to_string());
        let grant = self.codes.lock().unwrap().remove(get("code"));
        let Some(grant) = grant.filter(|g| g.until > Instant::now()) else {
            return problem(400, "invalid_grant", "the code expired or was already used");
        };
        if grant.client != client {
            return problem(400, "invalid_grant", "the code is from another client_id");
        }
        if grant.redirect != get("redirect_uri") {
            return problem(
                400,
                "invalid_grant",
                "redirect_uri isn't the one of the authorization request",
            );
        }
        if let Some((challenge, hashed)) = &grant.challenge {
            let verifier = get("code_verifier");
            let made = match hashed {
                true => B64.encode(sha256(verifier.as_bytes())),
                false => verifier.to_string(),
            };
            if made != *challenge {
                return problem(400, "invalid_grant", "code_verifier doesn't match");
            }
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let mut claims = claims(&grant);
        claims["iss"] = issuer.into();
        claims["aud"] = grant.client.clone().into();
        claims["iat"] = now.into();
        claims["exp"] = (now + TOKEN_LIFE.as_secs()).into();
        if let Some(nonce) = &grant.nonce {
            claims["nonce"] = nonce.clone().into();
        }
        let Some(id_token) = self.sign(&claims) else {
            return problem(500, "server_error", "no signing key");
        };
        let access = keep(
            &self.tokens,
            Grant {
                until: Instant::now() + TOKEN_LIFE,
                ..grant
            },
        );
        let made = serde_json::json!({
            "access_token": access,
            "token_type": "Bearer",
            "expires_in": TOKEN_LIFE.as_secs(),
            "scope": "openid email profile",
            "id_token": id_token,
        });
        Answer::Json(200, made.to_string())
    }

    fn sign(&self, claims: &serde_json::Value) -> Option<String> {
        let key = self.key()?;
        let head = r#"{"alg":"RS256","kid":"locdev","typ":"JWT"}"#;
        let text = format!("{}.{}", B64.encode(head), B64.encode(claims.to_string()));
        let mut signature = vec![0; key.public_modulus_len()];
        key.sign(
            &RSA_PKCS1_SHA256,
            &SystemRandom::new(),
            text.as_bytes(),
            &mut signature,
        )
        .ok()?;
        Some(format!("{text}.{}", B64.encode(signature)))
    }

    fn userinfo(&self, authorization: Option<&str>) -> Answer {
        let token = authorization.and_then(|a| a.strip_prefix("Bearer "));
        let tokens = self.tokens.lock().unwrap();
        match token.and_then(|t| tokens.get(t)) {
            Some(grant) if grant.until > Instant::now() => {
                Answer::Json(200, claims(grant).to_string())
            }
            _ => problem(401, "invalid_token", "unknown or expired access token"),
        }
    }
}

fn claims(grant: &Grant) -> serde_json::Value {
    // The same person gets the same id every time, as with a real provider.
    let id: String = sha256(grant.email.as_bytes())[..10]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let (given, family) = grant.name.split_once(' ').unwrap_or((&grant.name, ""));
    serde_json::json!({
        "sub": id,
        "name": grant.name,
        "given_name": given,
        "family_name": family,
        "email": grant.email,
        "email_verified": true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ISSUER: &str = "http://localhost/_locdev/login";

    fn json(answer: Answer) -> (u16, serde_json::Value) {
        match answer {
            Answer::Json(status, body) => (status, serde_json::from_str(&body).unwrap()),
            Answer::Page(status, _) => panic!("a page: {status}"),
            Answer::Redirect(to) => panic!("a redirect: {to}"),
        }
    }

    fn code(login: &Login, extra: &str) -> String {
        let query = format!(
            "response_type=code&client_id=shop&redirect_uri=https%3A%2F%2Fshop.test%2Fback&state=s%20t&nonce=n1&as=ana%40example.com{extra}"
        );
        let Answer::Redirect(to) = login.answer(ISSUER, "GET", "authorize", &query, "", None)
        else {
            panic!()
        };
        let query = to.strip_prefix("https://shop.test/back?").unwrap();
        assert_eq!(form(query)["state"], "s t");
        form(query)["code"].clone()
    }

    #[test]
    fn a_person_signs_in_once_per_code_with_a_valid_signature() {
        let login = Login::default();
        // The example of RFC 7636, appendix B.
        let code = code(
            &login,
            "&code_challenge_method=S256&code_challenge=E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM",
        );
        let body = |verifier: &str| {
            format!(
                "grant_type=authorization_code&code={code}&client_id=shop&redirect_uri=https://shop.test/back&code_verifier={verifier}"
            )
        };
        let ask = |b: &str| json(login.answer(ISSUER, "POST", "token", "", b, None));
        let (status, made) = ask(&body("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"));
        assert_eq!(status, 200, "{made}");

        let token = made["id_token"].as_str().unwrap();
        let (text, signature) = token.rsplit_once('.').unwrap();
        let key = login.key().unwrap();
        aws_lc_rs::signature::UnparsedPublicKey::new(
            &aws_lc_rs::signature::RSA_PKCS1_2048_8192_SHA256,
            key.public_key(),
        )
        .verify(text.as_bytes(), &B64.decode(signature).unwrap())
        .unwrap();
        let claims = B64.decode(text.split('.').nth(1).unwrap()).unwrap();
        let claims: serde_json::Value = serde_json::from_slice(&claims).unwrap();
        assert_eq!(claims["nonce"], "n1");
        assert_eq!(claims["aud"], "shop");

        let bearer = format!("Bearer {}", made["access_token"].as_str().unwrap());
        let (_, info) = json(login.answer(ISSUER, "GET", "userinfo", "", "", Some(&bearer)));
        assert_eq!(info["email"], "ana@example.com");
        assert_eq!(info["sub"], claims["sub"]);
        // Used up.
        assert_eq!(ask(&body("x")).1["error"], "invalid_grant");
    }

    #[test]
    fn the_page_names_the_site() {
        let through = "http://localhost:8080/_locdev/callback/shop/auth/back";
        assert_eq!(site_of(through), "shop.test");
        assert_eq!(site_of("https://api.shop.test:8443/x"), "api.shop.test");
    }

    #[test]
    fn a_wrong_verifier_or_address_is_refused() {
        let login = Login::default();
        let code = code(&login, "&code_challenge_method=S256&code_challenge=abc");
        let body = format!(
            "grant_type=authorization_code&code={code}&client_id=shop&redirect_uri=https://shop.test/back&code_verifier=no"
        );
        let (status, _) = json(login.answer(ISSUER, "POST", "token", "", &body, None));
        assert_eq!(status, 400);
        for (url, local) in [
            ("https://shop.test/x", true),
            ("http://localhost:3000/x", true),
            ("https://evil.com/shop.test", false),
            ("https://shop.test@evil.com/", false),
            ("https://evil.com\\.shop.test/", false),
            ("javascript:alert(1)", false),
        ] {
            assert_eq!(is_local(url), local, "{url}");
        }
    }
}
