//! Núcleo do ARA 544 — Família.
//!
//! Agenda da casa, tarefas com pontos por pessoa, aniversários e memórias,
//! tudo local e determinístico. Formato de arquivo simples, uma linha por
//! registro, campos separados por `|`:
//!
//! ```text
//! membro|Ana|01-10
//! tarefa|Lavar a louça|Ana|2|feita
//! compromisso|seg|19:00|Jantar em família|todos
//! memoria|2026-11-02|Piquenique no parque
//! ```

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Membro {
    pub nome: String,
    /// Aniversário no formato MM-DD.
    pub aniversario: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tarefa {
    pub titulo: String,
    pub responsavel: String,
    pub pontos: u32,
    pub feita: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Compromisso {
    pub dia: String, // seg ter qua qui sex sab dom
    pub hora: String,
    pub titulo: String,
    pub quem: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Memoria {
    pub data: String, // AAAA-MM-DD
    pub titulo: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Familia {
    pub membros: Vec<Membro>,
    pub tarefas: Vec<Tarefa>,
    pub compromissos: Vec<Compromisso>,
    pub memorias: Vec<Memoria>,
}

pub const DIAS: [&str; 7] = ["seg", "ter", "qua", "qui", "sex", "sab", "dom"];

/// Dias desde 1970-01-01 (algoritmo civil de Howard Hinnant).
pub fn dias_civil(ano: i64, mes: u32, dia: u32) -> i64 {
    let a = if mes <= 2 { ano - 1 } else { ano };
    let era = if a >= 0 { a } else { a - 399 } / 400;
    let yoe = a - era * 400;
    let mp = ((mes + 9) % 12) as i64;
    let doy = (153 * mp + 2) / 5 + dia as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn bissexto(ano: i64) -> bool {
    (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0
}

/// Dias até o próximo aniversário (MM-DD) a partir da referência (ano, mês, dia).
/// 29/02 em ano não bissexto é comemorado em 28/02.
pub fn dias_ate_aniversario(mmdd: &str, referencia: (i64, u32, u32)) -> Result<i64, String> {
    let (mes, dia) = parse_mmdd(mmdd)?;
    let (ano, rm, rd) = referencia;
    let hoje = dias_civil(ano, rm, rd);
    for a in [ano, ano + 1] {
        let d = if mes == 2 && dia == 29 && !bissexto(a) { 28 } else { dia };
        let quando = dias_civil(a, mes, d);
        if quando >= hoje {
            return Ok(quando - hoje);
        }
    }
    unreachable!()
}

fn parse_mmdd(s: &str) -> Result<(u32, u32), String> {
    let mut partes = s.split('-');
    let mes: u32 = partes.next().and_then(|p| p.parse().ok())
        .ok_or_else(|| format!("aniversário inválido: {s}"))?;
    let dia: u32 = partes.next().and_then(|p| p.parse().ok())
        .ok_or_else(|| format!("aniversário inválido: {s}"))?;
    let max = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if !(1..=12).contains(&mes) || dia == 0 || dia > max[(mes - 1) as usize] {
        return Err(format!("aniversário inválido: {s}"));
    }
    Ok((mes, dia))
}

pub fn parse_familia(texto: &str) -> Result<Familia, String> {
    let mut fam = Familia::default();
    for (i, linha) in texto.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let c: Vec<&str> = linha.split('|').map(|p| p.trim()).collect();
        let erro = |m: &str| format!("linha {}: {}", i + 1, m);
        match c[0] {
            "membro" if c.len() == 3 => {
                parse_mmdd(c[2]).map_err(|e| erro(&e))?;
                fam.membros.push(Membro { nome: c[1].into(), aniversario: c[2].into() });
            }
            "tarefa" if c.len() == 5 => {
                let pontos: u32 = c[3].parse().map_err(|_| erro("pontos devem ser número"))?;
                let feita = match c[4] {
                    "feita" => true,
                    "aberta" => false,
                    outro => return Err(erro(&format!("estado inválido: {outro} (feita/aberta)"))),
                };
                fam.tarefas.push(Tarefa {
                    titulo: c[1].into(), responsavel: c[2].into(), pontos, feita,
                });
            }
            "compromisso" if c.len() == 5 => {
                if !DIAS.contains(&c[1]) {
                    return Err(erro(&format!("dia inválido: {} (seg..dom)", c[1])));
                }
                fam.compromissos.push(Compromisso {
                    dia: c[1].into(), hora: c[2].into(), titulo: c[3].into(), quem: c[4].into(),
                });
            }
            "memoria" if c.len() == 3 => {
                if c[1].len() != 10 {
                    return Err(erro("data da memória deve ser AAAA-MM-DD"));
                }
                fam.memorias.push(Memoria { data: c[1].into(), titulo: c[2].into() });
            }
            outro => return Err(erro(&format!("registro desconhecido ou incompleto: {outro}"))),
        }
    }
    Ok(fam)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resumo {
    pub membros: usize,
    pub tarefas_total: usize,
    pub tarefas_feitas: usize,
    pub pontos_por_membro: BTreeMap<String, u32>,
    pub pontos_abertos: u32,
    /// Diferença entre quem mais e quem menos pontuou (equilíbrio da casa).
    pub desequilibrio: u32,
    pub compromissos_por_dia: BTreeMap<String, usize>,
    /// (nome, dias) ordenado do mais próximo ao mais distante.
    pub proximos_aniversarios: Vec<(String, i64)>,
    pub memoria_mais_recente: Option<Memoria>,
    pub alertas: Vec<String>,
}

pub fn resumo(fam: &Familia, referencia: (i64, u32, u32)) -> Resumo {
    let mut pontos: BTreeMap<String, u32> =
        fam.membros.iter().map(|m| (m.nome.clone(), 0)).collect();
    let mut pontos_abertos = 0;
    for t in &fam.tarefas {
        if t.feita {
            *pontos.entry(t.responsavel.clone()).or_insert(0) += t.pontos;
        } else {
            pontos_abertos += t.pontos;
        }
    }
    let desequilibrio = match (pontos.values().max(), pontos.values().min()) {
        (Some(maior), Some(menor)) => maior - menor,
        _ => 0,
    };
    let mut por_dia: BTreeMap<String, usize> = DIAS.iter().map(|d| (d.to_string(), 0)).collect();
    for c in &fam.compromissos {
        *por_dia.get_mut(&c.dia).unwrap() += 1;
    }
    let mut aniversarios: Vec<(String, i64)> = fam.membros.iter()
        .filter_map(|m| dias_ate_aniversario(&m.aniversario, referencia)
            .ok().map(|d| (m.nome.clone(), d)))
        .collect();
    aniversarios.sort_by_key(|(_, d)| *d);
    let memoria_mais_recente = fam.memorias.iter().max_by(|a, b| a.data.cmp(&b.data)).cloned();

    let mut alertas = Vec::new();
    for (nome, dias) in &aniversarios {
        if *dias <= 14 {
            alertas.push(format!("aniversário de {nome} em {dias} dia(s) — já pensou no bolo?"));
        }
    }
    let abertas: Vec<&Tarefa> = fam.tarefas.iter().filter(|t| !t.feita).collect();
    if !abertas.is_empty() {
        alertas.push(format!("{} tarefa(s) aberta(s) no quadro ({pontos_abertos} pontos)",
                             abertas.len()));
    }
    if desequilibrio >= 6 {
        if let Some((nome, _)) = pontos.iter().min_by_key(|(_, p)| *p) {
            alertas.push(format!("{nome} está com menos pontos — que tal uma tarefa leve?"));
        }
    }
    Resumo {
        membros: fam.membros.len(),
        tarefas_total: fam.tarefas.len(),
        tarefas_feitas: fam.tarefas.iter().filter(|t| t.feita).count(),
        pontos_por_membro: pontos,
        pontos_abertos,
        desequilibrio,
        compromissos_por_dia: por_dia,
        proximos_aniversarios: aniversarios,
        memoria_mais_recente,
        alertas,
    }
}

/// Família fixa da demonstração (determinística, offline).
pub fn demo_familia() -> Familia {
    parse_familia(DEMO_TEXTO).expect("texto da demo é válido")
}

pub const DEMO_REFERENCIA: (i64, u32, u32) = (2026, 12, 15);

pub const DEMO_TEXTO: &str = "\
# Família Andrade — quadro da geladeira
membro|Ana|01-10
membro|Bruno|12-25
membro|Clara|06-03
membro|Davi|12-18
tarefa|Lavar a louça|Ana|2|feita
tarefa|Passar aspirador|Bruno|3|feita
tarefa|Regar as plantas|Clara|1|feita
tarefa|Levar o lixo|Davi|1|feita
tarefa|Fazer a feira|Ana|3|feita
tarefa|Limpar o banheiro|Bruno|3|aberta
tarefa|Organizar a despensa|Clara|2|feita
tarefa|Trocar a lâmpada da sala|Davi|2|aberta
tarefa|Preparar o jantar|Ana|3|feita
tarefa|Lavar o carro|Bruno|2|aberta
compromisso|seg|19:00|Jantar em família|todos
compromisso|ter|17:30|Futebol do Davi|Davi
compromisso|qua|20:00|Clube de leitura|Ana
compromisso|qui|18:00|Aula de piano|Clara
compromisso|sex|19:30|Noite de filme|todos
compromisso|sab|09:00|Feira e mercado|Ana e Bruno
compromisso|dom|12:00|Almoço na casa da vó|todos
memoria|2026-11-02|Piquenique no parque com direito a pipa
memoria|2026-10-12|Primeiro bolo de cenoura da Clara
memoria|2026-12-06|Montamos a árvore de Natal ouvindo vinil
memoria|2026-08-23|Viagem de carro para a serra
";
