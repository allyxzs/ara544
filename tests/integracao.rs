use ara544::grafico::grafico_svg;
use ara544::json::payload;
use ara544::nucleo::{demo_familia, dias_ate_aniversario, parse_familia, resumo, DEMO_REFERENCIA};

#[test]
fn demo_placar_e_tarefas() {
    let r = resumo(&demo_familia(), DEMO_REFERENCIA);
    assert_eq!(r.membros, 4);
    assert_eq!(r.tarefas_total, 10);
    assert_eq!(r.tarefas_feitas, 7);
    assert_eq!(r.pontos_por_membro["Ana"], 8);
    assert_eq!(r.pontos_por_membro["Bruno"], 3);
    assert_eq!(r.pontos_por_membro["Clara"], 3);
    assert_eq!(r.pontos_por_membro["Davi"], 1);
    assert_eq!(r.pontos_abertos, 7);
    assert_eq!(r.desequilibrio, 7);
}

#[test]
fn demo_aniversarios_e_memoria() {
    let r = resumo(&demo_familia(), DEMO_REFERENCIA);
    assert_eq!(r.proximos_aniversarios[0], ("Davi".into(), 3));
    assert_eq!(r.proximos_aniversarios[1], ("Bruno".into(), 10));
    assert_eq!(r.proximos_aniversarios[2], ("Ana".into(), 26));
    assert_eq!(r.memoria_mais_recente.unwrap().data, "2026-12-06");
    assert!(r.alertas.iter().any(|a| a.contains("aniversário de Davi")));
    assert!(r.alertas.iter().any(|a| a.contains("Davi está com menos pontos")));
}

#[test]
fn aniversario_hoje_e_bissexto() {
    assert_eq!(dias_ate_aniversario("12-15", (2026, 12, 15)).unwrap(), 0);
    // 29/02 comemorado em 28/02 em ano não bissexto
    assert_eq!(dias_ate_aniversario("02-29", (2026, 2, 27)).unwrap(), 1);
    assert_eq!(dias_ate_aniversario("02-29", (2028, 2, 27)).unwrap(), 2);
    assert!(dias_ate_aniversario("13-01", (2026, 1, 1)).is_err());
}

#[test]
fn parse_erros_claros() {
    assert!(parse_familia("membro|Ana|99-99").is_err());
    assert!(parse_familia("tarefa|X|Ana|dois|feita").is_err());
    assert!(parse_familia("compromisso|xyz|10:00|X|Ana").is_err());
    assert!(parse_familia("desconhecido|a|b").is_err());
    let fam = parse_familia("# comentário\n\nmembro|Ana|01-10\n").unwrap();
    assert_eq!(fam.membros.len(), 1);
}

#[test]
fn grafico_e_json_deterministicos() {
    assert_eq!(grafico_svg(None), grafico_svg(None));
    assert!(grafico_svg(None).contains("Ana"));
    let p = payload(&demo_familia());
    assert!(p.contains("\"tarefas_feitas\":7"));
    assert!(p.contains("\"Ana\":8"));
}
