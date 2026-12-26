//! iroh_mobile_bridge — generic Iroh endpoint and framed stream bridge for React Native.

use std::{
    collections::{HashMap, VecDeque},
    net::SocketAddr,
    str::FromStr,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc, Mutex, OnceLock,
    },
    time::Duration,
};

use iroh::{
    endpoint::{Connection, Endpoint},
    EndpointAddr, EndpointId, RelayMap, RelayMode, RelayUrl, TransportAddr,
};
use iroh_tickets::endpoint::EndpointTicket;
use serde::Deserialize;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    runtime::{Builder as RuntimeBuilder, Runtime},
    sync::{mpsc, watch, Notify, OwnedSemaphorePermit, Semaphore},
    time,
};

const DEFAULT_ALPN: &str = "iroh-rn/1";
const MAX_FRAME_BYTES: u32 = 2 * 1024 * 1024;
const DEFAULT_CONNECT_TIMEOUT_MS: u64 = 4_500;
const SEND_QUEUE_FRAMES: usize = 64;
const MAX_SEND_QUEUE_BYTES: usize = 16 * 1024 * 1024;
const MAX_INBOX_FRAMES: usize = 256;
const MAX_INBOX_BYTES: usize = 16 * 1024 * 1024;
const MAX_CACHED_SESSIONS: usize = 32;
const MAX_RELAY_URLS: usize = 8;

mod tcp_forward;
pub use tcp_forward::{
    start_tcp_forwarder, stop_tcp_forwarder, tcp_forwarder_stats, TcpForwarderInfo,
    TcpForwarderOptions, TcpForwarderStats,
};

static STATE: OnceLock<Mutex<BridgeState>> = OnceLock::new();
static NEXT_CONNECTION_ID: AtomicU64 = AtomicU64::new(1);
static NEXT_SESSION_USE: AtomicU64 = AtomicU64::new(1);
#[cfg(target_os = "android")]
static ANDROID_CONTEXT_INITIALIZED: AtomicBool = AtomicBool::new(false);

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum IrohBridgeError {
    #[error("Iroh endpoint is already started")]
    AlreadyStarted,
    #[error("Iroh endpoint is not started")]
    NotStarted,
    #[error("Iroh connection is not open")]
    NotConnected,
    #[error("Invalid Iroh node id")]
    InvalidNodeId,
    #[error("Invalid Iroh address: {message}")]
    InvalidAddress { message: String },
    #[error("Invalid Iroh endpoint ticket: {message}")]
    InvalidTicket { message: String },
    #[error("Invalid Iroh dial target: {message}")]
    InvalidDialTarget { message: String },
    #[error("Invalid Iroh frame")]
    InvalidFrame,
    #[error("Iroh operation failed: {message}")]
    OperationFailed { message: String },
    #[error("Internal error")]
    InternalError,
}

struct BridgeState {
    runtime: Runtime,
    endpoint: Option<Endpoint>,
    external_lease: Arc<tokio::sync::Mutex<Option<SocketAddr>>>,
    node_id: Option<String>,
    alpns: Vec<Vec<u8>>,
    sessions: HashMap<String, ManagedSession>,
    connections: HashMap<String, ManagedConnection>,
}

#[derive(Clone)]
struct ManagedSession {
    connection: Connection,
    last_used: u64,
}

#[derive(Default)]
struct InboxState {
    frames: VecDeque<Vec<u8>>,
    bytes: usize,
}

#[derive(Clone)]
struct ManagedConnection {
    tx: mpsc::Sender<QueuedFrame>,
    send_capacity: Arc<Semaphore>,
    inbox: Arc<Mutex<InboxState>>,
    notify: Arc<Notify>,
    capacity: Arc<Notify>,
    close_tx: watch::Sender<bool>,
    closed: Arc<AtomicBool>,
}

struct QueuedFrame {
    payload: Vec<u8>,
    _capacity: OwnedSemaphorePermit,
}

fn state() -> &'static Mutex<BridgeState> {
    STATE.get_or_init(|| {
        let runtime = RuntimeBuilder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("failed to create iroh runtime");
        Mutex::new(BridgeState {
            runtime,
            endpoint: None,
            external_lease: Default::default(),
            node_id: None,
            alpns: Vec::new(),
            sessions: HashMap::new(),
            connections: HashMap::new(),
        })
    })
}

fn with_state<T>(
    f: impl FnOnce(&mut BridgeState) -> Result<T, IrohBridgeError>,
) -> Result<T, IrohBridgeError> {
    let mut guard = state().lock().map_err(|_| IrohBridgeError::InternalError)?;
    f(&mut guard)
}

fn err(error: impl std::fmt::Display) -> IrohBridgeError {
    IrohBridgeError::OperationFailed {
        message: error.to_string(),
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
/// Installs the process-wide Android JNI context required by Iroh DNS.
///
/// # Safety
///
/// `java_vm` must point to the live process `JavaVM`, and
/// `application_context` must be a valid long-lived global reference to an
/// Android `Context`. Both pointers must remain valid for the process lifetime.
pub unsafe extern "C" fn react_native_iroh_init_android_context(
    java_vm: *mut std::ffi::c_void,
    application_context: *mut std::ffi::c_void,
) -> u8 {
    if ANDROID_CONTEXT_INITIALIZED.load(Ordering::SeqCst) {
        return 1;
    }
    if java_vm.is_null() || application_context.is_null() {
        return 0;
    }

    let initialized = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // Iroh's Android DNS reader uses ndk_context. React Native/Expo does
        // not initialize it for Rust crates, so publish the JavaVM and the
        // long-lived Application context before constructing an Endpoint.
        iroh_dns::install_android_jni_context(java_vm, application_context);
    }))
    .is_ok();

    if initialized {
        ANDROID_CONTEXT_INITIALIZED.store(true, Ordering::SeqCst);
        1
    } else {
        0
    }
}

#[cfg(not(target_os = "android"))]
#[no_mangle]
/// No-op compatibility symbol for non-Android targets.
///
/// # Safety
///
/// The arguments are ignored and may be null on non-Android platforms.
pub unsafe extern "C" fn react_native_iroh_init_android_context(
    _java_vm: *mut std::ffi::c_void,
    _application_context: *mut std::ffi::c_void,
) -> u8 {
    1
}

fn normalize_node_id(input: &str) -> &str {
    input
        .strip_prefix("iroh+relay://")
        .or_else(|| input.strip_prefix("iroh://"))
        .unwrap_or(input)
        .trim()
}

fn parse_endpoint_id(input: &str) -> Result<EndpointId, IrohBridgeError> {
    let value = normalize_node_id(input);
    // `node_id()` publicly returns z-base-32. Iroh's `FromStr` parser accepts
    // hex/base32hex instead, so trying it first can reject—or worse,
    // ambiguously reinterpret—a valid public bridge id.
    EndpointId::from_z32(value)
        .or_else(|_| EndpointId::from_str(value))
        .map_err(|_| IrohBridgeError::InvalidNodeId)
}

#[derive(Debug, Deserialize)]
struct IrohAddressTicket {
    id: Option<String>,
    addrs: Option<Vec<String>>,
}

fn normalize_dial_hint(input: &str) -> &str {
    input
        .strip_prefix("iroh+ticket://")
        .or_else(|| input.strip_prefix("iroh+ticket:"))
        .unwrap_or(input)
        .trim()
}

fn invalid_address(message: impl Into<String>) -> IrohBridgeError {
    IrohBridgeError::InvalidAddress {
        message: message.into(),
    }
}

fn invalid_ticket(message: impl Into<String>) -> IrohBridgeError {
    IrohBridgeError::InvalidTicket {
        message: message.into(),
    }
}

fn invalid_dial_target(message: impl Into<String>) -> IrohBridgeError {
    IrohBridgeError::InvalidDialTarget {
        message: message.into(),
    }
}

fn parse_direct_addr(input: &str) -> Result<TransportAddr, IrohBridgeError> {
    let value = input
        .trim()
        .strip_prefix("iroh+direct://")
        .or_else(|| input.trim().strip_prefix("ip:"))
        .unwrap_or(input.trim());

    if value.is_empty() {
        return Err(invalid_address("direct address must not be empty"));
    }

    SocketAddr::from_str(value)
        .map(TransportAddr::Ip)
        .map_err(|_| invalid_address(format!("invalid direct socket address \"{value}\"")))
}

fn parse_relay_addr(input: &str) -> Result<TransportAddr, IrohBridgeError> {
    let value = input.trim().strip_prefix("relay:").unwrap_or(input.trim());
    if value.is_empty() {
        return Err(invalid_address("relay URL must not be empty"));
    }

    RelayUrl::from_str(value)
        .map(TransportAddr::Relay)
        .map_err(|_| invalid_address(format!("invalid relay URL \"{value}\"")))
}

