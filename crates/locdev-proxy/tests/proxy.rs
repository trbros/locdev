//! Drives the proxy over real sockets with raw HTTP/1.1, against tiny upstreams.

use std::sync::Arc;

use locdev_proxy::{Proxy, Route, Routes};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

async fn start_proxy(routes: Vec<Route>) -> u16 {
    let table = Arc::new(Routes::default());
    table.replace(routes);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(Proxy::new(table).serve(listener));
    port
}

/// Upstream that answers every request with the request head it received.
async fn echo_upstream() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        loop {
            let (mut stream, _) = listener.accept().await.unwrap();
            tokio::spawn(async move {
                let head = read_head(&mut stream).await;
                let response = format!(
                    "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{head}",
                    head.len()
                );
                stream.write_all(response.as_bytes()).await.unwrap();
            });
        }
    });
    port
}

async fn read_head(stream: &mut TcpStream) -> String {
    let mut buf = Vec::new();
    let mut byte = [0u8; 1];
    while !buf.ends_with(b"\r\n\r\n") {
        if stream.read(&mut byte).await.unwrap() == 0 {
            break;
        }
        buf.push(byte[0]);
    }
    String::from_utf8(buf).unwrap()
}

async fn get(port: u16, host: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let request = format!("GET /hello?x=1 HTTP/1.1\r\nhost: {host}\r\nconnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).await.unwrap();
    response
}

#[tokio::test]
async fn forwards_by_host_with_forwarded_headers() {
    let upstream = echo_upstream().await;
    let proxy = start_proxy(vec![Route {
        name: "blog".into(),
        port: Some(upstream),
        ..Default::default()
    }])
    .await;

    for host in [
        format!("blog.test:{proxy}"),
        format!("api.blog.localhost:{proxy}"),
    ] {
        let response = get(proxy, &host).await.to_ascii_lowercase();
        assert!(response.starts_with("http/1.1 200"), "{response}");
        assert!(response.contains("get /hello?x=1 http/1.1"), "{response}");
        // The original Host is preserved; apps build URLs from it.
        assert!(response.contains(&format!("host: {host}")), "{response}");
        assert!(
            response.contains(&format!("x-forwarded-host: {host}")),
            "{response}"
        );
        assert!(
            response.contains("x-forwarded-for: 127.0.0.1"),
            "{response}"
        );
    }
}

#[tokio::test]
async fn unknown_and_stopped_sites_get_pages() {
    // Bind and drop to get a port nothing listens on.
    let dead_port = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let proxy = start_proxy(vec![Route {
        name: "shop".into(),
        port: Some(dead_port),
        ..Default::default()
    }])
    .await;

    let unknown = get(proxy, "nope.test").await;
    assert!(unknown.starts_with("HTTP/1.1 404"), "{unknown}");
    assert!(unknown.contains("shop.test"), "lists registered sites");

    let stopped = get(proxy, "shop.test").await;
    assert!(stopped.starts_with("HTTP/1.1 502"), "{stopped}");
    assert!(stopped.contains("locdev up shop"));

    let index = get(proxy, "localhost").await;
    assert!(index.starts_with("HTTP/1.1 200"), "{index}");
    assert!(index.contains("shop.localhost"));
}

#[tokio::test]
async fn tunnels_websocket_upgrades() {
    // Upstream accepts the upgrade, then echoes raw bytes back.
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let upstream = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let head = read_head(&mut stream).await.to_ascii_lowercase();
        assert!(head.contains("upgrade: websocket"), "{head}");
        stream
            .write_all(b"HTTP/1.1 101 Switching Protocols\r\nconnection: upgrade\r\nupgrade: websocket\r\n\r\n")
            .await
            .unwrap();
        let mut buf = [0u8; 4];
        stream.read_exact(&mut buf).await.unwrap();
        stream.write_all(&buf).await.unwrap();
    });

    let proxy = start_proxy(vec![Route {
        name: "hmr".into(),
        port: Some(upstream),
        ..Default::default()
    }])
    .await;

    let mut client = TcpStream::connect(("127.0.0.1", proxy)).await.unwrap();
    client
        .write_all(
            b"GET /ws HTTP/1.1\r\nhost: hmr.test\r\nconnection: Upgrade\r\nupgrade: websocket\r\nsec-websocket-version: 13\r\nsec-websocket-key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n",
        )
        .await
        .unwrap();
    let head = read_head(&mut client).await;
    assert!(head.starts_with("HTTP/1.1 101"), "{head}");

    client.write_all(b"ping").await.unwrap();
    let mut echoed = [0u8; 4];
    client.read_exact(&mut echoed).await.unwrap();
    assert_eq!(&echoed, b"ping");
}

