use ara1191::grafico::chart_svg;
use ara1191::json::parse_scores;
use ara1191::nucleo::{assess, assessment_json, demo_scores, Assessment, PILLARS};
use ara1191::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn pillar_name(p: &str, lang: &str) -> &'static str {
    match (p, lang) {
        ("communication", "pt") => "Comunicação",
        ("communication", "es") => "Comunicación",
        ("communication", _) => "Communication",
        ("respect", "pt") => "Respeito",
        ("respect", "es") => "Respeto",
        ("respect", _) => "Respect",
        ("boundaries", "pt") => "Limites",
        ("boundaries", "es") => "Límites",
        ("boundaries", _) => "Boundaries",
        ("trust", "pt") => "Confiança",
        ("trust", "es") => "Confianza",
        ("trust", _) => "Trust",
        ("autonomy", "pt") => "Autonomia",
        ("autonomy", "es") => "Autonomía",
        ("autonomy", _) => "Autonomy",
        ("repair", "pt") => "Reparação",
        ("repair", "es") => "Reparación",
        ("repair", _) => "Repair",
        ("maintenance", "pt") => "Manutenção",
        ("maintenance", "es") => "Mantenimiento",
        _ => "Maintenance",
    }
}

fn band_name(b: &str, lang: &str) -> &'static str {
    match (b, lang) {
        ("strong", "pt") => "Base forte",
        ("strong", "es") => "Base fuerte",
        ("strong", _) => "Strong foundation",
        ("growing", "pt") => "Em crescimento",
        ("growing", "es") => "En crecimiento",
        ("growing", _) => "Growing",
        ("attention", "pt") => "Precisa de atenção",
        ("attention", "es") => "Necesita atención",
        ("attention", _) => "Needs attention",
        ("fragile", "pt") => "Frágil — procure apoio",
        ("fragile", "es") => "Frágil — busca apoyo",
        _ => "Fragile — seek support",
    }
}

fn show(a: &Assessment, lang: &str) {
    let (title, mean_w, index_w, strong_w, weak_w, guide_w, disclaimer) = match lang {
        "pt" => (
            "ARA 1191 — Guia de Relações Saudáveis (demo, 2026-12-17)",
            "média",
            "índice",
            "mais forte",
            "mais fraco",
            "orientação",
            "Guia educacional: não substitui terapia/profissional. Em violência/abuso/risco, procure ajuda profissional e serviços locais de emergência.",
        ),
        "es" => (
            "ARA 1191 — Guía de Relaciones Saludables (demo, 2026-12-17)",
            "media",
            "índice",
            "más fuerte",
            "más débil",
            "orientación",
            "Guía educativa: no sustituye la terapia ni a un profesional. Ante violencia/abuso/riesgo, busca ayuda profesional y servicios locales de emergencia.",
        ),
        _ => (
            "ARA 1191 — Healthy Relationships Guide (demo, 2026-12-17)",
            "mean",
            "index",
            "strongest",
            "weakest",
            "guidance",
            "Educational guide: does not replace therapy or a professional. In violence/abuse/risk, seek professional help and local emergency services.",
        ),
    };
    println!("{}", title);
    for p in PILLARS {
        println!("- {:<14} {:.1}/5", pillar_name(p, lang), a.scores.get(p));
    }
    println!(
        "{} {:.2}/5 · {} {:.1}/100 · {} · {} {} · {} {}",
        mean_w,
        a.mean,
        index_w,
        a.index,
        band_name(a.band, lang),
        strong_w,
        pillar_name(a.strongest, lang),
        weak_w,
        pillar_name(a.weakest, lang)
    );
    for (p, steps) in &a.guidance {
        println!("{} {}: {}", guide_w, pillar_name(p, lang), steps.join(", "));
    }
    println!("{}", disclaimer);
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:11910").expect("bind 127.0.0.1:11910");
    println!("ARA 1191 Healthy Relationships Guide at http://127.0.0.1:11910");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(
                &mut stream,
                "200 OK",
                "application/json",
                "{\"ok\":true,\"agente\":\"ara1191\",\"porta\":11910}",
            );
        } else if first.starts_with("GET /api/demo") {
            let a = assess(demo_scores()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &assessment_json(&a));
        } else if first.starts_with("POST /api/assess") || first.starts_with("POST /api/avaliar") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_scores(body).and_then(assess) {
                Ok(a) => respond(&mut stream, "200 OK", "application/json", &assessment_json(&a)),
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", e),
                ),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(
                &mut stream,
                "404 Not Found",
                "application/json",
                "{\"error\":\"not found\"}",
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1191 1.0.0"),
        "demo" => show(&assess(demo_scores()).unwrap(), lang),
        "assess" | "avaliar" | "evaluar" => {
            let path = args.get(1).expect("usage: ara1191 assess exemplo/pilares.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let scores = parse_scores(&raw).expect("parse scores");
            show(&assess(scores).expect("assess"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(demo_scores())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | assess <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
