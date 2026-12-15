//! JSON mínimo escrito à mão (sem crates): escape de strings e montagem
//! do payload da API a partir do núcleo.

use crate::nucleo::{resumo, Familia, DEMO_REFERENCIA};

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn q(s: &str) -> String {
    format!("\"{}\"", escapar(s))
}

pub fn payload(fam: &Familia) -> String {
    let r = resumo(fam, DEMO_REFERENCIA);
    let membros: Vec<String> = fam.membros.iter()
        .map(|m| format!("{{\"nome\":{},\"aniversario\":{}}}", q(&m.nome), q(&m.aniversario)))
        .collect();
    let tarefas: Vec<String> = fam.tarefas.iter()
        .map(|t| format!("{{\"titulo\":{},\"responsavel\":{},\"pontos\":{},\"feita\":{}}}",
                         q(&t.titulo), q(&t.responsavel), t.pontos, t.feita))
        .collect();
    let compromissos: Vec<String> = fam.compromissos.iter()
        .map(|c| format!("{{\"dia\":{},\"hora\":{},\"titulo\":{},\"quem\":{}}}",
                         q(&c.dia), q(&c.hora), q(&c.titulo), q(&c.quem)))
        .collect();
    let memorias: Vec<String> = fam.memorias.iter()
        .map(|m| format!("{{\"data\":{},\"titulo\":{}}}", q(&m.data), q(&m.titulo)))
        .collect();
    let pontos: Vec<String> = r.pontos_por_membro.iter()
        .map(|(n, p)| format!("{}:{}", q(n), p)).collect();
    let aniversarios: Vec<String> = r.proximos_aniversarios.iter()
        .map(|(n, d)| format!("{{\"nome\":{},\"dias\":{}}}", q(n), d)).collect();
    let alertas: Vec<String> = r.alertas.iter().map(|a| q(a)).collect();
    format!(
        "{{\"membros\":[{}],\"tarefas\":[{}],\"compromissos\":[{}],\"memorias\":[{}],\
         \"resumo\":{{\"tarefas_total\":{},\"tarefas_feitas\":{},\"pontos_por_membro\":{{{}}},\
         \"pontos_abertos\":{},\"desequilibrio\":{},\"proximos_aniversarios\":[{}],\
         \"alertas\":[{}]}}}}",
        membros.join(","), tarefas.join(","), compromissos.join(","), memorias.join(","),
        r.tarefas_total, r.tarefas_feitas, pontos.join(","), r.pontos_abertos,
        r.desequilibrio, aniversarios.join(","), alertas.join(",")
    )
}
