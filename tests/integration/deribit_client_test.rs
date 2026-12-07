use futures_util::{SinkExt, StreamExt};
use std::time::Duration;

use tokio::net::TcpListener;
use tokio_tungstenite::{accept_async, tungstenite::Message};

#[tokio::test]
async fn authenticate_returns_auth_token_on_success() {
    // Given a client connected to a local WebSocket server that returns a known token.
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();

    // The fake server accepts one connection and replies to one request.
    tokio::spawn(async move {
        let (tcp, _) = listener.accept().await.unwrap();
        let mut ws = accept_async(tcp).await.unwrap();

        if let Some(Ok(Message::Text(text))) = ws.next().await {
            let req: serde_json::Value = serde_json::from_str(&text).unwrap();
            assert_eq!(req["method"], "public/auth");
            let id = req["id"].as_u64().expect("numeric JSON-RPC request id");
            let reply = serde_json::json!({
                "jsonrpc": "2.0",
                "id": id,
                "testnet": true,
                "result": {
                    "access_token": "test_access_token",
                    "refresh_token": "test_refresh_token",
                    "expires_in": 3600,
                    "scope": "account:read",
                    "token_type": "bearer"
                },
                "usIn": 0, "usOut": 0, "usDiff": 0
            });
            ws.send(Message::Text(reply.to_string())).await.unwrap();
        }
    });

    let client = trading_api::infrastructure::deribit::client::DeribitClient::connect(
        &format!("ws://127.0.0.1:{port}"),
        "test_client_id".to_string(),
        "test_client_secret".to_string(),
    )
    .await
    .expect("connect to fake server");

    // When the client authenticates.
    let token = tokio::time::timeout(Duration::from_secs(5), client.authenticate())
        .await
        .expect("authentication should finish within five seconds")
        .expect("authenticate");

    // Then the returned token contains the values sent by the server.
    assert_eq!(token.access_token(), "test_access_token");
    assert_eq!(token.refresh_token(), "test_refresh_token");
    assert_eq!(token.expires_in(), 3600);
}