#[tokio::test]
async fn serves_https_with_per_site_certificates() {
    use locdev_tls::{Authority, SiteCerts, server_config};
    use rustls::pki_types::{CertificateDer, ServerName};

    let upstream = echo_upstream().await;
    let table = Arc::new(Routes::default());
    table.replace(vec![Route {
        name: "blog".into(),
        port: Some(upstream),
        ..Default::default()
    }]);

    let dir = tempfile::tempdir().unwrap();
    let ca = Arc::new(Authority::load_or_create(dir.path()).unwrap());
    let acceptor =
        tokio_rustls::TlsAcceptor::from(server_config(SiteCerts::new(ca.clone())).unwrap());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(Proxy::new(table).serve_tls(listener, acceptor));

    // A client that trusts only the LocDev CA.
    let mut roots = rustls::RootCertStore::empty();
    roots.add(CertificateDer::from(ca.der().to_vec())).unwrap();
    let config = rustls::ClientConfig::builder_with_provider(Arc::new(
        rustls::crypto::aws_lc_rs::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .unwrap()
    .with_root_certificates(roots)
    .with_no_client_auth();
    let connector = tokio_rustls::TlsConnector::from(Arc::new(config));

    let tcp = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let mut tls = connector
        .connect(ServerName::try_from("blog.test").unwrap(), tcp)
        .await
        .expect("handshake with a certificate for blog.test");

    tls.write_all(b"GET / HTTP/1.1\r\nhost: blog.test\r\nconnection: close\r\n\r\n")
        .await
        .unwrap();
    let mut response = Vec::new();
    let _ = tls.read_to_end(&mut response).await;
    let response = String::from_utf8_lossy(&response).to_ascii_lowercase();

    assert!(response.starts_with("http/1.1 200"), "{response}");
    assert!(response.contains("x-forwarded-proto: https"), "{response}");
    assert!(response.contains("x-forwarded-port: 443"), "{response}");
}

#[tokio::test]
async fn secure_sites_redirect_plain_http() {
    let upstream = echo_upstream().await;
    let table = Arc::new(Routes::default());
    table.replace(vec![
        Route {
            name: "shop".into(),
            port: Some(upstream),
            secure: true,
            ..Default::default()
        },
        Route {
            name: "blog".into(),
            port: Some(upstream),
            secure: false,
            ..Default::default()
        },
    ]);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(Proxy::new(table.clone()).serve(listener));

    // Without HTTPS being served there is nowhere to redirect to.
    assert!(get(port, "shop.test").await.starts_with("HTTP/1.1 200"));

    table.set_https_port(Some(7443));
    let response = get(port, &format!("shop.test:{port}"))
        .await
        .to_ascii_lowercase();
    assert!(response.starts_with("http/1.1 307"), "{response}");
    assert!(
        response.contains("location: https://shop.test:7443/hello?x=1"),
        "{response}"
    );
    // Other sites keep plain HTTP.
    assert!(get(port, "blog.test").await.starts_with("HTTP/1.1 200"));
}

/// Answers every request with a fixed body, to tell upstreams apart.
async fn named_upstream(name: &'static str) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        loop {
            let (mut stream, _) = listener.accept().await.unwrap();
            tokio::spawn(async move {
                read_head(&mut stream).await;
                let response = format!(
                    "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{name}",
                    name.len()
                );
                stream.write_all(response.as_bytes()).await.unwrap();
            });
        }
    });
    port
}

