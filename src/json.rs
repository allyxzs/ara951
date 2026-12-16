//! JSON mínimo escrito à mão (sem crates): serialização das respostas da
//! API e leitura de campos numéricos do corpo dos POSTs / da configuração.

use crate::destilacao::{Config, Resultado, CLASSES, PARAMS_ALUNO, PARAMS_PROFESSOR_ILUSTRATIVO};

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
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

fn vetor4(v: &[f64; 4]) -> String {
    format!("[{:.6},{:.6},{:.6},{:.6}]", v[0], v[1], v[2], v[3])
}

fn metricas(m: &crate::destilacao::Metricas) -> String {
    format!(
        "{{\"acuracia\":{:.6},\"perda_dura\":{:.6},\"kl_professor\":{:.6}}}",
        m.acuracia, m.perda_dura, m.kl_professor
    )
}

/// Resultado completo da destilação em JSON (demo e POST).
pub fn resultado_json(r: &Resultado) -> String {
    let c = &r.config;
    let serie = |pontos: &[crate::destilacao::Ponto]| -> String {
        let itens: Vec<String> = pontos
            .iter()
            .map(|p| {
                format!(
                    "{{\"epoca\":{},\"perda\":{:.6},\"perda_suave\":{:.6},\"perda_dura\":{:.6},\"acuracia\":{:.6}}}",
                    p.epoca, p.perda, p.perda_suave, p.perda_dura, p.acuracia
                )
            })
            .collect();
        format!("[{}]", itens.join(","))
    };
    format!(
        "{{\"simulacao\":true,\"classes\":[\"{}\"],\"config\":{{\"temperatura\":{},\"alfa\":{},\"epocas\":{},\"taxa\":{},\"amostras\":{},\"seed\":{}}},\"params_professor_ilustrativo\":{},\"params_aluno\":{},\"professor\":{},\"destilado\":{},\"so_duro\":{},\"serie_destilado\":{},\"serie_duro\":{},\"exemplo\":{{\"classe\":\"{}\",\"rotulo_professor_t1\":{},\"rotulo_professor_t\":{},\"rotulo_aluno\":{},\"entropia_t1\":{:.6},\"entropia_t\":{:.6}}}}}",
        CLASSES.join("\",\""),
        c.temperatura,
        c.alfa,
        c.epocas,
        c.taxa,
        c.amostras,
        c.seed,
        PARAMS_PROFESSOR_ILUSTRATIVO,
        PARAMS_ALUNO,
        metricas(&r.professor),
        metricas(&r.destilado),
        metricas(&r.duro),
        serie(&r.serie_destilado),
        serie(&r.serie_duro),
        escapar(CLASSES[r.exemplo_classe]),
        vetor4(&r.rotulo_professor_t1),
        vetor4(&r.rotulo_professor_t),
        vetor4(&r.rotulo_aluno),
        r.entropia_t1,
        r.entropia_t
    )
}

pub fn demo_json() -> String {
    resultado_json(&crate::destilacao::destilar(&Config::default()))
}

/// Lê um campo numérico de um objeto JSON simples: `"campo": 1.5`.
pub fn campo_numero(corpo: &str, campo: &str) -> Option<f64> {
    let chave = format!("\"{}\"", campo);
    let inicio = corpo.find(&chave)? + chave.len();
    let resto = corpo[inicio..].trim_start().strip_prefix(':')?.trim_start();
    let fim = resto
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E')))
        .unwrap_or(resto.len());
    if fim == 0 {
        return None;
    }
    resto[..fim].parse::<f64>().ok()
}