fn parse_transport_addr(input: &str) -> Result<TransportAddr, IrohBridgeError> {
    let value = input.trim();
    if value.starts_with("http://") || value.starts_with("https://") || value.starts_with("relay:")
    {
        parse_relay_addr(value)
    } else {
        parse_direct_addr(value)
    }
}

fn endpoint_addr_from_ticket(ticket: &str) -> Result<EndpointAddr, IrohBridgeError> {
    let value = normalize_dial_hint(ticket);
    if value.is_empty() {
        return Err(invalid_ticket("ticket must not be empty"));
    }
    let ticket = EndpointTicket::from_str(value)
        .map_err(|error| invalid_ticket(format!("could not decode ticket: {error}")))?;
    let endpoint_addr: EndpointAddr = ticket.into();
    if endpoint_addr.addrs.is_empty() {
        return Err(invalid_ticket(
            "ticket must include at least one direct address or relay URL",
        ));
    }
    Ok(endpoint_addr)
}

fn endpoint_addr_from_typed_target(
    target_kind: &str,
    node_id: Option<&str>,
    endpoint_ticket: Option<&str>,
    direct_addresses: Option<Vec<String>>,
    relay_url: Option<&str>,
) -> Result<EndpointAddr, IrohBridgeError> {
    match target_kind.trim() {
        "endpoint-ticket" => {
            if node_id.is_some() || direct_addresses.is_some() || relay_url.is_some() {
                return Err(invalid_dial_target(
                    "endpoint-ticket accepts only the ticket field",
                ));
            }
            let ticket = endpoint_ticket
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| invalid_dial_target("endpoint-ticket requires a ticket"))?;
            endpoint_addr_from_ticket(ticket)
        }
        "endpoint-address" => {
            if endpoint_ticket.is_some() {
                return Err(invalid_dial_target(
                    "endpoint-address does not accept an endpoint ticket",
                ));
            }
            let remote_id = node_id
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| invalid_dial_target("endpoint-address requires a node id"))
                .and_then(parse_endpoint_id)?;
            let mut addrs = Vec::new();
            for address in direct_addresses.unwrap_or_default() {
                addrs.push(parse_direct_addr(&address)?);
            }
            if let Some(relay_url) = relay_url {
                addrs.push(parse_relay_addr(relay_url)?);
            }
            if addrs.is_empty() {
                return Err(invalid_dial_target(
                    "endpoint-address requires at least one direct address or relay URL",
                ));
            }
            Ok(EndpointAddr::from_parts(remote_id, addrs))
        }
        other => Err(invalid_dial_target(format!(
            "unsupported target kind \"{other}\""
        ))),
    }
}

fn normalize_alpn(alpn: &str) -> Result<Vec<u8>, IrohBridgeError> {
    let value = alpn.trim();
    if value.is_empty() {
        return Err(err("Iroh ALPN must not be empty"));
    }
    Ok(value.as_bytes().to_vec())
}

fn normalize_alpn_list(alpns: Option<Vec<String>>) -> Result<Vec<Vec<u8>>, IrohBridgeError> {
    let values = alpns.unwrap_or_else(|| vec![DEFAULT_ALPN.to_string()]);
    if values.is_empty() {
        return Err(err("At least one Iroh ALPN is required"));
    }
    values
        .iter()
        .map(|value| normalize_alpn(value))
        .collect::<Result<Vec<_>, _>>()
}

fn endpoint_addr_from_hint(
    remote_id: EndpointId,
    address_hint: Option<&str>,
) -> Result<EndpointAddr, IrohBridgeError> {
    let Some(hint) = address_hint
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return Err(err("Iroh addressing hint is required for dialing"));
    };

    if hint.starts_with("iroh+relay://") {
        return Err(err(
            "Iroh relay hint did not include a relay server URL or direct addresses",
        ));
    }

    let hint = normalize_dial_hint(hint);
    if hint.starts_with('{') {
        let ticket: IrohAddressTicket = serde_json::from_str(hint)
            .map_err(|error| invalid_ticket(format!("invalid legacy JSON ticket: {error}")))?;
        let ticket_id = match ticket.id.as_deref() {
            Some(id) => parse_endpoint_id(id)?,
            None => remote_id,
        };
        if ticket_id != remote_id {
            return Err(invalid_ticket(
                "legacy JSON ticket endpoint id does not match requested node id",
            ));
        }
        let addrs = ticket
            .addrs
            .unwrap_or_default()
            .into_iter()
            .map(|addr| parse_transport_addr(&addr))
            .collect::<Result<Vec<_>, _>>()?;
        if addrs.is_empty() {
            return Err(invalid_address(
                "Iroh addressing hint did not include usable addresses",
            ));
        }
        return Ok(EndpointAddr::from_parts(ticket_id, addrs));
    }

    if hint.starts_with("endpoint") {
        let endpoint_addr = endpoint_addr_from_ticket(hint)?;
        if endpoint_addr.id != remote_id {
            return Err(invalid_ticket(
                "endpoint ticket id does not match requested node id",
            ));
        }
        return Ok(endpoint_addr);
    }

    let addr = parse_transport_addr(hint)?;
    Ok(EndpointAddr::from_parts(remote_id, [addr]))
}

async fn write_frame<W>(writer: &mut W, payload: &[u8]) -> Result<(), IrohBridgeError>
where
    W: AsyncWriteExt + Unpin,
{
    if payload.is_empty() || payload.len() > MAX_FRAME_BYTES as usize {
        return Err(IrohBridgeError::InvalidFrame);
    }
    writer
        .write_all(&(payload.len() as u32).to_be_bytes())
        .await
        .map_err(err)?;
    writer.write_all(payload).await.map_err(err)?;
    writer.flush().await.map_err(err)?;
    Ok(())
}

async fn read_frame<R>(reader: &mut R) -> Result<Option<Vec<u8>>, IrohBridgeError>
where
    R: AsyncReadExt + Unpin,
{
    let mut len_buf = [0u8; 4];
    match reader.read_exact(&mut len_buf).await {
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(error) => return Err(err(error)),
    }
    let len = u32::from_be_bytes(len_buf);
    if len == 0 || len > MAX_FRAME_BYTES {
        return Err(IrohBridgeError::InvalidFrame);
    }
    let mut payload = vec![0u8; len as usize];
    reader.read_exact(&mut payload).await.map_err(err)?;
    Ok(Some(payload))
}

fn session_key(remote_id: &EndpointId, alpn: &[u8]) -> String {
    format!("{}:{}", remote_id.to_z32(), hex::encode(alpn))
}

fn cache_session(state: &mut BridgeState, key: String, connection: Connection) {
    state.sessions.insert(
        key,
        ManagedSession {
            connection,
            last_used: NEXT_SESSION_USE.fetch_add(1, Ordering::Relaxed),
        },
    );
    while state.sessions.len() > MAX_CACHED_SESSIONS {
        let Some(oldest) = state
            .sessions
            .iter()
            .min_by_key(|(_, session)| session.last_used)
            .map(|(key, _)| key.clone())
        else {
            break;
        };
        state.sessions.remove(&oldest);
    }
}

async fn enqueue_inbox_frame(
    inbox: &Arc<Mutex<InboxState>>,
    capacity: &Arc<Notify>,
    close_rx: &mut watch::Receiver<bool>,
    payload: Vec<u8>,
) -> bool {
    let mut pending = Some(payload);
    loop {
        if *close_rx.borrow() {
            return false;
        }
        let capacity_notified = capacity.notified();
        {
            let Ok(mut guard) = inbox.lock() else {
                return false;
            };
            let payload = pending.as_ref().expect("pending inbox payload");
            if guard.frames.len() < MAX_INBOX_FRAMES
                && guard.bytes.saturating_add(payload.len()) <= MAX_INBOX_BYTES
            {
                let payload = pending.take().expect("pending inbox payload");
                guard.bytes += payload.len();
                guard.frames.push_back(payload);
                return true;
            }
        }
        tokio::select! {
            _ = capacity_notified => {}
            changed = close_rx.changed() => {
                if changed.is_err() || *close_rx.borrow() {
                    return false;
                }
            }
        }
    }
}

async fn open_bi_with_timeout(
    connection: &Connection,
    timeout: Duration,
) -> Result<(iroh::endpoint::SendStream, iroh::endpoint::RecvStream), IrohBridgeError> {
    time::timeout(timeout, connection.open_bi())
        .await
        .map_err(|_| err("Iroh stream open timed out"))?
        .map_err(err)
}

