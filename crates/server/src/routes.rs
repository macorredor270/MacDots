//! The HTTP side. The same routes, bodies and answers as in 1.x.

use std::{
    net::SocketAddr,
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

use axum::{
    Json, Router,
    body::{Body, to_bytes},
    extract::{ConnectInfo, FromRef, FromRequestParts, Path, Query, Request, State},
    http::{HeaderMap, HeaderValue, header, request::Parts},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post, put},
};
use futures_util::{StreamExt, stream};
use macdots_proto::chat_api::{HEALTH, Health};
use serde_json::{Value, json};
use tokio::{
    fs::File,
    io::AsyncWriteExt,
    sync::{Semaphore, mpsc::Receiver},
    time::timeout,
};
use tokio_util::io::ReaderStream;

use crate::{
    accounts::User,
    community::{Community, random, sent},
    files::{Arrived, most},
    journal, limits, messages, pictures,
    refusal::{Answer, Refusal, refuse},
    text::hexadecimal,
};

#[derive(Clone)]
pub struct App {
    pub community: Arc<Mutex<Community>>,
    /// Empty: nobody can moderate from outside.
    pub admin: Arc<str>,
    pub behind_cloudflare: bool,
    /// One at a time: a photo takes up a lot of memory while it is open.
    pub pictures: Arc<Semaphore>,
}

impl App {
    pub fn lock(&self) -> MutexGuard<'_, Community> {
        self.community
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

/// Who is on the other side: address and key.
struct Caller {
    address: String,
    key: String,
}

impl Caller {
    fn read(headers: &HeaderMap, app: &App, socket: Option<SocketAddr>) -> Self {
        let text = |name: &str| headers.get(name).and_then(|value| value.to_str().ok());
        let tunnel = text("CF-Connecting-IP").filter(|_| app.behind_cloudflare);
        let socket = || socket.map_or_else(|| "?".into(), |socket| socket.ip().to_string());
        let key = text("Authorization").unwrap_or_default();
        Self {
            address: tunnel.map_or_else(socket, Into::into),
            key: key.strip_prefix("Bearer ").unwrap_or(key).into(),
        }
    }
}

fn socket(parts: &axum::http::Extensions) -> Option<SocketAddr> {
    parts
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ConnectInfo(socket)| *socket)
}

impl<S: Send + Sync> FromRequestParts<S> for Caller
where
    App: FromRef<S>,
{
    type Rejection = Refusal;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Answer<Self> {
        let app = App::from_ref(state);
        Ok(Self::read(&parts.headers, &app, socket(&parts.extensions)))
    }
}

/// A caller with an account and without a ban.
struct Member {
    user: User,
    address: String,
}

impl<S: Send + Sync> FromRequestParts<S> for Member
where
    App: FromRef<S>,
{
    type Rejection = Refusal;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Answer<Self> {
        let caller = Caller::from_request_parts(parts, state).await?;
        let user = App::from_ref(state)
            .lock()
            .enter(&caller.key, &caller.address)?;
        Ok(Self {
            user,
            address: caller.address,
        })
    }
}

pub fn router(app: App) -> Router {
    Router::new()
        .route(HEALTH, get(async || Json(json!(Health { ok: true }))))
        .route("/estado", get(state))
        .route("/reto", get(challenge))
        .route("/registro", post(register))
        .route("/perfil", put(profile))
        .route("/avatar", put(upload_avatar))
        .route("/avatar/{uid}", get(avatar))
        .route("/eventos", get(events))
        .route("/mensajes", post(message))
        .route("/mensajes/{n}", put(edit))
        .route("/escribiendo", post(typing))
        .route("/archivos", post(upload))
        .route("/archivos/{id}", get(download))
        .route("/miniaturas/{id}", get(thumbnail))
        .route("/denuncias", post(denounce))
        .route("/bloqueos", post(block))
        .route("/admin", post(moderate))
        .route("/fallos", post(failure))
        .route("/compat", post(compatibility).get(models))
        .fallback(async || refuse::<()>(404, "no existe"))
        .layer(middleware::from_fn_with_state(app.clone(), record))
        .with_state(app)
}

