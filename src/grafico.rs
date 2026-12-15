//! Gráfico SVG determinístico, gerado pelo próprio código do agente.

use crate::nucleo::{demo_familia, resumo, Familia, DEMO_REFERENCIA};

const CORES: [&str; 6] = ["#d95f4b", "#e9b44c", "#5b8e7d", "#4a6fa5", "#9b5de5", "#ef7aa0"];

pub fn grafico_svg(fam: Option<&Familia>) -> String {
    let demo;
    let fam = match fam {
        Some(f) => f,
        None => {
            demo = demo_familia();
            &demo
        }
    };
    let r = resumo(fam, DEMO_REFERENCIA);
    let maior = r.pontos_por_membro.values().copied().max().unwrap_or(1).max(1);
    let mut linhas = String::new();
    for (i, (nome, pontos)) in r.pontos_por_membro.iter().enumerate() {
        let y = 70 + i * 52;
        let largura = 420 * pontos / maior;
        linhas.push_str(&format!(
            "<text x=\"24\" y=\"{}\" font-size=\"14\" fill=\"#33514a\">{nome}</text>\
             <rect x=\"150\" y=\"{y}\" width=\"{largura}\" height=\"24\" rx=\"12\" fill=\"{}\"/>\
             <text x=\"{}\" y=\"{}\" font-size=\"14\" fill=\"#33514a\">{pontos} pts</text>\n",
            y + 16,
            CORES[i % CORES.len()],
            158 + largura,
            y + 16
        ));
    }
    let altura = 110 + r.pontos_por_membro.len() * 52;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"{altura}\" viewBox=\"0 0 760 {altura}\">\n\
         <rect width=\"760\" height=\"{altura}\" fill=\"#eef4f1\"/>\n\
         <text x=\"24\" y=\"38\" font-size=\"20\" font-family=\"Verdana,sans-serif\" fill=\"#33514a\">\
         ARA 544 Família — pontos das tarefas da casa</text>\n{linhas}\
         <text x=\"24\" y=\"{}\" font-size=\"13\" fill=\"#6b857c\">{} de {} tarefas feitas · \
         {} pontos ainda no quadro</text>\n</svg>\n",
        altura - 16,
        r.tarefas_feitas,
        r.tarefas_total,
        r.pontos_abertos
    )
}