/// Returns the version of this bridge module.
#[uniffi::export]
fn bridge_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Why a dial may be failing, as a JSON string (best effort, never an error).
///
/// A timed-out `connect` says nothing about where it stopped. This reports what the endpoint can see: whether it
/// reached a home relay, its own addresses, and whether the peer's relay host resolves and accepts TCP on 443.
/// Typical readings: `dns.error` set = name resolution fails on this network; `tcp` all failing = the relay is
/// unreachable from here; everything fine = the relay cannot reach the peer (the peer lost its relay connection).
///
/// Async on purpose: the probe takes seconds and must not hold the JavaScript thread.
#[uniffi::export]
async fn dial_diagnostics(relay_url: Option<String>, timeout_ms: Option<u32>) -> String {
    let (done, result) = tokio::sync::oneshot::channel();
    std::thread::spawn(move || {
        let _ = done.send(dial_diagnostics_blocking(relay_url, timeout_ms));
    });
    result.await.unwrap_or_else(|_| {
        serde_json::json!({ "running": false, "error": "diagnostics task ended early" }).to_string()
    })
}

fn dial_diagnostics_blocking(relay_url: Option<String>, timeout_ms: Option<u32>) -> String {
    let timeout = Duration::from_millis(
        timeout_ms
            .map(u64::from)
            .filter(|value| *value > 0)
            .unwrap_or(4_000)
            .min(15_000),
    );
    let state = with_state(|state| {
        Ok((
            state.endpoint.clone(),
            state.runtime.handle().clone(),
            state.sessions.len(),
            state.connections.len(),
        ))
    });
    let Ok((endpoint, runtime, sessions, streams)) = state else {
        return serde_json::json!({ "running": false, "error": "bridge state unavailable" })
            .to_string();
    };
    let Some(endpoint) = endpoint else {
        return serde_json::json!({ "running": false }).to_string();
    };
    runtime.block_on(async move {
        let started = std::time::Instant::now();
        let home_relay_connected = time::timeout(timeout, endpoint.online()).await.is_ok();
        let online_ms = started.elapsed().as_millis() as u64;
        let addr = endpoint.addr();
        let mut home_relays = Vec::new();
        let (mut ipv4, mut ipv6) = (0u32, 0u32);
        for transport in addr.addrs.iter() {
            match transport {
                TransportAddr::Relay(url) => home_relays.push(url.to_string()),
                TransportAddr::Ip(socket) if socket.is_ipv4() => ipv4 += 1,
                TransportAddr::Ip(_) => ipv6 += 1,
                _ => {}
            }
        }
        let mut report = serde_json::json!({
            "running": true,
            "nodeId": endpoint.id().to_z32(),
            "homeRelayConnected": home_relay_connected,
            "homeRelayWaitMs": online_ms,
            "homeRelays": home_relays,
            "localIpv4Addrs": ipv4,
            "localIpv6Addrs": ipv6,
            "cachedSessions": sessions,
            "openStreams": streams,
        });
        let Some(relay) = relay_url
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        else {
            return report.to_string();
        };
        let host = RelayUrl::from_str(relay).ok().and_then(|url| {
            url.host_str()
                .map(|host| host.trim_end_matches('.').to_string())
        });
        let Some(host) = host else {
            report["relay"] = serde_json::json!({ "url": relay, "error": "invalid relay URL" });
            return report.to_string();
        };
        let mut relay_report = serde_json::json!({ "host": host });
        let dns_started = std::time::Instant::now();
        let resolved: Result<Vec<std::net::IpAddr>, String> = match endpoint.dns_resolver() {
            Ok(resolver) => resolver
                .lookup_ipv4_ipv6(host.clone(), timeout)
                .await
                .map(|addrs| addrs.collect())
                .map_err(|error| error.to_string()),
            Err(error) => Err(error.to_string()),
        };
        relay_report["dnsMs"] = serde_json::json!(dns_started.elapsed().as_millis() as u64);
        match resolved {
            Err(error) => relay_report["dns"] = serde_json::json!({ "error": error }),
            Ok(addrs) => {
                relay_report["dns"] = serde_json::json!({
                    "ipv4": addrs.iter().filter(|ip| ip.is_ipv4()).count(),
                    "ipv6": addrs.iter().filter(|ip| ip.is_ipv6()).count(),
                });
                let mut tcp = Vec::new();
                let first_v4 = addrs.iter().find(|ip| ip.is_ipv4()).copied();
                let first_v6 = addrs.iter().find(|ip| ip.is_ipv6()).copied();
                for ip in [first_v4, first_v6].into_iter().flatten() {
                    let tcp_started = std::time::Instant::now();
                    let outcome = time::timeout(
                        timeout,
                        tokio::net::TcpStream::connect(SocketAddr::new(ip, 443)),
                    )
                    .await;
                    tcp.push(serde_json::json!({
                        "family": if ip.is_ipv4() { "ipv4" } else { "ipv6" },
                        "ok": matches!(outcome, Ok(Ok(_))),
                        "ms": tcp_started.elapsed().as_millis() as u64,
                        "error": match outcome {
                            Ok(Ok(_)) => serde_json::Value::Null,
                            Ok(Err(error)) => serde_json::json!(error.to_string()),
                            Err(_) => serde_json::json!("timed out"),
                        },
                    }));
                }
                relay_report["tcp"] = serde_json::json!(tcp);
            }
        }
        report["relay"] = relay_report;
        report.to_string()
    })
}

// A trusted observer reached directly from this endpoint can report its NAT
// mapping. Never infer the public port from the local socket or a TCP request.
fn public_mapping(addr: SocketAddr) -> bool {
    let std::net::IpAddr::V4(ip) = addr.ip() else {
        return false;
    };
    let [a, b, c, _] = ip.octets();
    addr.port() != 0
        && a != 0
        && a < 224
        && !ip.is_private()
        && !ip.is_loopback()
        && !ip.is_link_local()
        && !ip.is_documentation()
        && !matches!(
            (a, b, c),
            (100, 64..=127, _) | (198, 18..=19, _) | (192, 0, 0) | (192, 88, 99)
        )
}

/// Accept at most one short-lived external candidate per endpoint. The caller
/// must authenticate and trust the observer and supply its live peer id.
#[uniffi::export]
async fn accept_observed_address(node_id: String, alpn: String, address: String) -> bool {
    let Ok(addr) = address.parse::<SocketAddr>() else {
        return false;
    };
    if !public_mapping(addr) {
        return false;
    }
    let Ok((ep, lease, runtime)) = with_state(|s| {
        let key = session_key(&parse_endpoint_id(&node_id)?, &normalize_alpn(&alpn)?);
        let conn = &s
            .sessions
            .get(&key)
            .ok_or(IrohBridgeError::NotConnected)?
            .connection;
        if conn.close_reason().is_some()
            || !conn.paths().iter().any(|p| p.is_selected() && p.is_ip())
        {
            return Err(IrohBridgeError::NotConnected);
        }
        Ok((
            s.endpoint.clone().ok_or(IrohBridgeError::NotConnected)?,
            s.external_lease.clone(),
            s.runtime.handle().clone(),
        ))
    }) else {
        return false;
    };
    let (done, ready) = tokio::sync::oneshot::channel();
    runtime.spawn(async move {
        {
            let mut active = lease.lock().await;
            if active.is_some() {
                let _ = done.send(*active == Some(addr));
                return;
            }
            ep.add_external_addr(addr).await;
            *active = Some(addr);
        }
        let _ = done.send(true);
        tokio::time::sleep(Duration::from_secs(30)).await;
        let mut active = lease.lock().await;
        ep.remove_external_addr(&addr).await;
        *active = None;
    });
    ready.await.unwrap_or(false)
}

/// Network path of the cached QUIC session to `node_id` for `alpn`, as a JSON string (never an error).
///
/// `path` is what the session has open right now: `direct` (IP paths only), `relay` (relay paths only),
/// `mixed` (a direct and a relay path are open at once) or `none` (no live session for this peer and ALPN).
/// `selected` is the kind of path QUIC currently sends application data on (`direct`, `relay`, or null).
/// `relayUrl` is the relay of the selected relay path, or of any open relay path, when one exists.
///
/// Synchronous and non-blocking: it reads a snapshot from the QUIC connection and never dials.
#[uniffi::export]
fn peer_path(node_id: String, alpn: String) -> String {
    use iroh::Watcher;
    let snapshot = with_state(|state| {
        let remote_id = parse_endpoint_id(&node_id)?;
        let key = session_key(&remote_id, &normalize_alpn(&alpn)?);
        Ok(state
            .sessions
            .get(&key)
            .map(|session| (session.connection.clone(), state.endpoint.clone())))
    })
    .ok()
    .flatten();
    let Some((connection, endpoint)) = snapshot else {
        return connection_path_report(None).to_string();
    };
    let mut report = connection_path_report(Some(&connection));
    // Read the latest network report without probing, waiting or exporting addresses.
    if let Some(endpoint) = endpoint {
        let net = endpoint.net_report().get();
        report["endpointHolepunchAttempts"] =
            endpoint.metrics().socket.holepunch_attempts.get().into();
        report["network"] = serde_json::json!({
            "reportReady": net.is_some(),
            "observedV4": net.as_ref().map(|n| n.global_v4.is_some()),
            "observedV6": net.as_ref().map(|n| n.global_v6.is_some()),
            "udpV4": net.as_ref().map(|n| n.udp_v4),
            "udpV6": net.as_ref().map(|n| n.udp_v6),
            "mappingVariesV4": net.as_ref().and_then(|n| n.mapping_varies_by_dest_ipv4),
        });
    }
    report.to_string()
}

