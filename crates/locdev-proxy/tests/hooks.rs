//! Webhooks through the proxy and a site's tunnel, over real sockets.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use hyper::Method;
use hyper::header::HeaderMap;
use locdev_proxy::hooks::{self, Answer, Inspector, Received};
use locdev_proxy::{Proxy, Route, Routes};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

#[derive(Debug, Default)]
struct Notes {
    received: Mutex<Vec<(bool, String, Vec<u8>)>>,
    answers: Mutex<Vec<(String, Answer)>>,
}

impl Inspector for Notes {
    fn wants(&self, method: &Method, path: &str, headers: &HeaderMap, paths: &[String]) -> bool {
        method == Method::POST
            && (headers.contains_key("stripe-signature") || paths.iter().any(|p| p == path))
    }
    fn received(&self, hook: Received<'_>) -> Option<String> {
        let mut received = self.received.lock().unwrap();
        received.push((hook.tunnel, hook.path.into(), hook.body.to_vec()));
        Some(received.len().to_string())
    }
    fn answered(&self, _: &str, id: &str, answer: Answer) {
        self.answers.lock().unwrap().push((id.into(), answer));
    }
}

/// Answers with what it got: the head, then the body's length.
async fn upstream() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        loop {
            let (mut stream, _) = listener.accept().await.unwrap();
            tokio::spawn(async move {
                let mut got = Vec::new();
                let mut buffer = [0; 65536];
                let text = loop {
                    let n = stream.read(&mut buffer).await.unwrap();
                    got.extend_from_slice(&buffer[..n]);
                    let Some(end) = got.windows(4).position(|w| w == b"\r\n\r\n") else {
                        continue;
                    };
                    let head = String::from_utf8_lossy(&got[..end]).to_ascii_lowercase();
                    let body = got.len() - end - 4;
                    let length = head
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length: "));
                    let done = match length {
                        Some(length) => body >= length.parse::<usize>().unwrap(),
                        None => got.ends_with(b"0\r\n\r\n") || !head.contains("chunked"),
                    };
                    if done || n == 0 {
                        break format!("{head}\nbody={body}");
                    }
                };
                let answer = format!(
                    "HTTP/1.1 201 Created\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{text}",
                    text.len()
                );
                stream.write_all(answer.as_bytes()).await.unwrap();
            });
        }
    });
    port
}

struct Setup {
    proxy: u16,
    tunnel: u16,
    notes: Arc<Notes>,
}

async fn setup(site: u16) -> Setup {
    let routes = Arc::new(Routes::default());
    routes.replace([Route {
        name: "shop".into(),
        port: Some(site),
        hooks: vec!["/pix".into()],
        ..Default::default()
    }]);
    let notes = Arc::new(Notes::default());
    routes.inspector.set(notes.clone()).unwrap();
    let bind = async || {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        (listener.local_addr().unwrap().port(), listener)
    };
    let server = Proxy::new(routes);
    let (proxy, listener) = bind().await;
    tokio::spawn(server.clone().serve(listener));
    let (tunnel, listener) = bind().await;
    tokio::spawn(server.serve_tunnel(listener, "shop".into()));
    Setup {
        proxy,
        tunnel,
        notes,
    }
}

async fn post(port: u16, head: &str, body: &[u8]) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let head = format!("POST {head}\r\nconnection: close\r\n\r\n");
    stream.write_all(head.as_bytes()).await.unwrap();
    stream.write_all(body).await.unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).await.unwrap();
    answer
}