#[tokio::test]
async fn routes_subdomains_by_the_most_specific_rule() {
    use locdev_proxy::SubRoute;
    let site = named_upstream("site").await;
    let api = named_upstream("api").await;
    let tenants = named_upstream("tenants").await;
    let rule = |pattern: &str, port: Option<u16>| SubRoute {
        pattern: pattern.into(),
        port,
        label: format!("rule {pattern}"),
    };
    let route = Route {
        name: "shop".into(),
        port: Some(site),
        subdomains: vec![
            rule("api", Some(api)),
            rule("*.tenants", Some(tenants)),
            rule("ws", None),
        ],
        ..Default::default()
    };
    let proxy = start_proxy(vec![
        route.clone(),
        Route {
            name: "only".into(),
            port: Some(site),
            exclusive: true,
            subdomains: vec![rule("api", Some(api))],
            ..Default::default()
        },
    ])
    .await;

    let body = |r: String| r.rsplit("\r\n\r\n").next().unwrap_or("").to_string();
    assert_eq!(body(get(proxy, "shop.test").await), "site");
    assert_eq!(body(get(proxy, "api.shop.test").await), "api");
    assert_eq!(body(get(proxy, "acme.tenants.shop.test").await), "tenants");
    assert_eq!(
        body(get(proxy, "a.b.tenants.shop.test:80").await),
        "tenants"
    );
    // Wildcard on: anything else is the site.
    assert_eq!(body(get(proxy, "cliente1.shop.test").await), "site");
    assert!(get(proxy, "ws.shop.test").await.starts_with("HTTP/1.1 502"));

    // Wildcard off: only the site and listed subdomains.
    assert_eq!(body(get(proxy, "api.only.test").await), "api");
    assert_eq!(body(get(proxy, "only.test").await), "site");
    let off = get(proxy, "other.only.test").await;
    assert!(
        off.starts_with("HTTP/1.1 404") && off.contains("subdomain not configured"),
        "{off}"
    );
}

/// Answers any request with `response`, after checking what it got.
async fn fixed_upstream(respond: impl Fn(&str) -> String + Send + Sync + 'static) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let respond = Arc::new(respond);
    tokio::spawn(async move {
        loop {
            let (mut stream, _) = listener.accept().await.unwrap();
            let respond = respond.clone();
            tokio::spawn(async move {
                let head = read_head(&mut stream).await;
                let _ = stream.write_all(respond(&head).as_bytes()).await;
            });
        }
    });
    port
}

async fn exchange(port: u16, request: String) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).await.unwrap();
    response
}