fn connection_path_report(connection: Option<&Connection>) -> serde_json::Value {
    let none =
        serde_json::json!({ "path": "none", "selected": null, "relayUrl": null, "openPaths": 0 });
    let Some(connection) = connection.filter(|connection| connection.close_reason().is_none())
    else {
        return none;
    };
    let (mut direct_open, mut relay_open) = (false, None::<String>);
    let (mut selected, mut selected_relay) = (None::<&str>, None::<String>);
    let mut selected_shared_v4 = None;
    let mut open_paths = 0u32;
    for path in connection.paths().iter() {
        open_paths += 1;
        let relay = match path.remote_addr() {
            TransportAddr::Relay(url) => Some(url.to_string()),
            _ => None,
        };
        if path.is_ip() {
            direct_open = true;
        }
        if let Some(url) = &relay {
            relay_open.get_or_insert_with(|| url.clone());
        }
        if path.is_selected() {
            selected = if path.is_ip() {
                Some("direct")
            } else if relay.is_some() {
                Some("relay")
            } else {
                None
            };
            if let TransportAddr::Ip(socket) = path.remote_addr() {
                if let std::net::IpAddr::V4(ip) = socket.ip().to_canonical() {
                    // Shared address space (100.64/10) can also be used by VPNs.
                    selected_shared_v4 =
                        Some(ip.octets()[0] == 100 && (64..128).contains(&ip.octets()[1]));
                }
            }
            selected_relay = relay;
        }
    }
    let path = match (direct_open, relay_open.is_some()) {
        (true, true) => "mixed",
        (true, false) => "direct",
        (false, true) => "relay",
        (false, false) => "none",
    };
    serde_json::json!({
        "path": path,
        "selected": selected,
        "relayUrl": selected_relay.or(relay_open),
        "openPaths": open_paths,
        "selectedSharedV4": selected_shared_v4,
    })
}

/// Returns the Iroh node id as z-base-32, matching @momics/iroh-http-node.
#[uniffi::export]
fn node_id() -> String {
    with_state(|state| Ok(state.node_id.clone().unwrap_or_default())).unwrap_or_default()
}

/// Options for [`start_with_options`].
#[derive(uniffi::Record)]
pub struct EndpointStartOptions {
    /// ALPNs accepted by this endpoint. `None` uses the default ALPN.
    pub alpns: Option<Vec<String>>,
    /// Relay servers. `None` uses the Iroh default relays, an empty list disables
    /// relays (direct addresses only), and a non-empty list uses only those relays.
    pub relay_urls: Option<Vec<String>>,
    /// 32-byte Ed25519 secret key as 64 hex chars, for a stable endpoint id across
    /// restarts. `None` creates a fresh random identity.
    pub secret_key: Option<String>,
}

/// Start the Iroh endpoint.
#[uniffi::export]
fn start(alpns: Option<Vec<String>>) -> Result<(), IrohBridgeError> {
    start_endpoint(alpns, RelayMode::Default, None)
}

/// Start the Iroh endpoint with explicit options (custom or disabled relays).
#[uniffi::export]
fn start_with_options(options: EndpointStartOptions) -> Result<(), IrohBridgeError> {
    let relay_mode = relay_mode_from_urls(options.relay_urls)?;
    let secret_key = options
        .secret_key
        .as_deref()
        .map(parse_secret_key)
        .transpose()?;
    start_endpoint(options.alpns, relay_mode, secret_key)
}

fn parse_secret_key(value: &str) -> Result<iroh::SecretKey, IrohBridgeError> {
    let trimmed = value.trim();
    if trimmed.len() != 64 || !trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(err("secret key must be 64 hex characters"));
    }
    let mut bytes = [0u8; 32];
    for (index, chunk) in trimmed.as_bytes().chunks(2).enumerate() {
        let pair = std::str::from_utf8(chunk).map_err(err)?;
        bytes[index] = u8::from_str_radix(pair, 16).map_err(err)?;
    }
    Ok(iroh::SecretKey::from_bytes(&bytes))
}

/// Returns the running endpoint id as lowercase hex (empty when stopped).
#[uniffi::export]
fn node_id_hex() -> String {
    with_state(|state| {
        Ok(state
            .endpoint
            .as_ref()
            .map(|endpoint| {
                endpoint
                    .id()
                    .as_bytes()
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect()
            })
            .unwrap_or_default())
    })
    .unwrap_or_default()
}

fn relay_mode_from_urls(relay_urls: Option<Vec<String>>) -> Result<RelayMode, IrohBridgeError> {
    let Some(values) = relay_urls else {
        return Ok(RelayMode::Default);
    };
    let mut urls: Vec<RelayUrl> = Vec::new();
    for value in values {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(err("relay URL must not be empty"));
        }
        let url = RelayUrl::from_str(trimmed).map_err(|_| err("invalid relay URL"))?;
        if !matches!(url.scheme(), "https" | "http") {
            return Err(err("relay URL must use https or http"));
        }
        if !urls.contains(&url) {
            urls.push(url);
        }
    }
    if urls.len() > MAX_RELAY_URLS {
        return Err(err("too many relay URLs"));
    }
    if urls.is_empty() {
        return Ok(RelayMode::Disabled);
    }
    Ok(RelayMode::Custom(RelayMap::from_iter(urls)))
}

fn start_endpoint(
    alpns: Option<Vec<String>>,
    relay_mode: RelayMode,
    secret_key: Option<iroh::SecretKey>,
) -> Result<(), IrohBridgeError> {
    with_state(|state| {
        if state.endpoint.is_some() {
            return Ok(());
        }
        let endpoint_alpns = normalize_alpn_list(alpns)?;

        let endpoint = state.runtime.block_on(async {
            // presets::Minimal leaves RelayMode::Disabled, which strips the relay
            // transport entirely: relay candidates in the peer's EndpointAddr are
            // undialable and NAT hole punching (coordinated over relays) never
            // happens, so connects only succeed when a direct addr is reachable
            // (same LAN). The caller picks the default relays, its own relays, or
            // explicitly disables them.
            let mut builder = Endpoint::builder(iroh::endpoint::presets::Minimal)
                .relay_mode(relay_mode)
                .alpns(endpoint_alpns.clone());
            if let Some(secret_key) = secret_key {
                builder = builder.secret_key(secret_key);
            }
            builder.bind().await.map_err(err)
        })?;
        state.node_id = Some(endpoint.id().to_z32());
        state.alpns = endpoint_alpns;
        state.external_lease = Default::default();
        state.endpoint = Some(endpoint);
        Ok(())
    })
}

/// Stop the Iroh endpoint and close all active connections.
#[uniffi::export]
fn stop() {
    tcp_forward::stop_all_tcp_forwarders();
    let _ = with_state(|state| {
        for (_, connection) in state.connections.drain() {
            connection.closed.store(true, Ordering::SeqCst);
            let _ = connection.close_tx.send(true);
            connection.notify.notify_one();
            connection.capacity.notify_waiters();
        }
        state.sessions.clear();
        if let Some(endpoint) = state.endpoint.take() {
            state.runtime.block_on(async move {
                endpoint.close().await;
            });
        }
        state.node_id = None;
        state.alpns = Vec::new();
        Ok(())
    });
}

/// Returns true if the endpoint is running.
#[uniffi::export]
fn is_running() -> bool {
    with_state(|state| Ok(state.endpoint.is_some())).unwrap_or(false)
}

/// Dial or reuse a remote Iroh session and open one bidirectional framed stream.
#[uniffi::export]
fn connect(
    node_id: String,
    alpn: String,
    address_hint: Option<String>,
    timeout_ms: Option<u32>,
) -> Result<String, IrohBridgeError> {
    let remote_id = parse_endpoint_id(&node_id)?;
    let endpoint_addr = endpoint_addr_from_hint(remote_id, address_hint.as_deref())?;
    connect_endpoint_addr(endpoint_addr, alpn, timeout_ms)
}

