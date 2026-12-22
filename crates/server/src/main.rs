//! Community server. The skeleton only answers the health check, on localhost.

mod limits;
mod moderation;
mod reports;
mod routes;
mod store;

use std::{
    env,
    io::{self, BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
};

fn main() -> io::Result<()> {
    if env::args().nth(1).as_deref() == Some("--schema") {
        print!("{}", store::SCHEMA);
        return Ok(());
    }
    let port = env::args().nth(1).unwrap_or_else(|| "8787".into());
    let listener = TcpListener::bind(format!("127.0.0.1:{port}"))?;
    println!("{}", listener.local_addr()?);
    // shortcut: one connection at a time, replace with a real HTTP server in phase 7
    for stream in listener.incoming() {
        if let Err(error) = serve(stream?) {
            eprintln!("{error}");
        }
    }
    Ok(())
}

fn serve(mut stream: TcpStream) -> io::Result<()> {
    stream.set_read_timeout(Some(limits::TIMEOUT))?;
    stream.set_write_timeout(Some(limits::TIMEOUT))?;
    let mut request = BufReader::new((&stream).take(limits::REQUEST_BYTES));
    let mut first = String::new();
    request.read_line(&mut first)?;
    // Closing with unread headers would reset the connection.
    let mut header = String::new();
    while request.read_line(&mut header)? > 2 {
        header.clear();
    }

    let (status, body) = routes::answer(first.trim_end());
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}