/// A line for each request, except the ones that are repeated all the time.
async fn record(State(app): State<App>, request: Request, next: Next) -> Response {
    let start = Instant::now();
    let caller = Caller::read(request.headers(), &app, socket(request.extensions()));
    let (method, path) = (
        request.method().to_string(),
        request.uri().path().to_string(),
    );
    let bytes = length(request.headers());
    let response = next.run(request).await;
    if path == HEALTH || path == "/escribiendo" {
        return response;
    }
    let status = response.status().as_u16();
    let refusal = response.extensions().get::<Refusal>();
    let (uid, origin) = {
        let community = app.lock();
        (
            community.uid(&caller.key).ok(),
            community.origin(&caller.address),
        )
    };
    let level = if status >= 400 { "WARNING" } else { "INFO" };
    let fields = [
        ("metodo", json!(method)),
        ("ruta", json!(path)),
        ("estado", json!(status)),
        ("ms", json!(start.elapsed().as_millis() as u64)),
        ("uid", json!(uid)),
        ("origen", json!(origin[..8])),
        ("bytes", json!(bytes)),
        ("motivo", json!(refusal.map(|refusal| &refusal.reason))),
        (
            "espera",
            json!(refusal.map(|refusal| refusal.wait).filter(|wait| *wait > 0)),
        ),
    ];
    journal::write(level, "http", &fields);
    response
}

fn length(headers: &HeaderMap) -> Option<u64> {
    headers
        .get(header::CONTENT_LENGTH)?
        .to_str()
        .ok()?
        .parse()
        .ok()
}

async fn body(request: Request) -> Answer<Value> {
    let kind = request.headers().get(header::CONTENT_TYPE);
    let kind = kind.and_then(|kind| kind.to_str().ok()).unwrap_or_default();
    let json = kind.split(';').next().unwrap_or_default().trim();
    if json != "application/json"
        || length(request.headers()).is_some_and(|bytes| bytes > limits::JSON as u64)
    {
        return refuse(400, "petición no válida");
    }
    let bytes = timeout(limits::STALLED, to_bytes(request.into_body(), limits::JSON)).await;
    match bytes.map(|bytes| bytes.map(|bytes| serde_json::from_slice(&bytes))) {
        Ok(Ok(Ok(data @ Value::Object(_)))) => Ok(data),
        _ => refuse(400, "JSON no válido"),
    }
}

type Reply = Answer<Json<Value>>;

fn fine() -> Reply {
    Ok(Json(json!({ "ok": true })))
}

async fn state(State(app): State<App>) -> Json<Value> {
    Json(app.lock().public_state())
}

async fn challenge(State(app): State<App>, caller: Caller) -> Reply {
    let mut community = app.lock();
    let origin = community.origin(&caller.address);
    community.throttle(format!("r{origin}"), 10.0, 6.0)?;
    Ok(Json(community.challenge()?))
}

async fn register(State(app): State<App>, caller: Caller, request: Request) -> Reply {
    let data = body(request).await?;
    let me = app.lock().register(&caller.key, &data, &caller.address)?;
    Ok(Json(json!({ "yo": me })))
}

async fn profile(State(app): State<App>, member: Member, request: Request) -> Reply {
    let data = body(request).await?;
    let uid = &member.user.uid;
    let mut community = app.lock();
    community.throttle(format!("p{uid}"), 5.0, 10.0)?;
    Ok(Json(json!({ "yo": community.edit_profile(uid, &data)? })))
}

async fn upload_avatar(State(app): State<App>, member: Member, request: Request) -> Reply {
    let uid = member.user.uid;
    app.lock().throttle(format!("a{uid}"), 3.0, 60.0)?;
    let bytes = to_bytes(request.into_body(), limits::AVATAR as usize);
    let Ok(Ok(bytes)) = timeout(limits::STALLED, bytes).await else {
        return refuse(413, "demasiado grande");
    };
    let picture = {
        // It is only closed when the program ends.
        let _turn = app.pictures.acquire().await;
        tokio::task::spawn_blocking(move || pictures::avatar(&bytes)).await?
    };
    let Some(picture) = picture else {
        return refuse(400, "no es una imagen válida");
    };
    let mut community = app.lock();
    let path = community.dir.join("avatares").join(&uid);
    std::fs::write(path, &picture)?;
    crate::note!("avatar", "uid": uid, "bytes": picture.len());
    Ok(Json(json!({ "yo": community.new_avatar(&uid)? })))
}