/// Dial a typed endpoint target and open one bidirectional framed stream.
///
/// This is the preferred API for new integrations. `connect` remains available
/// for consumers using the legacy `node_id` + free-form address hint contract.
#[uniffi::export]
fn connect_target(
    target_kind: String,
    node_id: Option<String>,
    endpoint_ticket: Option<String>,
    direct_addresses: Option<Vec<String>>,
    relay_url: Option<String>,
    alpn: String,
    timeout_ms: Option<u32>,
) -> Result<String, IrohBridgeError> {
    let endpoint_addr = endpoint_addr_from_typed_target(
        &target_kind,
        node_id.as_deref(),
        endpoint_ticket.as_deref(),
        direct_addresses,
        relay_url.as_deref(),
    )?;
    connect_endpoint_addr(endpoint_addr, alpn, timeout_ms)
}

fn connect_endpoint_addr(
    endpoint_addr: EndpointAddr,
    alpn: String,
    timeout_ms: Option<u32>,
) -> Result<String, IrohBridgeError> {
    let remote_id = endpoint_addr.id;
    let alpn_bytes = normalize_alpn(&alpn)?;
    let key = session_key(&remote_id, &alpn_bytes);
    let timeout = Duration::from_millis(
        timeout_ms
            .map(u64::from)
            .filter(|value| *value > 0)
            .unwrap_or(DEFAULT_CONNECT_TIMEOUT_MS),
    );

    let (endpoint, runtime, cached) = with_state(|state| {
        let endpoint = state.endpoint.clone().ok_or(IrohBridgeError::NotStarted)?;
        let cached = state.sessions.get_mut(&key).and_then(|session| {
            if session.connection.close_reason().is_some() {
                None
            } else {
                session.last_used = NEXT_SESSION_USE.fetch_add(1, Ordering::Relaxed);
                Some(session.connection.clone())
            }
        });
        if cached.is_none() {
            state.sessions.remove(&key);
        }
        Ok((endpoint, state.runtime.handle().clone(), cached))
    })?;

    // `connect()` remains source-compatible, but now means "open one framed
    // stream on the peer session". Repeated calls for the same peer + ALPN
    // reuse one QUIC connection, so independent app requests avoid HOL.
    let (session, mut send_stream, mut recv_stream) = runtime.block_on(async {
        if let Some(connection) = cached {
            if let Ok((send, recv)) = open_bi_with_timeout(&connection, timeout).await {
                return Ok((connection, send, recv));
            }
        }

        let connection = time::timeout(timeout, endpoint.connect(endpoint_addr, &alpn_bytes))
            .await
            .map_err(|_| err("Iroh connect timed out"))?
            .map_err(err)?;
        let (send, recv) = open_bi_with_timeout(&connection, timeout).await?;
        Ok((connection, send, recv))
    })?;

    with_state(|state| {
        cache_session(state, key, session);
        Ok(())
    })?;

    let connection_id = format!("iroh-{}", NEXT_CONNECTION_ID.fetch_add(1, Ordering::SeqCst));
    let (tx, mut rx) = mpsc::channel::<QueuedFrame>(SEND_QUEUE_FRAMES);
    let send_capacity = Arc::new(Semaphore::new(MAX_SEND_QUEUE_BYTES));
    let inbox = Arc::new(Mutex::new(InboxState::default()));
    let notify = Arc::new(Notify::new());
    let capacity = Arc::new(Notify::new());
    let closed = Arc::new(AtomicBool::new(false));
    let (close_tx, mut writer_close_rx) = watch::channel(false);
    let mut reader_close_rx = close_tx.subscribe();

    let writer_closed = closed.clone();
    let writer_notify = notify.clone();
    let writer_capacity = capacity.clone();
    let writer_close_tx = close_tx.clone();
    runtime.spawn(async move {
        let mut cancelled = false;
        loop {
            tokio::select! {
                changed = writer_close_rx.changed() => {
                    if changed.is_err() || *writer_close_rx.borrow() {
                        cancelled = true;
                        break;
                    }
                }
                frame = rx.recv() => {
                    let Some(frame) = frame else { break; };
                    let write = tokio::select! {
                        changed = writer_close_rx.changed() => {
                            cancelled = changed.is_err() || *writer_close_rx.borrow();
                            None
                        }
                        result = write_frame(&mut send_stream, &frame.payload) => Some(result),
                    };
                    if !matches!(write, Some(Ok(()))) {
                        break;
                    }
                }
            }
        }
        if cancelled {
            let _ = send_stream.reset(0u32.into());
        } else {
            let _ = send_stream.finish();
        }
        writer_closed.store(true, Ordering::SeqCst);
        let _ = writer_close_tx.send(true);
        writer_notify.notify_one();
        writer_capacity.notify_waiters();
    });

    let reader_inbox = inbox.clone();
    let reader_notify = notify.clone();
    let reader_capacity = capacity.clone();
    let reader_closed = closed.clone();
    let reader_close_tx = close_tx.clone();
    runtime.spawn(async move {
        let mut cancelled = false;
        loop {
            let read = tokio::select! {
                changed = reader_close_rx.changed() => {
                    if changed.is_err() || *reader_close_rx.borrow() {
                        cancelled = true;
                        break;
                    }
                    continue;
                }
                read = read_frame(&mut recv_stream) => read,
            };
            match read {
                Ok(Some(payload)) => {
                    if !enqueue_inbox_frame(
                        &reader_inbox,
                        &reader_capacity,
                        &mut reader_close_rx,
                        payload,
                    )
                    .await
                    {
                        cancelled = *reader_close_rx.borrow();
                        break;
                    }
                    reader_notify.notify_one();
                }
                Ok(None) | Err(_) => break,
            }
        }
        if cancelled {
            let _ = recv_stream.stop(0u32.into());
        }
        reader_closed.store(true, Ordering::SeqCst);
        let _ = reader_close_tx.send(true);
        reader_notify.notify_one();
        reader_capacity.notify_waiters();
    });

    with_state(|state| {
        state.connections.insert(
            connection_id.clone(),
            ManagedConnection {
                tx,
                send_capacity,
                inbox,
                notify,
                capacity,
                close_tx,
                closed,
            },
        );
        Ok(connection_id)
    })
}

/// Send one framed payload on an open connection.
#[uniffi::export]
fn send(connection_id: String, data: Vec<u8>) -> Result<(), IrohBridgeError> {
    if data.is_empty() || data.len() > MAX_FRAME_BYTES as usize {
        return Err(IrohBridgeError::InvalidFrame);
    }
    let connection = with_state(|state| {
        state
            .connections
            .get(&connection_id)
            .cloned()
            .ok_or(IrohBridgeError::NotConnected)
    })?;
    if connection.closed.load(Ordering::SeqCst) {
        return Err(IrohBridgeError::NotConnected);
    }
    let capacity = connection
        .send_capacity
        .clone()
        .try_acquire_many_owned(data.len() as u32)
        .map_err(|_| err("Iroh send queue is full"))?;
    match connection.tx.try_send(QueuedFrame {
        payload: data,
        _capacity: capacity,
    }) {
        Ok(()) => Ok(()),
        Err(mpsc::error::TrySendError::Full(_)) => Err(err("Iroh send queue is full")),
        Err(mpsc::error::TrySendError::Closed(_)) => Err(IrohBridgeError::NotConnected),
    }
}

/// Returns whether a framed stream is still open in the native runtime.
#[uniffi::export]
fn is_stream_open(connection_id: String) -> bool {
    with_state(|state| {
        Ok(state
            .connections
            .get(&connection_id)
            .map(|connection| !connection.closed.load(Ordering::SeqCst))
            .unwrap_or(false))
    })
    .unwrap_or(false)
}

/// Wait for the next framed payload. Returns null/None on timeout or close.
#[uniffi::export]
fn next_message(
    connection_id: String,
    timeout_ms: u64,
) -> Result<Option<Vec<u8>>, IrohBridgeError> {
    let connection = with_state(|state| {
        state
            .connections
            .get(&connection_id)
            .cloned()
            .ok_or(IrohBridgeError::NotConnected)
    })?;

    let notified = connection.notify.notified();
    if let Ok(mut inbox) = connection.inbox.lock() {
        if let Some(payload) = inbox.frames.pop_front() {
            inbox.bytes = inbox.bytes.saturating_sub(payload.len());
            connection.capacity.notify_one();
            return Ok(Some(payload));
        }
    }
    if connection.closed.load(Ordering::SeqCst) {
        return Ok(None);
    }
    if timeout_ms == 0 {
        return Ok(None);
    }

    let duration = Duration::from_millis(timeout_ms);
    let runtime = with_state(|state| Ok(state.runtime.handle().clone()))?;
    runtime.block_on(async {
        let _ = time::timeout(duration, notified).await;
    });

    if let Ok(mut inbox) = connection.inbox.lock() {
        if let Some(payload) = inbox.frames.pop_front() {
            inbox.bytes = inbox.bytes.saturating_sub(payload.len());
            connection.capacity.notify_one();
            return Ok(Some(payload));
        }
    }
    Ok(None)
}

