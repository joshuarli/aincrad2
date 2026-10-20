use crate::error::{BridgeCause, GatewayEnvelope, GatewayError};
use crate::routes::{GatewayRoute, RouteError};
use a2_server::bridge::{
    BridgeError, BridgeErrorCategory, BridgeOperation, BridgePayload, BridgeRequest, EventCursor,
};
use async_net::{TcpListener, TcpStream};
use async_signal::{Signal, Signals};
use bytes::Bytes;
use futures_channel::oneshot;
use futures_lite::future;
use futures_lite::StreamExt;
use h12tiny::io::FuturesIo;
use h12tiny::runtime::{AsyncIoTimer, BoxExecutor, FnExecutor};
use h12tiny::server::conn::auto;
use h12tiny::util::{BodyExt, Full};
use hyper::body::{Body, Incoming};
use hyper::service::service_fn;
use http::{Request, Response};
use serde::Deserialize;
use std::convert::Infallible;
use std::error::Error;
use std::future::Future;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::task::Poll;
use std::time::Duration;

type HttpResponse = Response<Full<Bytes>>;
type ConnectionBuilder = auto::Builder<BoxExecutor>;

const CONNECTION_DEADLINE: Duration = Duration::from_secs(10);
const REQUEST_BODY_DEADLINE: Duration = Duration::from_secs(5);
const OVERLOADED_CONNECTION_DEADLINE: Duration = Duration::from_secs(1);
const SHUTDOWN_DRAIN_DEADLINE: Duration = Duration::from_secs(5);
const MAX_HTTP_BUFFER_BYTES: usize = 64 * 1024;
const SHUTDOWN_POLL_INTERVAL: Duration = Duration::from_millis(20);

struct ActiveConnection {
    shutdown: Option<oneshot::Sender<()>>,
    task: smol::Task<()>,
}

enum AcceptEvent {
    Accepted(std::io::Result<(TcpStream, SocketAddr)>),
    Signal(Option<std::io::Result<Signal>>),
}

enum OverloadedConnectionResult {
    Complete(Result<(), Box<dyn Error + Send + Sync>>),
    Deadline,
}

pub async fn serve(socket_path: PathBuf, listen: SocketAddr) -> Result<(), GatewayError> {
    if !listen.ip().is_loopback() {
        return Err(GatewayError::with_detail(
            BridgeErrorCategory::InvalidInput,
            "gateway bind address must be loopback",
        ));
    }

    let listener = TcpListener::bind(listen)
        .await
        .map_err(|error| GatewayError::with_source(BridgeErrorCategory::Internal, error))?;
    let address = listener
        .local_addr()
        .map_err(|error| GatewayError::with_source(BridgeErrorCategory::Internal, error))?;
    let mut signals = shutdown_signals()
        .map_err(|error| GatewayError::with_source(BridgeErrorCategory::Internal, error))?;
    println!("a2-gateway listening on http://{address}");

    let executor = BoxExecutor::new(FnExecutor::new(|future: h12tiny::runtime::BoxSendFuture| {
        smol::spawn(future).detach();
    }));
    let mut builder = auto::Builder::new(executor.clone()).http1_only();
    builder
        .http1()
        .keep_alive(false)
        .max_buf_size(MAX_HTTP_BUFFER_BYTES)
        .timer(AsyncIoTimer);

    let mut connections = Vec::with_capacity(a2_server::bridge::MAX_BRIDGE_REQUESTS);
    let mut overloaded: Option<smol::Task<()>> = None;
    let mut terminal_error = None;

    loop {
        connections.retain(|connection: &ActiveConnection| !connection.task.is_finished());
        if overloaded.as_ref().is_some_and(|task| task.is_finished()) {
            overloaded = None;
        }

        let event = future::or(
            async { AcceptEvent::Signal(signals.next().await) },
            async { AcceptEvent::Accepted(listener.accept().await) },
        )
        .await;

        match event {
            AcceptEvent::Signal(Some(Ok(_))) => break,
            AcceptEvent::Signal(Some(Err(error))) => {
                terminal_error = Some(GatewayError::with_source(
                    BridgeErrorCategory::Internal,
                    error,
                ));
                break;
            }
            AcceptEvent::Signal(None) => {
                terminal_error = Some(GatewayError::with_detail(
                    BridgeErrorCategory::Internal,
                    "shutdown signal stream ended unexpectedly",
                ));
                break;
            }
            AcceptEvent::Accepted(Err(error)) => {
                terminal_error = Some(GatewayError::with_source(
                    BridgeErrorCategory::Internal,
                    error,
                ));
                break;
            }
            AcceptEvent::Accepted(Ok((stream, _))) => {
                if connections.len() >= a2_server::bridge::MAX_BRIDGE_REQUESTS {
                    if overloaded.is_none() {
                        overloaded = Some(spawn_overloaded_connection(
                            stream,
                            builder.clone(),
                        ));
                    }
                    continue;
                }

                let socket_path = socket_path.clone();
                let builder = builder.clone();
                let service = service_for_socket(socket_path.clone());
                let (shutdown_sender, shutdown_receiver) = oneshot::channel();
                let task = smol::spawn(async move {
                    drive_connection(builder, stream, service, shutdown_receiver).await;
                });
                connections.push(ActiveConnection {
                    shutdown: Some(shutdown_sender),
                    task,
                });
            }
        }
    }

    for connection in &mut connections {
        if let Some(shutdown) = connection.shutdown.take() {
            let _ = shutdown.send(());
        }
    }
    drop(overloaded);
    drain_connections(&mut connections).await;

    match terminal_error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

fn shutdown_signals() -> std::io::Result<Signals> {
    #[cfg(unix)]
    {
        Signals::new([Signal::Int, Signal::Term])
    }
    #[cfg(not(unix))]
    {
        Signals::new([Signal::Int])
    }
}

fn service_for_socket(
    socket_path: PathBuf,
) -> impl hyper::service::Service<
    Request<Incoming>,
    Response = HttpResponse,
    Error = Infallible,
    Future: Send + 'static,
>
       + Clone
       + Send
       + 'static {
    service_fn(move |request| {
        let socket_path = socket_path.clone();
        async move {
            Ok::<_, Infallible>(handle_request(request, socket_path).await)
        }
    })
}