#[tokio::test]
async fn a_site_on_the_network_keeps_its_own_address() {
    use locdev_proxy::lan::{Lan, Part};

    let vite = fixed_upstream(|head| {
        assert!(head.contains("origin: http://shop.test\r\n"), "{head}");
        let body = "const hmr = \"shop.test\"";
        format!(
            "HTTP/1.1 200 OK\r\ncontent-type: text/javascript\r\naccess-control-allow-origin: http://shop.test\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        )
    })
    .await;
    let site = fixed_upstream(move |head| {
        assert!(head.contains("host: shop.test\r\n"), "{head}");
        assert!(!head.contains("gzip"), "{head}");
        let body = format!(
            "<a href=\"https://shop.test/a\"></a><script src=\"http://localhost:{vite}/x.js\"></script>"
        );
        format!(
            "HTTP/1.1 302 Found\r\nlocation: http://shop.test/login\r\nset-cookie: s=1; Domain=shop.test; Secure\r\ncontent-type: text/html\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        )
    })
    .await;
    let table = Arc::new(Routes::default());
    table.replace([Route {
        name: "shop".into(),
        port: Some(site),
        helper: Some(vite),
        ..Default::default()
    }]);
    let lan = Lan::new(table, None);
    let mut ports = Vec::new();
    let mut tasks = Vec::new();
    for part in [Part::Site, Part::Helper] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        ports.push(listener.local_addr().unwrap().port());
        tasks.push(tokio::spawn(lan.clone().serve(
            listener,
            "shop".into(),
            part,
        )));
    }
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    let (page, assets) = (ports[0], ports[1]);

    let response = exchange(
        page,
        format!("GET / HTTP/1.1\r\nhost: 127.0.0.1:{page}\r\naccept-encoding: gzip\r\nconnection: close\r\n\r\n"),
    )
    .await;
    for part in [
        format!("location: http://127.0.0.1:{page}/login\r\n"),
        "set-cookie: s=1\r\n".into(),
        format!("href=\"http://127.0.0.1:{page}/a\""),
        format!("src=\"http://127.0.0.1:{assets}/x.js\""),
    ] {
        assert!(response.contains(&part), "{part} not in {response}");
    }

    // The asset server (plain HTTP here) sees the page's origin as the
    // site's, and reloads come back to the address the phone used.
    let response = exchange(
        assets,
        format!("GET /@vite/client HTTP/1.1\r\nhost: 127.0.0.1:{assets}\r\norigin: http://127.0.0.1:{page}\r\nconnection: close\r\n\r\n"),
    )
    .await;
    assert!(
        response.contains(&format!(
            "access-control-allow-origin: http://127.0.0.1:{page}\r\n"
        )) && response.contains("const hmr = \"127.0.0.1\""),
        "{response}"
    );

    // A domain pointed at this computer from outside gets nothing.
    let response = exchange(
        page,
        "GET / HTTP/1.1\r\nhost: evil.example\r\nconnection: close\r\n\r\n".into(),
    )
    .await;
    assert!(response.starts_with("HTTP/1.1 421"), "{response}");

    tasks[0].abort();
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    assert!(TcpStream::connect(("127.0.0.1", page)).await.is_err());
}

#[tokio::test]
async fn nuxt_shows_its_loading_page_under_the_sites_name() {
    let nuxt = fixed_upstream(|head| {
        let (status, body) = if head.contains("host: shop.localhost") {
            ("503 Service Unavailable", "<p>Starting Nuxt</p>")
        } else {
            (
                "403 Forbidden",
                "Forbidden: this host is not allowed. Pass it to `--host` or `devServer.allowedHosts`",
            )
        };
        format!(
            "HTTP/1.1 {status}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        )
    })
    .await;
    let proxy = start_proxy(vec![Route {
        name: "shop".into(),
        port: Some(nuxt),
        ..Default::default()
    }])
    .await;
    let ask = |accept: &str| {
        format!(
            "GET / HTTP/1.1\r\nhost: shop.test\r\naccept: {accept}\r\nconnection: close\r\n\r\n"
        )
    };
    let page = exchange(proxy, ask("text/html")).await;
    assert!(page.contains("Starting Nuxt"), "{page}");
    // Only pages: anything else gets Nuxt's own answer.
    let data = exchange(proxy, ask("application/json")).await;
    assert!(data.contains("Forbidden: this host"), "{data}");
}

/// A proxy with `forwards` and `<port>.test` on, and its table.
async fn start_outside(forwards: Vec<Route>) -> (u16, Arc<Routes>) {
    let table = Arc::new(Routes::default());
    table.set_forwards(forwards);
    table.set_port_names(true);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(Proxy::new(table.clone()).serve(listener));
    (port, table)
}

#[tokio::test]
async fn serves_any_port_by_name_or_number() {
    let upstream = echo_upstream().await;
    let (proxy, table) = start_outside(vec![Route::outside("shop", upstream)]).await;
    table.set_own_ports(vec![proxy]);

    for host in [
        "shop.test".to_string(),
        "api.shop.localhost".into(),
        format!("{upstream}.test"),
    ] {
        let response = get(proxy, &host).await;
        assert!(response.starts_with("HTTP/1.1 200"), "{host}: {response}");
        assert!(response.contains(&format!("host: {host}")), "{response}");
    }
    // Its own port would send the request around forever.
    let own = get(proxy, &format!("{proxy}.test")).await;
    assert!(own.starts_with("HTTP/1.1 404"), "{own}");
    let system = get(proxy, "22.test").await;
    assert!(system.starts_with("HTTP/1.1 404"), "{system}");

    table.set_port_names(false);
    let off = get(proxy, &format!("{upstream}.test")).await;
    assert!(off.starts_with("HTTP/1.1 404"), "{off}");
}

#[tokio::test]
async fn a_site_keeps_its_name_over_a_forward() {
    let (site, other) = (echo_upstream().await, 1);
    let (proxy, table) = start_outside(vec![Route::outside("shop", other)]).await;
    table.replace(vec![Route {
        name: "shop".into(),
        port: Some(site),
        ..Default::default()
    }]);
    assert!(get(proxy, "shop.test").await.starts_with("HTTP/1.1 200"));
}

#[tokio::test]
async fn reaches_servers_on_ipv6_loopback_only() {
    // Not every machine has IPv6.
    let Ok(listener) = TcpListener::bind("[::1]:0").await else {
        return;
    };
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        read_head(&mut stream).await;
        stream
            .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 3\r\nconnection: close\r\n\r\nsix")
            .await
            .unwrap();
    });
    let (proxy, _) = start_outside(vec![Route::outside("shop", port)]).await;
    let response = get(proxy, "shop.test").await;
    assert!(response.ends_with("six"), "{response}");
}

