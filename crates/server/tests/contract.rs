//! What an application notices of the server, from outside and only through HTTP.
//!
//! The same tests pass against the server of 1.x, so the change is not noticed:
//! `CONTRACT_SERVER="python comunidad.py" CONTRACT_DIR=~/MacDots/server cargo test -p macdots-server --test contract`

use std::{
    env, fs,
    io::{BufRead, BufReader, Cursor, Write},
    net::TcpListener,
    path::PathBuf,
    process::{Child, ChildStdout, Command, Stdio},
    sync::atomic::{AtomicU32, Ordering},
    thread,
    time::{Duration, Instant},
};

use image::{DynamicImage, GenericImageView, ImageFormat, Rgb, RgbImage};
use rusqlite::Connection;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const ADMIN: &str = "secreto";
const SEALED: &str =
    "-----BEGIN AGE ENCRYPTED FILE-----\nSECRETO\n-----END AGE ENCRYPTED FILE-----\n";

struct Server {
    process: Child,
    dir: PathBuf,
    port: u16,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.process.kill().unwrap();
        self.process.wait().unwrap();
        fs::remove_dir_all(&self.dir).unwrap();
    }
}

struct Reply {
    code: u16,
    body: Vec<u8>,
    disposition: String,
    kind: String,
}

impl Reply {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body)
            .unwrap_or_else(|_| panic!("{}: {}", self.code, String::from_utf8_lossy(&self.body)))
    }
}

/// Someone with their own address and key.
struct Person {
    key: String,
    address: String,
    uid: String,
}