/// Close a connection by id.
#[uniffi::export]
fn close(connection_id: String) -> Result<(), IrohBridgeError> {
    with_state(|state| {
        if let Some(connection) = state.connections.remove(&connection_id) {
            connection.closed.store(true, Ordering::SeqCst);
            let _ = connection.close_tx.send(true);
            connection.notify.notify_one();
            connection.capacity.notify_waiters();
        }
        Ok(())
    })
}

/// Echo a string — keeps the P1 smoke test API available.
#[uniffi::export]
fn echo_roundtrip(input: String) -> String {
    format!("echo: {}", input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn test_guard() -> std::sync::MutexGuard<'static, ()> {
        TEST_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn test_endpoint_id() -> EndpointId {
        parse_endpoint_id("qv47olqig7hqpqqw73h6rl2vsusqzt4jdivhicnf2s5tssqlkria").unwrap()
    }

    #[test]
    fn test_bridge_version() {
        assert_eq!(bridge_version(), "0.3.0");
    }

    #[test]
    fn test_parse_secret_key() {
        let hex = "11".repeat(32);
        let key = parse_secret_key(&hex).unwrap();
        assert_eq!(key.to_bytes(), [0x11u8; 32]);
        assert!(parse_secret_key("zz").is_err());
        assert!(parse_secret_key(&"g".repeat(64)).is_err());
    }

    #[test]
    fn test_relay_mode_from_urls() {
        assert!(matches!(
            relay_mode_from_urls(None).unwrap(),
            RelayMode::Default
        ));
        assert!(matches!(
            relay_mode_from_urls(Some(Vec::new())).unwrap(),
            RelayMode::Disabled
        ));
        match relay_mode_from_urls(Some(vec![
            "https://relay.example.org".to_string(),
            " https://relay.example.org ".to_string(),
            "http://localhost:3340".to_string(),
        ]))
        .unwrap()
        {
            RelayMode::Custom(map) => assert_eq!(map.len(), 2),
            _ => panic!("expected custom relay map"),
        }
        assert!(relay_mode_from_urls(Some(vec!["".to_string()])).is_err());
        assert!(relay_mode_from_urls(Some(vec!["not a url".to_string()])).is_err());
        assert!(relay_mode_from_urls(Some(vec!["ftp://relay.example.org".to_string()])).is_err());
        let many = (0..=MAX_RELAY_URLS)
            .map(|i| format!("https://relay{i}.example.org"))
            .collect();
        assert!(relay_mode_from_urls(Some(many)).is_err());
    }

    #[test]
    fn test_echo_roundtrip() {
        assert_eq!(echo_roundtrip("hello".to_string()), "echo: hello");
    }

    #[test]
    fn test_lifecycle() {
        let _guard = test_guard();
        stop();
        assert!(!is_running());
        start(None).expect("start should succeed");
        assert!(is_running());
        assert!(!node_id().is_empty());
        stop();
        assert!(!is_running());
        assert_eq!(node_id(), "");
    }

    #[test]
    fn test_invalid_connect_target_fails() {
        let _guard = test_guard();
        stop();
        start(Some(vec!["test-alpn/1".to_string()])).expect("start should succeed");
        let result = connect(
            "not-a-node".to_string(),
            "test-alpn/1".to_string(),
            None,
            None,
        );
        assert!(matches!(result, Err(IrohBridgeError::InvalidNodeId)));
        stop();
    }

    #[test]
    fn test_start_rejects_empty_alpn() {
        let _guard = test_guard();
        stop();
        let result = start(Some(vec!["".to_string()]));
        assert!(matches!(
            result,
            Err(IrohBridgeError::OperationFailed { message }) if message.contains("ALPN")
        ));
        stop();
    }

    #[test]
    fn test_endpoint_addr_requires_addressing_hint() {
        let result = endpoint_addr_from_hint(test_endpoint_id(), None);
        assert!(matches!(
            result,
            Err(IrohBridgeError::OperationFailed { message }) if message.contains("required")
        ));
    }

    #[test]
    fn test_endpoint_addr_rejects_display_only_relay_hint() {
        let result = endpoint_addr_from_hint(
            test_endpoint_id(),
            Some("iroh+relay://qv47olqig7hqpqqw73h6rl2vsusqzt4jdivhicnf2s5tssqlkria"),
        );
        assert!(matches!(
            result,
            Err(IrohBridgeError::OperationFailed { message }) if message.contains("did not include")
        ));
    }

    #[test]
    fn test_endpoint_addr_accepts_json_ticket_with_direct_addresses() {
        let result = endpoint_addr_from_hint(
            test_endpoint_id(),
            Some(
                r#"{"id":"qv47olqig7hqpqqw73h6rl2vsusqzt4jdivhicnf2s5tssqlkria","addrs":["127.0.0.1:38473"]}"#,
            ),
        );
        assert!(result.is_ok());
    }

    #[test]
    fn test_legacy_json_ticket_rejects_mismatched_endpoint_id() {
        let requested_id = test_endpoint_id();
        let other_id =
            parse_endpoint_id("ll4nvgumiggcjdoua2wd644jeo7ppghbtinjka26wjaujoazkngq").unwrap();
        let hint = serde_json::json!({
            "id": other_id.to_z32(),
            "addrs": ["127.0.0.1:38473"],
        })
        .to_string();
        let result = endpoint_addr_from_hint(requested_id, Some(&hint));
        assert!(matches!(
            result,
            Err(IrohBridgeError::InvalidTicket { message }) if message.contains("does not match")
        ));
    }

    #[test]
    fn test_legacy_json_ticket_rejects_any_invalid_address() {
        let hint = serde_json::json!({
            "id": test_endpoint_id().to_z32(),
            "addrs": ["127.0.0.1:38473", "not-a-socket"],
        })
        .to_string();
        let result = endpoint_addr_from_hint(test_endpoint_id(), Some(&hint));
        assert!(matches!(
            result,
            Err(IrohBridgeError::InvalidAddress { message }) if message.contains("socket")
        ));
    }

    #[test]
    fn test_typed_target_accepts_official_endpoint_ticket() {
        let expected = EndpointAddr::from_parts(
            test_endpoint_id(),
            [TransportAddr::Ip("127.0.0.1:38473".parse().unwrap())],
        );
        let ticket = EndpointTicket::new(expected.clone()).to_string();
        let result =
            endpoint_addr_from_typed_target("endpoint-ticket", None, Some(&ticket), None, None)
                .expect("official endpoint ticket");
        assert_eq!(result, expected);
    }

    #[test]
    fn test_typed_target_accepts_explicit_direct_and_relay_addresses() {
        let result = endpoint_addr_from_typed_target(
            "endpoint-address",
            Some(&test_endpoint_id().to_z32()),
            None,
            Some(vec!["127.0.0.1:38473".to_string()]),
            Some("https://relay.example./"),
        )
        .expect("explicit endpoint address");
        assert_eq!(result.id, test_endpoint_id());
        assert_eq!(result.addrs.len(), 2);
    }

    #[test]
    fn test_typed_target_rejects_invalid_or_missing_addresses() {
        let invalid = endpoint_addr_from_typed_target(
            "endpoint-address",
            Some(&test_endpoint_id().to_z32()),
            None,
            Some(vec!["not-a-socket".to_string()]),
            None,
        );
        assert!(matches!(
            invalid,
            Err(IrohBridgeError::InvalidAddress { message }) if message.contains("socket")
        ));

        let missing = endpoint_addr_from_typed_target(
            "endpoint-address",
            Some(&test_endpoint_id().to_z32()),
            None,
            None,
            None,
        );
        assert!(matches!(
            missing,
            Err(IrohBridgeError::InvalidDialTarget { message })
                if message.contains("at least one")
        ));
    }

    #[test]
    fn test_typed_ticket_rejects_ambiguous_address_fields() {
        let expected = EndpointAddr::from_parts(
            test_endpoint_id(),
            [TransportAddr::Ip("127.0.0.1:38473".parse().unwrap())],
        );
        let ticket = EndpointTicket::new(expected).to_string();
        let result = endpoint_addr_from_typed_target(
            "endpoint-ticket",
            Some(&test_endpoint_id().to_z32()),
            Some(&ticket),
            None,
            None,
        );
        assert!(matches!(
            result,
            Err(IrohBridgeError::InvalidDialTarget { message }) if message.contains("only")
        ));
    }

    #[test]
    fn test_send_without_connection_fails() {
        let _guard = test_guard();
        let result = send("missing".to_string(), b"hello".to_vec());
        assert!(matches!(result, Err(IrohBridgeError::NotConnected)));
        assert!(!is_stream_open("missing".to_string()));
    }

    #[test]
    fn test_send_rejects_empty_and_oversized_frames_before_queueing() {
        assert!(matches!(
            send("missing".to_string(), Vec::new()),
            Err(IrohBridgeError::InvalidFrame)
        ));
        assert!(matches!(
            send(
                "missing".to_string(),
                vec![0u8; MAX_FRAME_BYTES as usize + 1],
            ),
            Err(IrohBridgeError::InvalidFrame)
        ));
    }

    #[test]
    fn test_frame_roundtrip_helpers() {
        let rt = RuntimeBuilder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let (mut client, mut server) = tokio::io::duplex(1024);
            write_frame(&mut client, b"{\"kind\":\"ping\"}")
                .await
                .unwrap();
            let frame = read_frame(&mut server).await.unwrap().unwrap();
            assert_eq!(frame, b"{\"kind\":\"ping\"}");
            assert!(matches!(
                write_frame(&mut client, &[]).await,
                Err(IrohBridgeError::InvalidFrame)
            ));
        });
    }

    #[test]
    fn test_reuses_one_quic_session_for_independent_streams() {
        let _guard = test_guard();
        const ALPN: &str = "iroh-rn-test/multiplex/1";
        stop();
        start(Some(vec![ALPN.to_string()])).expect("client endpoint should start");
        let runtime = with_state(|state| Ok(state.runtime.handle().clone())).unwrap();
        let server = runtime
            .block_on(async {
                Endpoint::builder(iroh::endpoint::presets::Minimal)
                    .relay_mode(RelayMode::Disabled)
                    .alpns(vec![ALPN.as_bytes().to_vec()])
                    .bind_addr((std::net::Ipv4Addr::LOCALHOST, 0))
                    .map_err(err)?
                    .bind()
                    .await
                    .map_err(err)
            })
            .expect("server endpoint should start");
        let server_addr = server.addr();
        let hint = serde_json::json!({
            "id": server.id().to_z32(),
            "addrs": server_addr.addrs.iter().map(ToString::to_string).collect::<Vec<_>>(),
        })
        .to_string();
        assert!(
            !server_addr.addrs.is_empty(),
            "server should advertise direct addresses"
        );

        let server_task = runtime.spawn({
            let server = server.clone();
            async move {
                let incoming = server.accept().await.expect("one incoming QUIC session");
                let connection = incoming.await.expect("QUIC handshake");
                for _ in 0..2 {
                    let (mut send, mut recv) = connection.accept_bi().await.expect("stream");
                    let payload = read_frame(&mut recv)
                        .await
                        .expect("frame read")
                        .expect("frame");
                    write_frame(&mut send, &payload).await.expect("frame echo");
                    send.finish().expect("stream finish");
                    send.stopped()
                        .await
                        .expect("peer should acknowledge echoed frame");
                }
            }
        });

        let first = connect(
            server.id().to_z32(),
            ALPN.to_string(),
            Some(hint.clone()),
            Some(5_000),
        )
        .expect("first stream");
        let second = connect(
            server.id().to_z32(),
            ALPN.to_string(),
            Some(hint),
            Some(5_000),
        )
        .expect("second stream");
        send(first.clone(), b"control".to_vec()).expect("first send");
        send(second.clone(), b"transfer".to_vec()).expect("second send");
        assert_eq!(
            next_message(first.clone(), 2_000).expect("first receive"),
            Some(b"control".to_vec())
        );
        assert_eq!(
            next_message(second.clone(), 2_000).expect("second receive"),
            Some(b"transfer".to_vec())
        );

        close(first).unwrap();
        close(second).unwrap();
        runtime.block_on(server_task).expect("server task");
        runtime.block_on(server.close());
        stop();
    }

    #[test]
    fn test_tcp_forwarder_gives_each_connection_its_own_stream() {
        use std::io::{Read, Write};
        let _guard = test_guard();
        const ALPN: &str = "iroh-rn-test/tcp-forward/1";
        const PREAMBLE: &[u8] = b"TEST\x01";
        const BIG: usize = 512 * 1024;
        stop();
        start(Some(vec![ALPN.to_string()])).expect("client endpoint should start");
        let runtime = with_state(|state| Ok(state.runtime.handle().clone())).unwrap();
        let server = runtime
            .block_on(async {
                Endpoint::builder(iroh::endpoint::presets::Minimal)
                    .relay_mode(RelayMode::Disabled)
                    .alpns(vec![ALPN.as_bytes().to_vec()])
                    .bind_addr((std::net::Ipv4Addr::LOCALHOST, 0))
                    .map_err(err)?
                    .bind()
                    .await
                    .map_err(err)
            })
            .expect("server endpoint should start");
        let hint = serde_json::json!({
            "id": server.id().to_z32(),
            "addrs": server.addr().addrs.iter().map(ToString::to_string).collect::<Vec<_>>(),
        })
        .to_string();

        // A tiny HTTP responder per stream: checks the preamble, answers /big or /small.
        let server_task = runtime.spawn({
            let server = server.clone();
            async move {
                let connection = server
                    .accept()
                    .await
                    .expect("session")
                    .await
                    .expect("handshake");
                let mut handlers = Vec::new();
                for _ in 0..2 {
                    let (mut send, mut recv) = connection.accept_bi().await.expect("stream");
                    handlers.push(tokio::spawn(async move {
                        let mut preamble = [0u8; 5];
                        recv.read_exact(&mut preamble).await.expect("preamble");
                        assert_eq!(&preamble, PREAMBLE);
                        let mut request = Vec::new();
                        let mut byte = [0u8; 1];
                        while !request.ends_with(b"\r\n\r\n") {
                            recv.read_exact(&mut byte).await.expect("request");
                            request.push(byte[0]);
                        }
                        let body = if request.starts_with(b"GET /big") {
                            vec![7u8; BIG]
                        } else {
                            b"pong".to_vec()
                        };
                        let head =
                            format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len());
                        send.write_all(head.as_bytes()).await.expect("head");
                        send.write_all(&body).await.expect("body");
                        send.finish().expect("finish");
                        let _ = send.stopped().await;
                    }));
                }
                for handler in handlers {
                    handler.await.expect("handler");
                }
                connection
            }
        });

        let forwarder = start_tcp_forwarder(TcpForwarderOptions {
            node_id: Some(server.id().to_z32()),
            alpn: ALPN.to_string(),
            address_hint: Some(hint),
            target_kind: None,
            endpoint_ticket: None,
            direct_addresses: None,
            relay_url: None,
            listen_port: 0,
            preamble: Some(PREAMBLE.to_vec()),
            timeout_ms: Some(5_000),
        })
        .expect("forwarder");
        assert!(forwarder.port > 0);

        let fetch = |path: &'static str, port: u16| {
            std::thread::spawn(move || {
                let mut tcp = std::net::TcpStream::connect(("127.0.0.1", port)).expect("tcp");
                tcp.write_all(format!("GET {path} HTTP/1.1\r\nHost: x\r\n\r\n").as_bytes())
                    .expect("write");
                let mut response = Vec::new();
                tcp.read_to_end(&mut response).expect("read");
                (response, tcp)
            })
        };
        let big = fetch("/big", forwarder.port);
        let small = fetch("/small", forwarder.port);
        let (small, small_tcp) = small.join().unwrap();
        let (big, big_tcp) = big.join().unwrap();
        assert!(small.ends_with(b"pong"));
        assert!(big.len() > BIG);

        // Keep the client's write halves open after response EOF, as HTTP pools
        // may do. Completion must release the forwarder tasks independently.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while tcp_forwarder_stats(forwarder.id.clone())
            .unwrap()
            .active_connections
            != 0
            && std::time::Instant::now() < deadline
        {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let stats = tcp_forwarder_stats(forwarder.id.clone()).expect("stats");
        assert_eq!(
            stats.active_connections, 0,
            "response EOF must release tasks while client write halves remain open"
        );
        drop((small_tcp, big_tcp));
        assert_eq!(stats.total_connections, 2);
        assert_eq!(stats.failed_streams, 0);
        assert!(stats.bytes_down >= (BIG + 4) as u64);
        assert!(stats.bytes_up > 0);

        stop_tcp_forwarder(forwarder.id.clone());
        assert!(matches!(
            tcp_forwarder_stats(forwarder.id),
            Err(IrohBridgeError::NotConnected)
        ));
        let connection = runtime.block_on(server_task).expect("server task");
        connection.close(0u32.into(), b"done");
        runtime.block_on(server.close());
        stop();
    }

    /// Manual end-to-end check against an external peer (not run in CI):
    /// E2E_NODE_ID, E2E_HINT (JSON address hint), E2E_ALPN, E2E_PREFIX, E2E_PREAMBLE_HEX
    /// cargo test --lib e2e_forward_against_external_peer -- --ignored --nocapture
    #[test]
    #[ignore]
    fn e2e_forward_against_external_peer() {
        use std::io::{Read, Write};
        let _guard = test_guard();
        let var = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is required"));
        let (node_id, hint, alpn, prefix) = (
            var("E2E_NODE_ID"),
            var("E2E_HINT"),
            var("E2E_ALPN"),
            var("E2E_PREFIX"),
        );
        let preamble = std::env::var("E2E_PREAMBLE_HEX")
            .ok()
            .map(|value| hex::decode(value).expect("preamble hex"));
        stop();
        start(Some(vec![alpn.clone()])).expect("start");
        let control = connect(
            node_id.clone(),
            alpn.clone(),
            Some(hint.clone()),
            Some(10_000),
        )
        .expect("control stream");
        send(control.clone(), br#"{"kind":"session.verify"}"#.to_vec()).expect("send control");
        let reply = next_message(control, 5_000)
            .expect("reply")
            .expect("reply frame");
        println!("control reply: {}", String::from_utf8_lossy(&reply));

        let forwarder = start_tcp_forwarder(TcpForwarderOptions {
            node_id: Some(node_id),
            alpn,
            address_hint: Some(hint),
            target_kind: None,
            endpoint_ticket: None,
            direct_addresses: None,
            relay_url: None,
            listen_port: 0,
            preamble,
            timeout_ms: Some(10_000),
        })
        .expect("forwarder");
        let port = forwarder.port;
        let fetch = |path: String| {
            std::thread::spawn(move || {
                let started = std::time::Instant::now();
                let mut tcp = std::net::TcpStream::connect(("127.0.0.1", port)).expect("tcp");
                tcp.write_all(
                    format!("GET {path} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
                        .as_bytes(),
                )
                .expect("write");
                let mut response = Vec::new();
                tcp.read_to_end(&mut response).expect("read");
                let head =
                    String::from_utf8_lossy(&response[..response.len().min(160)]).to_string();
                (path, response.len(), head, started.elapsed())
            })
        };
        let big = fetch(format!("{prefix}/big"));
        let small = fetch(format!("{prefix}/api/ping"));
        let wrong = fetch("/_tape/wrong/api/ping".to_string());
        for handle in [small, big, wrong] {
            let (path, len, head, elapsed) = handle.join().unwrap();
            println!(
                "{path}: {len} bytes in {elapsed:?} | {}",
                head.lines().next().unwrap_or("")
            );
        }
        println!(
            "stats: {:?}",
            tcp_forwarder_stats(forwarder.id.clone()).unwrap()
        );
        stop_tcp_forwarder(forwarder.id);
        stop();
    }

    #[test]
    fn dial_diagnostics_reports_a_stopped_bridge_without_failing() {
        let _guard = test_guard();
        stop();
        let report: serde_json::Value =
            serde_json::from_str(&dial_diagnostics_blocking(None, None)).unwrap();
        assert_eq!(report["running"], false);
    }

    #[test]
    fn dial_diagnostics_describes_the_endpoint_and_rejects_a_bad_relay_url() {
        let _guard = test_guard();
        stop();
        start(None).expect("endpoint should start");
        let report: serde_json::Value = serde_json::from_str(&dial_diagnostics_blocking(
            Some("not a url".into()),
            Some(200),
        ))
        .unwrap();
        assert_eq!(report["running"], true);
        assert!(report["nodeId"].as_str().is_some_and(|id| !id.is_empty()));
        assert!(report["homeRelayConnected"].is_boolean());
        assert_eq!(report["relay"]["error"], "invalid relay URL");
        stop();
    }

    #[test]
    fn external_candidates_require_public_ipv4_and_port() {
        for addr in [
            "127.0.0.1:1234",
            "100.64.1.1:456",
            "10.1.2.3:123",
            "192.0.2.1:80",
            "8.8.8.8:0",
            "[::1]:443",
            "224.1.1.1:44",
        ] {
            assert!(!public_mapping(addr.parse().unwrap()));
        }
        assert!(public_mapping("8.8.8.8:12345".parse().unwrap()));
    }

    #[test]
    fn peer_path_reports_none_without_a_session() {
        let _guard = test_guard();
        stop();
        let stopped: serde_json::Value = serde_json::from_str(&peer_path(
            test_endpoint_id().to_z32(),
            "iroh-rn-test/path/1".into(),
        ))
        .unwrap();
        assert_eq!(stopped["path"], "none");
        assert_eq!(stopped["selected"], serde_json::Value::Null);

        start(Some(vec!["iroh-rn-test/path/1".into()])).expect("endpoint should start");
        let invalid: serde_json::Value = serde_json::from_str(&peer_path(
            "not-a-node-id".into(),
            "iroh-rn-test/path/1".into(),
        ))
        .unwrap();
        assert_eq!(invalid["path"], "none");
        let unknown: serde_json::Value = serde_json::from_str(&peer_path(
            test_endpoint_id().to_z32(),
            "iroh-rn-test/path/1".into(),
        ))
        .unwrap();
        assert_eq!(unknown["path"], "none");
        stop();
    }

    #[test]
    fn peer_path_reports_direct_for_a_loopback_session() {
        let _guard = test_guard();
        const ALPN: &str = "iroh-rn-test/path/direct/1";
        stop();
        start(Some(vec![ALPN.to_string()])).expect("client endpoint should start");
        let runtime = with_state(|state| Ok(state.runtime.handle().clone())).unwrap();
        let server = runtime
            .block_on(async {
                Endpoint::builder(iroh::endpoint::presets::Minimal)
                    .relay_mode(RelayMode::Disabled)
                    .alpns(vec![ALPN.as_bytes().to_vec()])
                    .bind_addr((std::net::Ipv4Addr::LOCALHOST, 0))
                    .map_err(err)?
                    .bind()
                    .await
                    .map_err(err)
            })
            .expect("server endpoint should start");
        let hint = serde_json::json!({
            "id": server.id().to_z32(),
            "addrs": server.addr().addrs.iter().map(ToString::to_string).collect::<Vec<_>>(),
        })
        .to_string();
        let server_task = runtime.spawn({
            let server = server.clone();
            async move {
                let incoming = server.accept().await.expect("one incoming QUIC session");
                let _connection = incoming.await.expect("QUIC handshake");
                tokio::time::sleep(Duration::from_millis(1_500)).await;
            }
        });

        let stream = connect(
            server.id().to_z32(),
            ALPN.to_string(),
            Some(hint),
            Some(5_000),
        )
        .expect("stream");
        let report: serde_json::Value =
            serde_json::from_str(&peer_path(server.id().to_z32(), ALPN.into())).unwrap();
        assert_ne!(
            report["path"], "none",
            "a live session should report its path"
        );
        assert_eq!(report["selected"], "direct");
        assert_eq!(report["selectedSharedV4"], false);
        let observed = "8.8.8.8:54321";
        assert!(runtime.block_on(accept_observed_address(
            server.id().to_z32(),
            ALPN.into(),
            observed.into()
        )));
        assert!(!runtime.block_on(accept_observed_address(
            server.id().to_z32(),
            ALPN.into(),
            "8.8.8.8:4321".into()
        )));
        assert!(!runtime.block_on(accept_observed_address(
            server.id().to_z32(),
            "wrong".into(),
            observed.into()
        )));
        let ep = with_state(|s| Ok(s.endpoint.clone().unwrap())).unwrap();
        assert!(ep.addr().ip_addrs().any(|a| a.to_string() == observed));
        assert!(report["endpointHolepunchAttempts"].is_u64());
        assert!(report["network"]["reportReady"].is_boolean());
        assert!(report["network"]
            .as_object()
            .unwrap()
            .values()
            .all(|v| v.is_boolean() || v.is_null()));
        assert_eq!(report["relayUrl"], serde_json::Value::Null);

        close(stream).unwrap();
        runtime.block_on(server_task).expect("server task");
        runtime.block_on(server.close());
        stop();
    }

    /// Manual: `DIAG_RELAY=https://euc1-1.relay.n0.iroh.link cargo test --lib dial_diagnostics_live -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn dial_diagnostics_live() {
        let _guard = test_guard();
        stop();
        start(None).expect("endpoint should start");
        println!(
            "{}",
            dial_diagnostics_blocking(std::env::var("DIAG_RELAY").ok(), Some(5_000))
        );
        stop();
    }
}

uniffi::setup_scaffolding!();