async fn avatar(State(app): State<App>, _: Member, Path(uid): Path<String>) -> Answer<Response> {
    if !hexadecimal(&uid, 16) {
        return refuse(404, "no existe");
    }
    let path = app.lock().dir.join("avatares").join(uid);
    png(path, "no existe").await
}

async fn png(path: PathBuf, missing: &str) -> Answer<Response> {
    match tokio::fs::read(path).await {
        Ok(bytes) => Ok(([(header::CONTENT_TYPE, "image/png")], bytes).into_response()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => refuse(404, missing),
        Err(error) => Err(error.into()),
    }
}

async fn message(State(app): State<App>, member: Member, request: Request) -> Reply {
    let data = body(request).await?;
    let message = app.lock().write(&member.user, &data, &member.address)?;
    Ok(Json(json!({ "mensaje": message })))
}

async fn edit(
    State(app): State<App>,
    member: Member,
    Path(number): Path<String>,
    request: Request,
) -> Reply {
    let Ok(number) = number.parse() else {
        return refuse(404, "no existe ese mensaje");
    };
    let data = body(request).await?;
    let message = app.lock().edit(&member.user, number, &data)?;
    Ok(Json(json!({ "mensaje": message })))
}

async fn typing(State(app): State<App>, member: Member, request: Request) -> Reply {
    let data = body(request).await?;
    app.lock().typing(&member.user, &data)?;
    fine()
}

async fn denounce(State(app): State<App>, member: Member, request: Request) -> Reply {
    let data = body(request).await?;
    let mut community = app.lock();
    community.throttle(format!("x{}", member.user.uid), 5.0, 60.0)?;
    community.denounce(&member.user, &data)?;
    fine()
}

async fn block(State(app): State<App>, member: Member, request: Request) -> Reply {
    let data = body(request).await?;
    let uid = &member.user.uid;
    let mut community = app.lock();
    community.throttle(format!("b{uid}"), 10.0, 6.0)?;
    Ok(Json(community.block(uid, &data)?))
}

/// The place of an upload: on any way out it is given back and what is left is removed.
struct Upload {
    app: App,
    uid: String,
    path: PathBuf,
}

impl Upload {
    fn begin(app: &App, uid: &str) -> Answer<Self> {
        let name = format!(".parcial-{}", random(8)?);
        let mut community = app.lock();
        community.begin_upload(uid)?;
        Ok(Self {
            app: app.clone(),
            uid: uid.into(),
            path: community.dir.join("archivos").join(name),
        })
    }
}

impl Drop for Upload {
    fn drop(&mut self) {
        // When it went well it already has another name.
        let _ = std::fs::remove_file(&self.path);
        self.app.lock().end_upload(&self.uid);
    }
}

#[derive(Default)]
struct UploadQuery {
    name: String,
    to: String,
}

impl UploadQuery {
    fn read(pairs: Vec<(String, String)>) -> Self {
        let mut query = Self::default();
        for (key, value) in pairs {
            match key.as_str() {
                "nombre" => query.name = value,
                "para" => query.to = value,
                _ => {}
            }
        }
        query
    }
}

async fn upload(
    State(app): State<App>,
    member: Member,
    Query(pairs): Query<Vec<(String, String)>>,
    request: Request,
) -> Reply {
    let query = UploadQuery::read(pairs);
    let Some(bytes) = length(request.headers()).filter(|bytes| *bytes > 0) else {
        return refuse(411, "falta el tamaño");
    };
    let to = app
        .lock()
        .admit(&member.user, &query.to, bytes, &member.address)?;
    let sealed = match to {
        // In a direct message the name arrives encrypted: here nobody knows what it is.
        Some(_) => match sealed_name(request.headers()) {
            Some(sealed) => sealed,
            None => return refuse(400, "el nombre debe ir cifrado"),
        },
        None => String::new(),
    };
    let upload = Upload::begin(&app, &member.user.uid)?;
    let mut file = File::create(&upload.path).await?;
    receive(request.into_body(), &mut file, most(to.is_some())).await?;
    let id = random(16)?;
    let target = upload.path.with_file_name(&id);
    let small = upload.path.with_file_name(format!("{id}.mini"));
    let image = to.is_none() && {
        let _turn = app.pictures.acquire().await;
        let (path, small) = (upload.path.clone(), small.clone());
        tokio::task::spawn_blocking(move || pictures::rework(&path, &small)).await??
    };
    let bytes = tokio::fs::metadata(&upload.path).await?.len();
    // It is in its place before anyone hears about it.
    tokio::fs::rename(&upload.path, &target).await?;
    let file = Arrived {
        id: &id,
        name: if to.is_some() { "cifrado" } else { &query.name },
        sealed,
        bytes,
        image,
    };
    let message = app
        .lock()
        .keep(&member.user, to.as_deref(), file, &member.address);
    match message {
        Ok(message) => Ok(Json(json!({ "mensaje": message }))),
        Err(refusal) => {
            app.lock().delete_file(&id)?;
            Err(refusal)
        }
    }
}

/// To the disk as it arrives, so that a slow one does not stop anyone.
async fn receive(body: Body, file: &mut File, most: u64) -> Answer<()> {
    let mut stream = body.into_data_stream();
    let mut received = 0;
    loop {
        let chunk = match timeout(limits::STALLED, stream.next()).await {
            Err(_) => return refuse(408, "la subida se ha parado"),
            Ok(Some(Err(_))) => return refuse(400, "la subida se ha cortado"),
            Ok(Some(Ok(chunk))) => chunk,
            Ok(None) => break,
        };
        received += chunk.len() as u64;
        if received > most {
            return refuse(413, "demasiado grande");
        }
        file.write_all(&chunk).await?;
    }
    file.sync_all().await?;
    Ok(())
}

fn sealed_name(headers: &HeaderMap) -> Option<String> {
    let encoded = headers.get("X-Nombre-Cifrado")?.to_str().ok()?;
    let sealed = String::from_utf8(from_base64(encoded)?).ok()?;
    messages::is_sealed(&sealed).then_some(sealed)
}

fn from_base64(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    for group in text.trim_end_matches('=').as_bytes().chunks(4) {
        let mut bits = 0;
        for letter in group {
            let value = match letter {
                b'A'..=b'Z' => letter - b'A',
                b'a'..=b'z' => letter - b'a' + 26,
                b'0'..=b'9' => letter - b'0' + 52,
                b'+' => 62,
                b'/' => 63,
                _ => return None,
            };
            bits = bits << 6 | u32::from(value);
        }
        if group.len() == 1 {
            return None;
        }
        let bits = bits << (6 * (4 - group.len()));
        bytes.extend(&bits.to_be_bytes()[1..group.len()]);
    }
    Some(bytes)
}

/// Always as a download and without a type to guess: nothing opens or runs on its own.
async fn download(
    State(app): State<App>,
    member: Member,
    Path(id): Path<String>,
) -> Answer<Response> {
    let (stored, path) = {
        let community = app.lock();
        let stored = community.file(&member.user.uid, &id)?;
        (stored, community.dir.join("archivos").join(&id))
    };
    let file = File::open(path).await?;
    let bytes = file.metadata().await?.len();
    let name = format!("attachment; filename*=UTF-8''{}", encoded(&stored.name));
    let headers = [
        (
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/octet-stream"),
        ),
        (header::CONTENT_LENGTH, HeaderValue::from(bytes)),
        (
            header::CONTENT_DISPOSITION,
            HeaderValue::from_str(&name).unwrap_or(HeaderValue::from_static("attachment")),
        ),
        (
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ),
    ];
    Ok((headers, Body::from_stream(ReaderStream::new(file))).into_response())
}

fn encoded(text: &str) -> String {
    text.bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b".-_~".contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

async fn thumbnail(
    State(app): State<App>,
    member: Member,
    Path(id): Path<String>,
) -> Answer<Response> {
    let path = {
        let community = app.lock();
        if !community.file(&member.user.uid, &id)?.image {
            return refuse(404, "sin miniatura");
        }
        community.dir.join("archivos").join(format!("{id}.mini"))
    };
    png(path, "sin miniatura").await
}

/// Leaves the list of those who are here when its connection ends.
struct Presence {
    app: App,
    uid: String,
    id: u64,
}

impl Drop for Presence {
    fn drop(&mut self) {
        // The error is already in the journal.
        let _ = self.app.lock().disconnect(&self.uid, self.id);
    }
}

async fn events(State(app): State<App>, member: Member) -> Answer<Response> {
    let uid = member.user.uid.clone();
    let (events, hello, id) = {
        let mut community = app.lock();
        community.throttle(format!("e{uid}"), 10.0, 6.0)?;
        let (id, events) = community.connect(&uid, &member.address)?;
        (events, community.greeting(&member.user), id)
    };
    let presence = Presence { app, uid, id };
    let hello = sent("hola", &hello?);
    let rest = stream::unfold((events, presence), |(mut events, presence)| async {
        let line = next(&mut events).await?;
        Some((line, (events, presence)))
    });
    let all = stream::iter([hello]).chain(rest);
    let headers = [
        (header::CONTENT_TYPE, "text/event-stream"),
        (header::CACHE_CONTROL, "no-store"),
        (header::HeaderName::from_static("x-accel-buffering"), "no"),
    ];
    let all = all.map(Ok::<_, std::convert::Infallible>);
    Ok((headers, Body::from_stream(all)).into_response())
}

async fn next(events: &mut Receiver<Arc<str>>) -> Option<String> {
    match timeout(limits::HEARTBEAT, events.recv()).await {
        Ok(event) => event.map(|event| event.to_string()),
        Err(_) => Some(":\n\n".into()),
    }
}

async fn moderate(State(app): State<App>, caller: Caller, request: Request) -> Reply {
    let allowed = {
        let community = app.lock();
        // Compared as fingerprints, so the time it takes says nothing.
        !app.admin.is_empty()
            && community.fingerprint(&caller.key) == community.fingerprint(&app.admin)
    };
    if !allowed {
        return refuse(401, "sin permiso");
    }
    let order = body(request).await?;
    Ok(Json(app.lock().moderate(&order)?))
}

async fn failure(State(app): State<App>, caller: Caller, request: Request) -> Reply {
    slow_down(&app, "f", &caller, 10.0, 360.0)?;
    let data = body(request).await?;
    let community = app.lock();
    let computer = community.computer(&data, &caller.address);
    Ok(Json(community.failure(&computer, &data)?))
}

async fn compatibility(State(app): State<App>, caller: Caller, request: Request) -> Reply {
    slow_down(&app, "c", &caller, 3.0, 600.0)?;
    let data = body(request).await?;
    let community = app.lock();
    let computer = community.computer(&data, &caller.address);
    Ok(Json(community.compatibility(&computer, &data)?))
}

async fn models(
    State(app): State<App>,
    caller: Caller,
    Query(pairs): Query<Vec<(String, String)>>,
) -> Reply {
    slow_down(&app, "v", &caller, 20.0, 3.0)?;
    let model = pairs.into_iter().find(|(key, _)| key == "modelo");
    let model = model.map_or_else(String::new, |(_, model)| model);
    Ok(Json(json!({ "equipos": app.lock().models(&model)? })))
}

fn slow_down(app: &App, kind: &str, caller: &Caller, burst: f64, pace: f64) -> Answer<()> {
    let mut community = app.lock();
    let origin = community.origin(&caller.address);
    community.throttle(format!("{kind}{origin}"), burst, pace)
}

/// Every hour: what expires, the statistics and the copy of the day.
pub async fn tidy(app: App) {
    loop {
        // The error is already in the journal, and in an hour it is tried again.
        let _ = app.lock().tidy();
        tokio::time::sleep(Duration::from_secs(3600)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::{encoded, from_base64};

    #[test]
    fn reads_base64() {
        let read = |text| from_base64(text).map(|bytes| String::from_utf8(bytes).unwrap());
        assert_eq!(read("Zm9vYg==").as_deref(), Some("foob"));
        assert_eq!(read("Zm9vYmE=").as_deref(), Some("fooba"));
        assert_eq!(read("Zm9v").as_deref(), Some("foo"));
        assert_eq!(read("Zm9v\n"), None);
        assert_eq!(read("Z"), None);
    }

    #[test]
    fn a_name_cannot_add_headers() {
        assert_eq!(encoded("a\"\r\nb ñ"), "a%22%0D%0Ab%20%C3%B1");
    }
}