impl Server {
    fn start() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let id = std::process::id();
        // Below the ports the system hands out: another test or curl could take those meanwhile.
        let (number, port) = loop {
            let number = NEXT.fetch_add(1, Ordering::Relaxed);
            let port = u16::try_from(20_000 + id % 12_000 + number).unwrap();
            if TcpListener::bind(("127.0.0.1", port)).is_ok() {
                break (number, port);
            }
        };
        let dir = env::temp_dir().join(format!("macdots-contract-{id}-{number}"));
        let command = env::var("CONTRACT_SERVER")
            .unwrap_or_else(|_| env!("CARGO_BIN_EXE_macdots-server").into());
        let mut words = command.split_whitespace();
        let mut process = Command::new(words.next().unwrap());
        process
            .args(words)
            .env("DATOS", &dir)
            .env("PUERTO", port.to_string())
            .env("ADMIN_TOKEN", ADMIN)
            .env("TRAS_CLOUDFLARE", "1")
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if let Ok(from) = env::var("CONTRACT_DIR") {
            process.current_dir(from);
        }
        let process = process.spawn().unwrap();
        let server = Self { process, dir, port };
        let start = Instant::now();
        while server.get("/salud").code != 200 {
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "it does not start"
            );
            thread::sleep(Duration::from_millis(50));
        }
        server
    }

    fn curl(&self, method: &str, route: &str, headers: &[String]) -> Command {
        let mut curl = Command::new("curl");
        curl.args(["-sS", "-N", "--max-time", "30", "-X", method]);
        for header in headers {
            curl.args(["-H", header]);
        }
        curl.arg(format!("http://127.0.0.1:{}{route}", self.port));
        curl.stdout(Stdio::piped()).stderr(Stdio::null());
        curl
    }

    fn request(&self, method: &str, route: &str, headers: &[String], body: &[u8]) -> Reply {
        let mut curl = self.curl(method, route, headers);
        curl.args([
            "-w",
            "\n%{http_code}|%header{content-type}|%header{content-disposition}",
        ]);
        if method != "GET" {
            curl.args(["--data-binary", "@-"]);
        }
        let mut child = curl.stdin(Stdio::piped()).spawn().unwrap();
        // A server can refuse without reading everything.
        let _ = child.stdin.take().unwrap().write_all(body);
        let output = child.wait_with_output().unwrap().stdout;
        let end = output.iter().rposition(|byte| *byte == b'\n').unwrap();
        let facts = String::from_utf8_lossy(&output[end + 1..]).into_owned();
        let mut facts = facts.splitn(3, '|').map(String::from);
        Reply {
            code: facts.next().unwrap().parse().unwrap(),
            kind: facts.next().unwrap(),
            disposition: facts.next().unwrap(),
            body: output[..end].into(),
        }
    }

    fn get(&self, route: &str) -> Reply {
        self.request("GET", route, &[], b"")
    }

    fn order(&self, token: &str, order: &Value) -> Reply {
        let headers = [
            format!("Authorization: Bearer {token}"),
            "Content-Type: application/json".into(),
        ];
        self.request("POST", "/admin", &headers, order.to_string().as_bytes())
    }

    fn db(&self) -> Connection {
        let db = Connection::open(self.dir.join("comunidad.db")).unwrap();
        db.busy_timeout(Duration::from_secs(5)).unwrap();
        db
    }

    fn messages(&self) -> i64 {
        let sql = "SELECT COUNT(*) FROM mensajes";
        self.db().query_row(sql, [], |row| row.get(0)).unwrap()
    }

    fn stranger(name: &str) -> Person {
        let hash = Sha256::digest(name);
        Person {
            key: hash.iter().map(|byte| format!("{byte:02x}")).collect(),
            address: format!("10.{}.{}.{}", hash[0], hash[1], hash[2]),
            uid: String::new(),
        }
    }

    fn newcomer(&self, name: &str) -> Person {
        let mut person = Self::stranger(name);
        let challenge = self.ask(&person, "GET", "/reto", &Value::Null).json();
        let data = json!({
            "apodo": name,
            "reto": challenge["reto"],
            "solucion": solve(&challenge),
        });
        let reply = self.ask(&person, "POST", "/registro", &data);
        assert_eq!(reply.code, 200, "{}", reply.json());
        person.uid = reply.json()["yo"]["uid"].as_str().unwrap().into();
        // The same proof does not work twice.
        let other = Self::stranger("other");
        assert_eq!(self.ask(&other, "POST", "/registro", &data).code, 400);
        person
    }

    /// Someone who has already been there for a while.
    fn person(&self, name: &str) -> Person {
        let person = self.newcomer(name);
        let sql = "UPDATE usuarios SET creado=creado-9999 WHERE uid=?";
        self.db().execute(sql, [&person.uid]).unwrap();
        person
    }

    fn ask(&self, who: &Person, method: &str, route: &str, body: &Value) -> Reply {
        let mut headers = who.headers();
        headers.push("Content-Type: application/json".into());
        self.request(method, route, &headers, body.to_string().as_bytes())
    }

    fn say(&self, who: &Person, text: &str) -> Reply {
        self.ask(who, "POST", "/mensajes", &json!({ "texto": text }))
    }

    fn upload(&self, who: &Person, query: &str, sealed: Option<&str>, body: &[u8]) -> Reply {
        let mut headers = who.headers();
        headers.push("Content-Type: application/octet-stream".into());
        headers.extend(sealed.map(|name| format!("X-Nombre-Cifrado: {name}")));
        self.request("POST", &format!("/archivos?{query}"), &headers, body)
    }

    fn listen(&self, who: &Person) -> Events {
        let mut child = self
            .curl("GET", "/eventos", &who.headers())
            .spawn()
            .unwrap();
        let lines = BufReader::new(child.stdout.take().unwrap());
        Events { child, lines }
    }
}

impl Person {
    fn headers(&self) -> Vec<String> {
        vec![
            format!("Authorization: Bearer {}", self.key),
            format!("CF-Connecting-IP: {}", self.address),
        ]
    }
}

struct Events {
    child: Child,
    lines: BufReader<ChildStdout>,
}