async fn drive_connection<S>(
    builder: ConnectionBuilder,
    stream: TcpStream,
    service: S,
    shutdown: oneshot::Receiver<()>,
) where
    S: hyper::service::Service<Request<Incoming>, Response = HttpResponse> + Send + 'static,
    S::Future: Send + 'static,
    S::Error: Into<Box<dyn Error + Send + Sync>> + Send + 'static,
{
    let mut connection = Box::pin(
        builder
            .serve_connection(FuturesIo::new(stream), service)
            .into_owned(),
    );
    let mut shutdown = Box::pin(shutdown);
    let mut deadline = Box::pin(async_io::Timer::after(CONNECTION_DEADLINE));
    let mut shutdown_started = false;

    let result = future::poll_fn(|context| {
        if !shutdown_started && shutdown.as_mut().poll(context).is_ready() {
            shutdown_started = true;
            connection.as_mut().graceful_shutdown();
        }
        if deadline.as_mut().poll(context).is_ready() {
            return Poll::Ready(None);
        }
        match connection.as_mut().poll(context) {
            Poll::Ready(result) => Poll::Ready(Some(result)),
            Poll::Pending => Poll::Pending,
        }
    })
    .await;

    match result {
        Some(Ok(())) | None => {}
        Some(Err(error)) => eprintln!("a2-gateway HTTP connection failed: {error}"),
    }
}

fn spawn_overloaded_connection(
    stream: TcpStream,
    builder: ConnectionBuilder,
) -> smol::Task<()> {
    smol::spawn(async move {
        let service = service_fn(|_request: Request<Incoming>| async {
            let error = GatewayError::new(BridgeErrorCategory::Busy);
            Ok::<_, Infallible>(error_response(None, &error))
        });
        let connection = builder
            .serve_connection(FuturesIo::new(stream), service)
            .into_owned();
        let result = future::or(
            async { OverloadedConnectionResult::Complete(connection.await) },
            async {
                async_io::Timer::after(OVERLOADED_CONNECTION_DEADLINE).await;
                OverloadedConnectionResult::Deadline
            },
        )
        .await;
        if let OverloadedConnectionResult::Complete(Err(error)) = result {
            eprintln!("a2-gateway overload response failed: {error}");
        }
    })
}

async fn drain_connections(connections: &mut Vec<ActiveConnection>) {
    future::or(
        async {
            loop {
                connections.retain(|connection| !connection.task.is_finished());
                if connections.is_empty() {
                    return;
                }
                async_io::Timer::after(SHUTDOWN_POLL_INTERVAL).await;
            }
        },
        async {
            async_io::Timer::after(SHUTDOWN_DRAIN_DEADLINE).await;
        },
    )
    .await;
    connections.clear();
}

