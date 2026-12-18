use std::io::{Read, Write};
use std::net::TcpListener;
use ara1739::{analyze_json, grafico_svg, web::PAGINA, DEMO_JSON, PORT, VERSION};
fn main() {
    let args: Vec<String> = std::env::args().skip(1).filter(|x| !x.starts_with("--lang=")).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    let run = |text: &str| match analyze_json(text) {
        Ok(r) => println!("{}", r.to_json()),
        Err(e) => { eprintln!("error: {e}"); std::process::exit(1); } };
    match cmd {
        "--version" | "version" => println!("ara1739 {VERSION}"),
        "demo" => run(DEMO_JSON),
        "analyze" => { let path = args.get(1).unwrap_or_else(|| { eprintln!("missing file"); std::process::exit(2); });
            run(&std::fs::read_to_string(path).unwrap_or_else(|e| { eprintln!("error: {e}"); std::process::exit(1); })); }
        "grafico" => { let path = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(path, grafico_svg()).expect("write grafico"); println!("wrote {path}"); }
        "serve" => serve(),
        _ => { eprintln!("usage: ara1739 demo|analyze <file.json>|grafico [path]|serve|--version"); std::process::exit(2); }
    }
}
fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1");
    println!("ARA 1739 Table Tennis Lab at http://127.0.0.1:{PORT}/");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream { handle(&mut s); }
    }
}
fn handle(s: &mut std::net::TcpStream) {
    let mut buf = [0u8; 65536];
    let n = s.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..n]).to_string();
    let mut parts = req.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or(""); let body = parts.next().unwrap_or("");
    let line = head.lines().next().unwrap_or("");
    let (code, ctype, payload) = if line.starts_with("GET / ") || line.starts_with("GET / HTTP") {
        (200, "text/html; charset=utf-8", PAGINA.to_string())
    } else if line.contains("/api/health") {
        (200, "application/json", "{\"ok\":true,\"agente\":\"ara1739\",\"porta\":17390}".to_string())
    } else if line.contains("/api/demo") {
        (200, "application/json", analyze_json(DEMO_JSON).map(|r| r.to_json()).unwrap_or_default())
    } else if line.starts_with("POST /api/analyze") {
        match analyze_json(body) { Ok(r) => (200, "application/json", r.to_json()),
            Err(e) => (400, "application/json", format!("{{\"error\":\"{}\"}}", ara1739::json::esc(&e))) }
    } else { (404, "application/json", "{\"error\":\"not found\"}".to_string()) };
    let resp = format!("HTTP/1.1 {code} OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}", payload.len());
    let _ = s.write_all(resp.as_bytes());
}
