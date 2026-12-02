use std::{fs::File, io::BufReader, net::SocketAddr, sync::Arc};

use axum::{routing::post, Json, Router};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use commun::{
    crypto::{derive_session_key, generate_keypair},
    BeaconPing, BeaconPong, HelloRequest, HelloResponse,
};
use hyper::server::conn::http1;
use hyper_util::rt::TokioIo;
use hyper_util::service::TowerToHyperService;
use obfstr::obfstr;
use rustls::ServerConfig;
use rustls_pemfile::{certs, private_key};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

async fn handle_hello(Json(req): Json<HelloRequest>) -> Json<HelloResponse> {
    let peer_bytes: [u8; 32] = B64
        .decode(&req.pub_key)
        .expect("b64 decode")
        .try_into()
        .expect("32 bytes");
    let peer_pub = x25519_dalek::PublicKey::from(peer_bytes);

    let (server_secret, server_pub) = generate_keypair();
    let shared = server_secret.diffie_hellman(&peer_pub);
    let _session_key = derive_session_key(shared);

    // TODO : stocker _session_key par agent_id dans un DashMap partagé
    tracing::info!("Handshake X25519 OK — session key dérivée");

    Json(HelloResponse {
        pub_key: B64.encode(server_pub.as_bytes()),
    })
}

async fn handle_ping(Json(ping): Json<BeaconPing>) -> Json<BeaconPong> {
    tracing::info!("Beacon #{} checked in ts={}", ping.id, ping.ts);
    Json(BeaconPong { id: ping.id, cmd: None })
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let hello_route = obfstr!("/hello").to_string();
    let ping_route = obfstr!("/ping").to_string();

    let app = Router::new()
        .route(&hello_route, post(handle_hello))
        .route(&ping_route, post(handle_ping));

    let port: u16 = std::env::var(obfstr!("C2_PORT"))
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(443);

    // Chargement du certificat et de la clé privée
    let cert_path = obfstr!("certs/cert.pem").to_string();
    let key_path = obfstr!("certs/key.pem").to_string();

    let cert_chain = certs(&mut BufReader::new(File::open(&cert_path).expect("cert.pem")))
        .collect::<Result<Vec<_>, _>>()
        .expect("parse certs");
    let key_der = private_key(&mut BufReader::new(File::open(&key_path).expect("key.pem")))
        .expect("parse key")
        .expect("key found");

    let tls_config = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(cert_chain, key_der)
        .expect("TLS config");

    let acceptor = TlsAcceptor::from(Arc::new(tls_config));
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = TcpListener::bind(addr).await.expect("bind");
    tracing::info!("C2 listening on https://0.0.0.0:{}", port);

    loop {
        let (stream, remote_addr) = match listener.accept().await {
            Ok(v) => v,
            Err(e) => { tracing::warn!("accept error: {}", e); continue; }
        };
        let acceptor = acceptor.clone();
        let app = app.clone();

        tokio::spawn(async move {
            match acceptor.accept(stream).await {
                Ok(tls_stream) => {
                    let io = TokioIo::new(tls_stream);
                    let svc = TowerToHyperService::new(app);
                    if let Err(e) = http1::Builder::new().serve_connection(io, svc).await {
                        tracing::debug!("connection {}: {}", remote_addr, e);
                    }
                }
                Err(e) => tracing::debug!("TLS handshake {}: {}", remote_addr, e),
            }
        });
    }
}
