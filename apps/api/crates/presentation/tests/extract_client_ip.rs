use std::net::SocketAddr;

use axum::{Router, extract::ConnectInfo, extract::Request, middleware::Next, routing::get};
use axum_test::TestServer;
use pandu_presentation::extract::{ClientIp, UNKNOWN_CLIENT};

async fn show(ClientIp(address): ClientIp) -> String {
    address
}

fn server_from(peer: &str) -> TestServer {
    let peer: SocketAddr = peer.parse().unwrap();
    let app = Router::new()
        .route("/", get(show))
        .layer(axum::middleware::from_fn(
            move |mut request: Request, next: Next| async move {
                request.extensions_mut().insert(ConnectInfo(peer));
                next.run(request).await
            },
        ));
    TestServer::new(app)
}

async fn seen(peer: &str, header: &str) -> String {
    server_from(peer)
        .get("/")
        .add_header("x-real-ip", header)
        .await
        .text()
}

#[tokio::test]
async fn a_private_or_loopback_proxy_may_name_the_client() {
    for peer in [
        "127.0.0.1:5000",
        "10.1.2.3:5000",
        "172.18.0.5:5000",
        "192.168.1.9:5000",
        "[::1]:5000",
        "[fd00::7]:5000",
        "[::ffff:172.18.0.5]:5000",
    ] {
        assert_eq!(seen(peer, "203.0.113.9").await, "203.0.113.9", "{peer}");
    }
}

#[tokio::test]
async fn a_caller_from_the_open_internet_cannot_choose_its_own_address() {
    for peer in ["198.51.100.4:5000", "172.32.0.1:5000", "[2001:db8::4]:5000"] {
        let shown = seen(peer, "203.0.113.9").await;

        assert_ne!(shown, "203.0.113.9", "{peer}");
    }
    assert_eq!(seen("198.51.100.4:5000", "10.0.0.1").await, "198.51.100.4");
}

#[tokio::test]
async fn ipv6_clients_are_grouped_by_their_slash_64() {
    for given in [
        "2001:db8:1:2::1",
        "2001:db8:1:2:ffff:ffff:ffff:ffff",
        " 2001:0db8:0001:0002:0000:0000:0000:0099 ",
    ] {
        assert_eq!(
            seen("10.0.0.1:1", given).await,
            "2001:db8:1:2::/64",
            "{given}"
        );
    }
    assert_eq!(
        seen("10.0.0.1:1", "2001:db8:1:3::1").await,
        "2001:db8:1:3::/64"
    );
    assert_eq!(
        seen("10.0.0.1:1", "::ffff:203.0.113.9").await,
        "203.0.113.9"
    );
}

#[tokio::test]
async fn text_that_is_not_one_address_falls_back_to_the_proxy_itself() {
    for given in [
        "bukan-ip",
        "203.0.113.9, 10.0.0.1",
        "203.0.113.999",
        "",
        "203.0.113.9:80",
        "<script>",
    ] {
        assert_eq!(seen("10.0.0.1:1", given).await, "10.0.0.1", "{given}");
    }
}

#[tokio::test]
async fn without_a_connection_address_no_header_is_believed() {
    let server = TestServer::new(Router::new().route("/", get(show)));

    let response = server.get("/").add_header("x-real-ip", "203.0.113.9").await;

    assert_eq!(response.text(), UNKNOWN_CLIENT);
}