async fn handle_request(request: Request<Incoming>, socket_path: PathBuf) -> HttpResponse {
    let method = request.method().as_str();
    let path = request.uri().path();
    let query = request.uri().query();
    if request.headers().get_all("Idempotency-Key").iter().count() > 1 {
        let error = GatewayError::with_detail(
            BridgeErrorCategory::InvalidInput,
            "Idempotency-Key header must appear at most once",
        );
        return error_response(None, &error);
    }
    let idempotency_key = request
        .headers()
        .get("Idempotency-Key")
        .map(|value| value.to_str())
        .transpose();
    let idempotency_key = match idempotency_key {
        Ok(value) => value,
        Err(error) => {
            let error = GatewayError::with_source(BridgeErrorCategory::InvalidInput, error);
            return error_response(None, &error);
        }
    };
    let route = match GatewayRoute::parse(method, path, query, idempotency_key) {
        Ok(route) => route,
        Err(route_error) => return route_error_response(route_error),
    };
    let realm = route.realm().as_str().to_owned();
    let has_request_body = matches!(
        &route,
        GatewayRoute::SubmitCommand { .. } | GatewayRoute::Join { .. }
    );
    let body = if has_request_body {
        match read_body_with_deadline(request.into_body()).await {
            Ok(body) => Some(body),
            Err(error) => return error_response(Some(realm), &error),
        }
    } else {
        if !request.body().is_end_stream() {
            let error = GatewayError::with_detail(
                BridgeErrorCategory::InvalidInput,
                "read routes do not accept a request body",
            );
            return error_response(Some(realm), &error);
        }
        None
    };

    match dispatch(route, body, socket_path).await {
        Ok(payload) => match encode_envelope(GatewayEnvelope::success(realm.clone(), payload)) {
            Ok(response) => response,
            Err(error) => error_response(Some(realm), &error),
        },
        Err(error) => error_response(Some(realm), &error),
    }
}

async fn read_body_with_deadline(body: Incoming) -> Result<Vec<u8>, GatewayError> {
    future::or(
        read_body(body),
        async {
            async_io::Timer::after(REQUEST_BODY_DEADLINE).await;
            Err(GatewayError::with_detail(
                BridgeErrorCategory::InvalidInput,
                "request body did not finish before its deadline",
            ))
        },
    )
    .await
}

async fn read_body(mut body: Incoming) -> Result<Vec<u8>, GatewayError> {
    let mut bytes = Vec::new();
    while let Some(frame) = body.frame().await {
        let frame = frame
            .map_err(|error| GatewayError::with_source(BridgeErrorCategory::InvalidInput, error))?;
        let data = match frame.into_data() {
            Ok(data) => data,
            Err(frame) if frame.is_trailers() => {
                return Err(GatewayError::with_detail(
                    BridgeErrorCategory::InvalidInput,
                    "request body must not contain trailers",
                ));
            }
            Err(_) => {
                return Err(GatewayError::with_detail(
                    BridgeErrorCategory::InvalidInput,
                    "request body contains an unsupported frame",
                ));
            }
        };
        if bytes.len().saturating_add(data.len()) > a2_server::MAX_COMMAND_BYTES {
            return Err(GatewayError::with_detail(
                BridgeErrorCategory::InvalidInput,
                format!(
                    "HTTP request envelope exceeds the {}-byte request limit",
                    a2_server::MAX_COMMAND_BYTES
                ),
            ));
        }
        bytes.extend_from_slice(&data);
    }
    Ok(bytes)
}