impl Events {
    /// The next one of that kind; curl ends by itself if it does not arrive.
    fn next(&mut self, wanted: &str) -> Value {
        let mut name = String::new();
        let mut line = String::new();
        loop {
            line.clear();
            assert!(self.lines.read_line(&mut line).unwrap() > 0, "no {wanted}");
            if let Some(event) = line.strip_prefix("event: ") {
                name = event.trim().into();
            } else if let Some(data) = line.strip_prefix("data: ")
                && name == wanted
            {
                return serde_json::from_str(data).unwrap();
            }
        }
    }
}

impl Drop for Events {
    fn drop(&mut self) {
        self.child.kill().unwrap();
        self.child.wait().unwrap();
    }
}

fn solve(challenge: &Value) -> String {
    let (text, bits) = (
        challenge["reto"].as_str().unwrap(),
        challenge["bits"].as_u64().unwrap(),
    );
    (0_u64..)
        .find(|number| {
            let hash = Sha256::digest(format!("{text}:{number}"));
            u64::from_be_bytes(hash[..8].try_into().unwrap()).leading_zeros() as u64 >= bits
        })
        .unwrap()
        .to_string()
}

fn base64(text: &str) -> String {
    const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    text.as_bytes()
        .chunks(3)
        .map(|group| {
            let mut bytes = [0; 4];
            bytes[1..=group.len()].copy_from_slice(group);
            let bits = u32::from_be_bytes(bytes);
            let letters = (0..4).map(|i| {
                if i > group.len() {
                    '='
                } else {
                    LETTERS[(bits >> (18 - 6 * i) & 63) as usize].into()
                }
            });
            letters.collect::<String>()
        })
        .collect()
}

fn picture(format: ImageFormat, width: u32, height: u32) -> Vec<u8> {
    let picture = DynamicImage::from(RgbImage::from_pixel(width, height, Rgb([200, 20, 20])));
    let mut bytes = Cursor::new(Vec::new());
    picture.write_to(&mut bytes, format).unwrap();
    bytes.into_inner()
}

