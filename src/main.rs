use ara1811::grafico::chart_svg;
use ara1811::json::parse_input;
use ara1811::nucleo::{compare, demo_needs, demo_options, summary_json, Summary};
use ara1811::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1811 — Planejador de Traslado do Aeroporto (demo, 2026-12-18)",
        "es" => "ARA 1811 — Planificador de Traslado del Aeropuerto (demo, 2026-12-18)",
        _ => "ARA 1811 — Airport Transfer Planner (demo, 2026-12-18)",
    };
    println!("{}", title);
    for (i, r) in s.ranked.iter().enumerate() {
        println!(
            "- #{} {:<16} {:>4.0} min  cost {:>6.2}  score {:>5.1}  reliability {:.0}/5{}",
            i + 1, r.mode, r.minutes, r.cost, r.score, r.reliability,
            if r.feasible { "".to_string() }
            else { format!("  [not feasible: {}]", r.issues.join(", ")) }
        );
    }
    println!(
        "{}/{} feasible · best {} · cheapest feasible {} · fastest feasible {}{}",
        s.feasible_count, s.ranked.len(),
        s.best.as_deref().unwrap_or("-"),
        s.cheapest_feasible.as_deref().unwrap_or("-"),
        s.fastest_feasible.as_deref().unwrap_or("-"),
        if s.warnings.is_empty() { " · no warnings".to_string() }
        else { format!(" · warnings: {}", s.warnings.join(", ")) }
    );
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:18110").expect("bind 127.0.0.1:18110");
    println!("ARA 1811 Airport Transfer Planner at http://127.0.0.1:18110/ (local only)");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1811\",\"porta\":18110}");
        } else if first.starts_with("GET /api/demo") {
            let (needs, options) = (demo_needs(), demo_options());
            let s = compare(&needs, &options).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&needs, &options, &s));
        } else if first.starts_with("POST /api/compare") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_input(body).and_then(|(n, o)| compare(&n, &o).map(|s| (n, o, s))) {
                Ok((n, o, s)) => respond(&mut stream, "200 OK", "application/json",
                    &summary_json(&n, &o, &s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"ok\":false,\"error\":\"{}\"}}", e.replace('"', "'"))),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json",
                "{\"ok\":false,\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    if !["en", "pt", "es"].contains(&lang) {
        eprintln!("error: --lang must be en, pt or es");
        std::process::exit(1);
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1811 1.0.0"),
        "demo" => {
            let (needs, options) = (demo_needs(), demo_options());
            let s = compare(&needs, &options).unwrap();
            if args.iter().any(|a| a == "--json") {
                println!("{}", summary_json(&needs, &options, &s));
            } else {
                show(&s, lang);
            }
        }
        "compare" | "comparar" => {
            let path = match args.get(1) {
                Some(p) => p,
                None => {
                    eprintln!("usage: ara1811 compare exemplo/traslados.json");
                    std::process::exit(2);
                }
            };
            let raw = std::fs::read_to_string(path).expect("read example");
            match parse_input(&raw).and_then(|(n, o)| compare(&n, &o).map(|s| (n, o, s))) {
                Ok((n, o, s)) => {
                    if args.iter().any(|a| a == "--json") {
                        println!("{}", summary_json(&n, &o, &s));
                    } else {
                        show(&s, lang);
                    }
                }
                Err(e) => {
                    eprintln!("error: {}", e);
                    std::process::exit(1);
                }
            }
        }
        "grafico" => {
            let svg = chart_svg(&compare(&demo_needs(), &demo_options()).unwrap());
            match args.get(1) {
                Some(out) => {
                    std::fs::write(out, svg).expect("write chart");
                    println!("wrote {}", out);
                }
                None => print!("{}", svg),
            }
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | compare <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
