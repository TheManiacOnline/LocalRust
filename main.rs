use std::io::{Write, Read};

fn main() {
        let listener = std::net::TcpListener::bind("127.0.0.1:9089").unwrap();   
    for stream in listener.incoming().flatten() {
        let mut stream = stream;
        let mut buf = [0u8; 4096];
        let n = stream.read(&mut buf).unwrap_or(0);
        let _ = &buf[..n]; 

        let html = std::fs::read_to_string("src/index.html")
            .unwrap_or_else(|_| "<h1>Not Found</h1>".into());
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n{}",
            html.len(), html
        );
        stream.write_all(resp.as_bytes()).unwrap();
    }
}   