#[test]
fn accounts() {
    let server = Server::start();
    let nobody = Server::stranger("nobody");
    assert_eq!(server.say(&nobody, "x").code, 401);
    let bad = json!({ "apodo": "x", "reto": "1.a.b", "solucion": "1" });
    assert_eq!(server.ask(&nobody, "POST", "/registro", &bad).code, 400);
    let bad = json!({ "publica": "not a key" });
    assert_eq!(server.ask(&nobody, "POST", "/registro", &bad).code, 400);
    assert_eq!(server.say(&nobody, "x").json()["error"], "sin registrar");

    let ana = server.person("ana");
    let profile = json!({ "apodo": "  A\u{202e}na\n b  ", "frase": "x".repeat(200) });
    let me = server.ask(&ana, "PUT", "/perfil", &profile).json()["yo"].clone();
    assert_eq!(me["apodo"], "Ana b");
    assert_eq!(me["frase"], "x".repeat(80));
    assert_eq!(me["marca"], ana.uid[..4]);

    let headers = ana.headers();
    let avatar = |body: &[u8]| server.request("PUT", "/avatar", &headers, body);
    assert_eq!(avatar(b"rubbish").code, 400);
    let me = avatar(&picture(ImageFormat::Png, 500, 200)).json();
    assert_eq!(me["yo"]["avatar"], 1);
    let route = format!("/avatar/{}", ana.uid);
    let bytes = server.request("GET", &route, &headers, b"").body;
    let avatar = image::load_from_memory(&bytes).unwrap();
    assert_eq!(avatar.dimensions(), (256, 256));

    // Only JSON, and only an object.
    let plain = server.request("POST", "/mensajes", &headers, br#"{"texto":"x"}"#);
    assert_eq!(plain.code, 400);
    let list = server.ask(&ana, "POST", "/mensajes", &json!(["x"]));
    assert_eq!(list.code, 400);
}

#[test]
fn a_new_account_waits() {
    let server = Server::start();
    let (ana, beto) = (server.newcomer("ana"), server.person("beto"));
    assert_eq!(server.say(&ana, "hello").code, 200);
    let reply = server.upload(&ana, "nombre=a&para=", None, b"x");
    assert_eq!(reply.code, 403);
    assert!(reply.json()["espera"].as_u64().unwrap() > 50);
    let direct = json!({ "para": beto.uid, "cifrado": SEALED });
    assert_eq!(server.ask(&ana, "POST", "/mensajes", &direct).code, 403);
}

#[test]
fn the_general_channel() {
    let server = Server::start();
    let (ana, beto) = (server.person("ana"), server.person("beto"));
    let mut events = server.listen(&beto);
    let hello = events.next("hola");
    assert_eq!(hello["yo"]["uid"], *beto.uid);
    assert_eq!(hello["espera"], 0);

    let message = server.say(&ana, "  hello world \n ").json()["mensaje"].clone();
    assert_eq!(message["texto"], "hello world");
    assert_eq!(events.next("mensaje")["mensaje"], message);
    assert_eq!(server.say(&ana, "hello world").code, 429);
    assert_eq!(server.say(&ana, "   ").code, 400);

    let route = format!("/mensajes/{}", message["n"]);
    let edit = |who: &Person, text: &str| server.ask(who, "PUT", &route, &json!({ "texto": text }));
    assert_eq!(edit(&ana, "hello world  ").json()["mensaje"]["editado"], 0);
    assert_eq!(edit(&beto, "mine").code, 404);
    assert_eq!(edit(&ana, " ").code, 400);
    assert_eq!(edit(&ana, "bye").json()["mensaje"]["texto"], "bye");
    let edited = events.next("editado");
    assert_eq!(edited["mensaje"]["texto"], "bye");
    assert_ne!(edited["mensaje"]["editado"], 0);
    let wrong = server.ask(&ana, "PUT", "/mensajes/abc", &json!({ "texto": "x" }));
    assert_eq!(wrong.code, 404);
    let sql = "UPDATE mensajes SET t=t-7300";
    server.db().execute(sql, []).unwrap();
    assert_eq!(edit(&ana, "late").code, 403);

    assert_eq!(
        server.ask(&ana, "POST", "/escribiendo", &json!({})).code,
        200
    );
    let typing = json!({ "uid": ana.uid, "para": null });
    assert_eq!(events.next("escribiendo"), typing);

    let codes: Vec<_> = (0..12)
        .map(|n| server.say(&ana, &format!("m{n}")))
        .collect();
    assert_eq!(codes[0].code, 200);
    let slow = codes.iter().find(|reply| reply.code == 429).unwrap();
    assert!(slow.json()["espera"].as_u64().unwrap() >= 1);
}

#[test]
fn direct_messages_are_only_for_two() {
    let server = Server::start();
    let (ana, beto) = (server.person("ana"), server.person("beto"));
    let carla = server.person("carla");
    let direct = |data: Value| server.ask(&ana, "POST", "/mensajes", &data);
    assert_eq!(
        direct(json!({ "para": beto.uid, "texto": "clear" })).code,
        400
    );
    let unknown = json!({ "para": "0".repeat(16), "cifrado": SEALED });
    assert_eq!(direct(unknown).code, 404);
    let reply = direct(json!({ "para": beto.uid, "cifrado": SEALED }));
    assert_eq!(reply.json()["mensaje"]["texto"], "");
    let seen = |who: &Person| server.listen(who).next("hola")["mensajes"].clone();
    assert_eq!(seen(&beto)[0]["cifrado"], SEALED);
    assert_eq!(seen(&carla), json!([]));

    let query = format!("nombre=secret.pdf&para={}", beto.uid);
    assert_eq!(server.upload(&ana, &query, None, b"x").code, 400);
    let name = base64(SEALED);
    let reply = server.upload(&ana, &query, Some(&name), b"sealed");
    assert_eq!(reply.code, 200);
    assert!(!reply.json().to_string().contains("secret.pdf"));
    let file = &reply.json()["mensaje"]["archivo"];
    let route = format!("/archivos/{}", file["id"].as_str().unwrap());
    assert_eq!(server.ask(&carla, "GET", &route, &Value::Null).code, 404);
    assert_eq!(
        server.ask(&beto, "GET", &route, &Value::Null).body,
        b"sealed"
    );

    let block = json!({ "uid": ana.uid, "bloquear": true });
    assert_eq!(server.ask(&beto, "POST", "/bloqueos", &block).code, 200);
    assert_eq!(
        direct(json!({ "para": beto.uid, "cifrado": SEALED })).code,
        403
    );
    server.say(&ana, "in general");
    assert_eq!(seen(&beto), json!([]));

    // Neither the content nor the address stay in the journal.
    let journal = fs::read_to_string(server.dir.join("comunidad.log")).unwrap();
    assert!(journal.contains("directo n="), "{journal}");
    assert!(journal.contains("in general"));
    assert!(!journal.contains("SECRETO"));
    assert!(!journal.contains(&ana.address));
}

#[test]
fn files() {
    let server = Server::start();
    let ana = server.person("ana");
    let name = "nombre=..%2F..%2Fetc%2Fpasswd&para=";
    let reply = server.upload(&ana, name, None, b"#!/bin/sh\n");
    let file = reply.json()["mensaje"]["archivo"].clone();
    assert_eq!(file["nombre"], "passwd");
    let get = |kind: &str, file: &Value| {
        let route = format!("/{kind}/{}", file["id"].as_str().unwrap());
        server.ask(&ana, "GET", &route, &Value::Null)
    };
    let got = get("archivos", &file);
    assert_eq!(got.body, b"#!/bin/sh\n");
    assert!(got.disposition.starts_with("attachment"));
    assert_eq!(got.kind, "application/octet-stream");
    assert_eq!(get("miniaturas", &file).code, 404);
    let empty = server.upload(&ana, "nombre=a&para=", None, b"");
    assert!([400, 411].contains(&empty.code), "{}", empty.code);

    // A photo with a comment inside: it goes out without it.
    let mut photo = picture(ImageFormat::Jpeg, 900, 600);
    let comment = b"\xff\xfe\x00\x0fCamaraSecreta";
    photo.splice(2..2, comment.iter().copied());
    let reply = server.upload(&ana, "nombre=f.jpg&para=", None, &photo);
    let file = reply.json()["mensaje"]["archivo"].clone();
    assert!(file["imagen"] == true || file["imagen"] == 1, "{file}");
    let clean = get("archivos", &file).body;
    assert_eq!(
        image::load_from_memory(&clean).unwrap().dimensions(),
        (900, 600)
    );
    assert!(!clean.windows(13).any(|part| part == b"CamaraSecreta"));
    let small = image::load_from_memory(&get("miniaturas", &file).body).unwrap();
    assert!(small.width().max(small.height()) <= 360);

    let large = vec![b'x'; 91 * 1024 * 1024];
    assert_eq!(
        server.upload(&ana, "nombre=a&para=", None, &large).code,
        413
    );
    let fits = &large[..80 * 1024 * 1024];
    assert_eq!(server.upload(&ana, "nombre=a&para=", None, fits).code, 200);
    let left = fs::read_dir(server.dir.join("archivos")).unwrap().count();
    assert_eq!(left, 4, "the files, a thumbnail and nothing half done");
}

#[test]
fn moderation() {
    let server = Server::start();
    let people = ["ana", "beto", "carla", "dani"].map(|name| server.person(name));
    let [ana, others @ ..] = &people;
    let spam = server.say(ana, "spam").json()["mensaje"]["n"].clone();
    for (person, left) in others.iter().zip([1, 1, 0]) {
        let reply = server.ask(person, "POST", "/denuncias", &json!({ "n": spam }));
        assert_eq!(reply.code, 200);
        assert_eq!(server.messages(), left);
    }

    let troll = server.say(ana, "troll").json()["mensaje"]["n"].clone();
    let list = server.order(ADMIN, &json!({ "accion": "listar" })).json();
    assert_eq!(list["mensajes"][0]["apodo"], "ana");
    let ban = json!({ "accion": "vetar", "n": troll });
    assert_eq!(server.order("bad", &ban).code, 401);
    assert_eq!(server.order(ADMIN, &ban).code, 200);
    assert_eq!(server.messages(), 0);
    assert_eq!(server.say(ana, "again").code, 403);
    assert_ne!(server.order(ADMIN, &json!({ "accion": "?" })).code, 200);

    let notice = json!({ "accion": "aviso", "texto": "Back\nat 18:00" });
    assert_eq!(server.order("bad", &notice).code, 401);
    assert_eq!(
        server.order(ADMIN, &notice).json()["aviso"],
        "Back at 18:00"
    );
    let state = server.get("/estado").json();
    assert_eq!(state["aviso"], "Back at 18:00");
    assert_eq!(state["cliente_minimo"], "1.0");
    server.order(ADMIN, &json!({ "accion": "aviso" }));
    assert_eq!(server.get("/estado").json()["aviso"], "");
}

#[test]
fn reports() {
    let server = Server::start();
    let send = |computer: &str, route: &str, data: Value| {
        let mut data = data;
        data["equipo"] = Value::from(computer.repeat(64));
        server.ask(&Server::stranger(computer), "POST", route, &data)
    };
    let failure = |computer: &str| {
        let data = json!({
            "origen": "shell", "version": "1.2", "mensaje": "it fails in /home/pepe/x 7",
            "pila": "f@/home/pepe/a.js:12:3\ng@b:4", "sistema": { "distro": "arch" },
        });
        send(computer, "/fallos", data)
    };
    assert_eq!(
        send("a", "/fallos", json!({ "origen": "?", "mensaje": "x" })).code,
        400
    );
    assert_eq!(failure("a").json()["firma"], failure("b").json()["firma"]);
    let pending = server
        .order(ADMIN, &json!({ "accion": "pendientes" }))
        .json();
    let new = &pending["nuevos"][0];
    assert_eq!(new["titulo"], "[fallo automático] shell: it fails in ~/x 7");
    let body = new["cuerpo"].as_str().unwrap();
    assert!(body.contains("- **Veces:** 2 en 2 equipos"), "{body}");
    assert!(body.contains("- **Distro:** arch"), "{body}");
    assert!(!body.contains("pepe"), "{body}");
    let url = "https://github.com/x/y/issues/1";
    let issue = json!({ "accion": "issue", "n": new["firma"], "texto": url });
    assert_eq!(server.order(ADMIN, &issue).code, 200);
    let failures = server.order(ADMIN, &json!({ "accion": "fallos" })).json();
    assert_eq!(failures["fallos"][0]["issue"], url);

    for (computer, version, result) in [("a", "1.0.9", "ok"), ("b", "1.0.10", "fallos")] {
        let data = json!({
            "resultado": result, "version": version, "modelo": "Laptop X", "gpu": "G",
            "distro": "arch", "fases": if result == "ok" { json!([]) } else { json!(["shell"]) },
        });
        assert_eq!(send(computer, "/compat", data).code, 200);
    }
    let models = server.get("/compat?modelo=Laptop%20X").json();
    let model = &models["equipos"][0];
    assert_eq!(model["instalaciones"], 2);
    assert_eq!(model["sin_fallos"], 1);
    assert_eq!(model["ultima_version"], "1.0.10");
    assert_eq!(model["fases_con_fallos"], json!(["shell"]));
    let summary = server.order(ADMIN, &json!({ "accion": "resumen" })).json();
    assert_eq!(summary["version_actual"], "1.0.10");
    assert_eq!(summary["equipos_total"], 2);
}