#[tokio::test]
async fn a_dev_server_that_refuses_the_host_sees_localhost() {
    // Vite's answer, chunked as Node sends it.
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        loop {
            let (mut stream, _) = listener.accept().await.unwrap();
            tokio::spawn(async move {
                let head = read_head(&mut stream).await.to_ascii_lowercase();
                let (status, body) = if head.contains("host: shop.localhost") {
                    ("200 OK", format!("hello\n{head}"))
                } else {
                    (
                        "403 Forbidden",
                        "Blocked request. This host (\"shop.test\") is not allowed.".to_string(),
                    )
                };
                let response = format!(
                    "HTTP/1.1 {status}\r\ntransfer-encoding: chunked\r\nconnection: close\r\n\r\n{:x}\r\n{body}\r\n0\r\n\r\n",
                    body.len()
                );
                stream.write_all(response.as_bytes()).await.unwrap();
            });
        }
    });
    let (proxy, _) = start_outside(vec![Route::outside("shop", port)]).await;

    // A script asked for before any page: the refusal arrives whole.
    let refused = get(proxy, "shop.test").await;
    assert!(refused.starts_with("HTTP/1.1 403"), "{refused}");
    assert!(refused.contains("Blocked request. This host (\"shop.test\") is not allowed."));

    let page = request(proxy, "shop.test", "accept: text/html\r\n").await;
    assert!(page.starts_with("HTTP/1.1 200"), "{page}");
    // From then on, everything (the hot reload's socket checks Origin too).
    let script = request(proxy, "shop.test", "origin: http://shop.test\r\n").await;
    assert!(script.starts_with("HTTP/1.1 200"), "{script}");
    assert!(script.contains("origin: http://shop.localhost"), "{script}");
}

async fn request(port: u16, host: &str, headers: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let request = format!("GET / HTTP/1.1\r\nhost: {host}\r\n{headers}connection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).await.unwrap();
    response
}

#[tokio::test]
async fn says_why_a_port_has_no_page() {
    let silent = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let silent_port = silent.local_addr().unwrap().port();
    tokio::spawn(async move {
        loop {
            let (mut stream, _) = silent.accept().await.unwrap();
            stream.write_all(b"\x15\x03\x01not http").await.unwrap();
        }
    });
    let free = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let free_port = free.local_addr().unwrap().port();
    drop(free);
    let (proxy, _) = start_outside(vec![
        Route::outside("db", silent_port),
        Route::outside("shop", free_port),
    ])
    .await;

    let nobody = get(proxy, "shop.test").await;
    assert!(nobody.starts_with("HTTP/1.1 502"), "{nobody}");
    assert!(nobody.contains(&format!("Nothing on port {free_port}")));
    let odd = get(proxy, "db.test").await;
    assert!(odd.starts_with("HTTP/1.1 502"), "{odd}");
    assert!(odd.contains("didn't answer"), "{odd}");
}

#[tokio::test]
async fn sign_in_comes_back_through_localhost() {
    let port = start_proxy(vec![Route {
        name: "shop".into(),
        port: Some(1),
        ..Default::default()
    }])
    .await;
    let ask = async |host: &str, path: &str| {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        let request = format!("GET {path} HTTP/1.1\r\nhost: {host}\r\nconnection: close\r\n\r\n");
        stream.write_all(request.as_bytes()).await.unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).await.unwrap();
        response
    };
    let localhost = format!("localhost:{port}");
    let back = ask(
        &localhost,
        "/_locdev/callback/shop/auth/google/callback?code=a%2Fb&state=1",
    )
    .await;
    assert!(back.starts_with("HTTP/1.1 307"), "{back}");
    let to = format!("location: http://shop.test:{port}/auth/google/callback?code=a%2Fb&state=1");
    assert!(back.contains(&to), "{back}");
    let nobody = ask(&localhost, "/_locdev/callback/other/x").await;
    assert!(nobody.starts_with("HTTP/1.1 404"), "{nobody}");

    let found = ask(
        &localhost,
        "/_locdev/login/.well-known/openid-configuration",
    )
    .await;
    assert!(found.contains(&format!(
        "\"issuer\":\"http://localhost:{port}/_locdev/login\""
    )));
    // On a site's own address the path is the site's.
    let site = ask("shop.test", "/_locdev/login/jwks").await;
    assert!(site.starts_with("HTTP/1.1 502"), "{site}");
}
