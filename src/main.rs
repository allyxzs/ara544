//! CLI do ARA 544 — Família.

use std::process::ExitCode;

use ara544::grafico::grafico_svg;
use ara544::nucleo::{demo_familia, parse_familia, resumo, Familia, DEMO_REFERENCIA};
use ara544::web::PORTA;

fn imprimir(fam: &Familia) {
    let r = resumo(fam, DEMO_REFERENCIA);
    println!("Família — quadro da geladeira (referência 2026-12-15)");
    println!("  {} membros · tarefas {}/{} feitas · {} pontos ainda no quadro",
             r.membros, r.tarefas_feitas, r.tarefas_total, r.pontos_abertos);
    let placar: Vec<String> = r.pontos_por_membro.iter()
        .map(|(n, p)| format!("{n} {p}")).collect();
    println!("  placar de pontos: {} (desequilíbrio {})", placar.join(" · "), r.desequilibrio);
    let semana: Vec<String> = ["seg", "ter", "qua", "qui", "sex", "sab", "dom"].iter()
        .map(|d| format!("{d} {}", r.compromissos_por_dia[*d])).collect();
    println!("  compromissos na semana: {}", semana.join(" · "));
    for (nome, dias) in &r.proximos_aniversarios {
        println!("  🎂 {nome}: faltam {dias} dias");
    }
    if let Some(m) = &r.memoria_mais_recente {
        println!("  📷 memória mais recente: {} — {}", m.data, m.titulo);
    }
    for alerta in &r.alertas {
        println!("  📌 {alerta}");
    }
}

const AJUDA: &str = "\
ARA 544 Família — agenda, tarefas e memórias da casa, local e privado.

Uso: ara544 <comando>
  demo                 demonstração determinística offline
  analisar <arquivo>   resume um arquivo de família (veja exemplo/)
  grafico [arquivo]    gera o gráfico SVG (padrão: assets/grafico.svg)
  serve [--port N]     interface web em 127.0.0.1:5440
  --version            mostra a versão
  --help               esta ajuda";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        None | Some("demo") => {
            imprimir(&demo_familia());
            ExitCode::SUCCESS
        }
        Some("analisar") => match args.get(1) {
            Some(arquivo) => match std::fs::read_to_string(arquivo)
                .map_err(|e| e.to_string()).and_then(|t| parse_familia(&t)) {
                Ok(fam) => {
                    imprimir(&fam);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("erro: {e}");
                    ExitCode::FAILURE
                }
            },
            None => {
                eprintln!("uso: ara544 analisar <arquivo>");
                ExitCode::FAILURE
            }
        },
        Some("grafico") => {
            let arquivo = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(arquivo, grafico_svg(None)) {
                Ok(()) => {
                    println!("gráfico escrito em {arquivo}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("erro ao escrever {arquivo}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Some("serve") => {
            let porta = if args.get(1).map(|s| s.as_str()) == Some("--port") {
                args.get(2).and_then(|p| p.parse().ok()).unwrap_or(PORTA)
            } else {
                PORTA
            };
            match ara544::servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("erro ao subir o servidor: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Some("--version") => {
            println!("ara544 {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("--help" | "-h") => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        Some(outro) => {
            eprintln!("comando desconhecido: {outro}\n\n{AJUDA}");
            ExitCode::FAILURE
        }
    }
}
