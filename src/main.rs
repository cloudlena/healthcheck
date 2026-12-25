use std::env;
use std::error::Error;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::process::ExitCode;

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let port = env::var("PORT").unwrap_or_else(|_| "8080".into());
    let path = env::var("HEALTHCHECK_PATH").unwrap_or_default();
    let path = path.trim_start_matches('/');
    let host = format!("localhost:{port}");

    // Send the request in one write so servers never see a partial one
    let request = format!("GET /{path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
    let mut stream = TcpStream::connect(&host)?;
    stream.write_all(request.as_bytes())?;

    // The status line looks like "HTTP/1.1 200 OK"
    let mut status_line = String::new();
    BufReader::new(stream).read_line(&mut status_line)?;
    let status: u16 = status_line
        .split_whitespace()
        .nth(1)
        .ok_or("invalid HTTP response")?
        .parse()?;

    if (200..400).contains(&status) {
        Ok(ExitCode::SUCCESS)
    } else {
        Ok(ExitCode::FAILURE)
    }
}