async fn dispatch(
    route: GatewayRoute,
    body: Option<Vec<u8>>,
    socket_path: PathBuf,
) -> Result<BridgePayload, GatewayError> {
    let realm = route.realm().as_str().to_owned();
    let profile = route.profile().as_str().to_owned();
    let operation = match route {
        GatewayRoute::Profile { .. } => BridgeOperation::Profile { profile },
        GatewayRoute::Observation { .. } => BridgeOperation::Observe { profile },
        GatewayRoute::Opportunities { .. } => BridgeOperation::Opportunities { profile },
        GatewayRoute::Events { cursor, limit, .. } => BridgeOperation::Events {
            profile,
            cursor: cursor.map(EventCursor),
            limit,
        },
        GatewayRoute::SubmitCommand { request_id, .. } => {
            let bytes = body.ok_or_else(|| {
                GatewayError::with_detail(BridgeErrorCategory::InvalidInput, "command body is required")
            })?;
            let header: GatewayCommandHeader = serde_json::from_slice(&bytes).map_err(|error| {
                GatewayError::with_source(BridgeErrorCategory::InvalidInput, error)
            })?;
            if header.protocol != a2_protocol::PROTOCOL_VERSION {
                return Err(GatewayError::new(BridgeErrorCategory::IncompatibleVersion));
            }
            let _: crate::GatewayCommand = serde_json::from_slice(&bytes).map_err(|error| {
                GatewayError::with_source(BridgeErrorCategory::InvalidInput, error)
            })?;
            let gateway_command: RawGatewayCommand = serde_json::from_slice(&bytes).map_err(|error| {
                GatewayError::with_source(BridgeErrorCategory::InvalidInput, error)
            })?;
            let command = a2_server::bridge::validate_command_json(&gateway_command.command)
                .map_err(map_bridge_error)?;
            let is_turn = matches!(&command.intent, a2_server::Intent::Act { .. });
            let operation = if is_turn {
                BridgeOperation::SubmitTurn {
                    profile,
                    request_id: request_id.as_str().to_owned(),
                    command,
                }
            } else {
                BridgeOperation::SetStandingPlan {
                    profile,
                    request_id: request_id.as_str().to_owned(),
                    command,
                }
            };
            return call_bridge(socket_path, BridgeRequest {
                protocol: a2_server::bridge::BRIDGE_PROTOCOL,
                realm,
                operation,
            })
            .await;
        }
        GatewayRoute::Join { request_id, .. } => {
            let bytes = body.ok_or_else(|| {
                GatewayError::with_detail(BridgeErrorCategory::InvalidInput, "join body is required")
            })?;
            let request: RawGatewayJoin = serde_json::from_slice(&bytes).map_err(|error| {
                GatewayError::with_source(BridgeErrorCategory::InvalidInput, error)
            })?;
            if request.protocol != a2_protocol::PROTOCOL_VERSION {
                return Err(GatewayError::new(BridgeErrorCategory::IncompatibleVersion));
            }
            return call_bridge(
                socket_path,
                BridgeRequest {
                    protocol: a2_server::bridge::BRIDGE_PROTOCOL,
                    realm,
                    operation: BridgeOperation::Join {
                        profile,
                        request_id: request_id.as_str().to_owned(),
                    },
                },
            )
            .await;
        }
        GatewayRoute::Receipt { request_id, .. } => BridgeOperation::GetReceipt {
            profile,
            request_id: request_id.as_str().to_owned(),
        },
    };
    call_bridge(socket_path, BridgeRequest {
        protocol: a2_server::bridge::BRIDGE_PROTOCOL,
        realm,
        operation,
    })
    .await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GatewayCommandHeader {
    protocol: u32,
    #[serde(rename = "command")]
    _command: serde::de::IgnoredAny,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawGatewayCommand {
    #[serde(rename = "protocol")]
    _protocol: u32,
    command: serde_json::Value,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawGatewayJoin {
    protocol: u32,
}

async fn call_bridge(
    socket_path: PathBuf,
    request: BridgeRequest,
) -> Result<BridgePayload, GatewayError> {
    let result = smol::unblock(move || a2_server::bridge::call(&socket_path, &request)).await;
    let response = result.map_err(map_bridge_error)?;
    response.result.map_err(map_bridge_error)
}

fn map_bridge_error(error: BridgeError) -> GatewayError {
    let category = error.category;
    GatewayError::with_source(category, BridgeCause::from(error))
}

fn route_error_response(error: RouteError) -> HttpResponse {
    let error = GatewayError::with_detail(error.category(), error.message());
    error_response(None, &error)
}

fn encode_envelope(envelope: GatewayEnvelope) -> Result<HttpResponse, GatewayError> {
    let body = serde_json::to_vec(&envelope)
        .map_err(|error| GatewayError::with_source(BridgeErrorCategory::Internal, error))?;
    if body.len() > a2_server::bridge::MAX_BRIDGE_FRAME_BYTES {
        return Err(GatewayError::with_detail(
            BridgeErrorCategory::Internal,
            format!(
                "HTTP response envelope exceeds the {}-byte response limit",
                a2_server::bridge::MAX_BRIDGE_FRAME_BYTES
            ),
        ));
    }
    Ok(json_response(200, body))
}

fn error_response(realm: Option<String>, error: &GatewayError) -> HttpResponse {
    if matches!(error.category(), BridgeErrorCategory::Internal | BridgeErrorCategory::UnavailableWriter) {
        eprintln!("a2-gateway: {}", error.diagnostic());
    }
    let envelope = GatewayEnvelope::failure(realm, error);
    match serde_json::to_vec(&envelope) {
        Ok(body) => json_response(error.status_code(), body),
        Err(source) => {
            eprintln!("a2-gateway could not encode an error response: {source}");
            json_response(
                500,
                format!(
                    r#"{{"protocol":{},"result":{{"err":{{"category":"internal","message":"gateway failed to process the request"}}}}}}"#,
                    a2_protocol::PROTOCOL_VERSION
                )
                .into_bytes(),
            )
        }
    }
}

fn json_response(status: u16, body: Vec<u8>) -> HttpResponse {
    Response::builder()
        .status(status)
        .header("content-type", "application/json")
        .header("connection", "close")
        .body(Full::new(Bytes::from(body)))
        .expect("gateway response status and headers are fixed")
}