async fn answers(notes: &Notes, n: usize) -> Vec<(String, Answer)> {
    for _ in 0..100 {
        if notes.answers.lock().unwrap().len() >= n {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    notes.answers.lock().unwrap().clone()
}

#[tokio::test]
async fn a_webhook_is_kept_and_reaches_the_site_as_it_came() {
    let s = setup(upstream().await).await;
    let head = "/hook?a=1 HTTP/1.1\r\nhost: shop.test\r\nstripe-signature: t=1\r\nx-forwarded-proto: https\r\ncontent-length: 9";
    let answer = post(s.tunnel, head, b"{\"a\":\xff 1}").await;
    assert!(answer.contains("201 Created"), "{answer}");
    assert!(answer.contains("body=9"), "{answer}");
    // The visitor came by HTTPS, says the tunnel's program.
    assert!(answer.contains("x-forwarded-proto: https"), "{answer}");
    post(s.proxy, head, b"123456789").await;

    let received = s.notes.received.lock().unwrap().clone();
    assert_eq!(
        received[0],
        (true, "/hook?a=1".into(), b"{\"a\":\xff 1}".to_vec())
    );
    assert_eq!(
        received[1],
        (false, "/hook?a=1".into(), b"123456789".to_vec())
    );
    let answers = answers(&s.notes, 2).await;
    assert_eq!(
        (answers[0].0.as_str(), answers[0].1.status),
        ("1", Some(201))
    );
    assert!(answers[0].1.body.ends_with(b"body=9"));
}

#[tokio::test]
async fn a_stopped_site_doesnt_lose_its_webhooks() {
    let free = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = free.local_addr().unwrap().port();
    drop(free);
    let s = setup(port).await;
    let head = "/pix HTTP/1.1\r\nhost: shop.test\r\ncontent-length: 2";
    let answer = post(s.tunnel, head, b"{}").await;
    assert!(answer.contains("502 Bad Gateway"), "{answer}");
    assert!(!answer.contains("locdev"), "it's a stranger's: {answer}");
    let answers = answers(&s.notes, 1).await;
    assert_eq!(answers[0].1.status, None);
    assert_eq!(
        answers[0].1.error.as_deref(),
        Some("the site isn't running")
    );
}

#[tokio::test]
async fn other_requests_and_big_bodies_pass_untouched() {
    let s = setup(upstream().await).await;
    let answer = post(
        s.proxy,
        "/login HTTP/1.1\r\nhost: shop.test\r\ncontent-length: 3",
        b"a=b",
    )
    .await;
    assert!(answer.contains("body=3"), "{answer}");

    let big = vec![b'x'; hooks::MAX_BODY + 70_000];
    let head = format!(
        "/pix HTTP/1.1\r\nhost: shop.test\r\ncontent-length: {}",
        big.len()
    );
    let answer = post(s.proxy, &head, &big).await;
    assert!(answer.contains(&format!("body={}", big.len())), "{answer}");

    // Without a length, how big it is only shows on the way.
    let mut chunked = Vec::new();
    for part in big.chunks(50_000) {
        chunked.extend_from_slice(format!("{:x}\r\n", part.len()).as_bytes());
        chunked.extend_from_slice(part);
        chunked.extend_from_slice(b"\r\n");
    }
    chunked.extend_from_slice(b"0\r\n\r\n");
    let head = "/pix HTTP/1.1\r\nhost: shop.test\r\ntransfer-encoding: chunked";
    let answer = post(s.proxy, head, &chunked).await;
    assert!(answer.contains("201 Created"), "{answer}");
    let sent: usize = answer.rsplit("body=").next().unwrap().parse().unwrap();
    assert!(sent > big.len(), "{sent}");
    assert!(s.notes.received.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_kept_webhook_is_delivered_again() {
    let site = upstream().await;
    let headers = [
        ("stripe-signature", "t=1,v1=a"),
        ("host", "abc.trycloudflare.com"),
        ("content-length", "999"),
        ("connection", "keep-alive"),
    ]
    .map(|(k, v)| (k.to_string(), v.to_string()));
    let answer = hooks::deliver(site, "shop.test", "POST", "/hook", &headers, b"{}".into()).await;
    assert_eq!(answer.status, Some(201), "{answer:?}");
    let body = String::from_utf8(answer.body).unwrap();
    assert!(body.contains("host: shop.test"), "{body}");
    assert!(body.contains("stripe-signature: t=1,v1=a"), "{body}");
    assert!(
        body.contains("content-length: 2\n") || body.contains("content-length: 2\r"),
        "{body}"
    );
    assert!(body.ends_with("body=2"), "{body}");
}
