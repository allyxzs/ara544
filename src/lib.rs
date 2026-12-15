//! ARA 544 — Família: agenda, tarefas e memórias no quadro da geladeira,
//! local e privado, só biblioteca padrão do Rust.

pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use nucleo::{demo_familia, parse_familia};

fn responder(stream: &mut TcpStream, codigo: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {codigo}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn atender(mut stream: TcpStream) {
    let mut buf = [0u8; 16384];
    let lidos = stream.read(&mut buf).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buf[..lidos]).into_owned();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let rota: Vec<&str> = cabecalho.split_whitespace().collect();
    let (metodo, caminho) = (rota.first().copied().unwrap_or(""), rota.get(1).copied().unwrap_or(""));
    match (metodo, caminho) {
        ("GET", "/") => responder(&mut stream, "200 OK", "text/html; charset=utf-8", web::PAGINA),
        ("GET", "/api/health") => responder(
            &mut stream, "200 OK", "application/json",
            &format!("{{\"ok\":true,\"agente\":\"ara544\",\"porta\":{}}}", web::PORTA),
        ),
        ("GET", "/api/demo") => responder(
            &mut stream, "200 OK", "application/json; charset=utf-8",
            &json::payload(&demo_familia()),
        ),
        ("POST", "/api/analisar") => match parse_familia(corpo) {
            Ok(fam) => responder(&mut stream, "200 OK", "application/json; charset=utf-8",
                                 &json::payload(&fam)),
            Err(e) => responder(&mut stream, "400 Bad Request", "application/json; charset=utf-8",
                                &format!("{{\"erro\":\"{}\"}}", json::escapar(&e))),
        },
        _ => responder(&mut stream, "404 Not Found", "application/json",
                       "{\"erro\":\"rota não encontrada\"}"),
    }
}

/// Sobe o servidor só em 127.0.0.1 (nunca expõe a família para a rede).
pub fn servir(porta: u16) -> std::io::Result<()> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 544 Família em http://127.0.0.1:{porta}/  (Ctrl+C para parar)");
    for stream in ouvinte.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || atender(s));
        }
    }
    Ok(())
}
