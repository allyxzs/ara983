//! JSON mínimo (só std): extrai campos e monta respostas escapadas.
use crate::alerta::{Avaliacao, Sinais, ROTULO};

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Extrai `"chave": "texto"` de um objeto JSON simples.
pub fn campo_texto(json: &str, chave: &str) -> Option<String> {
    let marca = format!("\"{chave}\"");
    let i = json.find(&marca)? + marca.len();
    let resto = json[i..].trim_start().strip_prefix(':')?.trim_start();
    let resto = resto.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = resto.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                outro => out.push(outro),
            },
            c => out.push(c),
        }
    }
    None
}

/// Extrai `"chave": numero` de um objeto JSON simples.
pub fn campo_numero(json: &str, chave: &str) -> Option<f64> {
    let marca = format!("\"{chave}\"");
    let i = json.find(&marca)? + marca.len();
    let resto = json[i..].trim_start().strip_prefix(':')?.trim_start();
    let fim = resto
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E')))
        .unwrap_or(resto.len());
    resto[..fim].parse().ok()
}

pub fn sinais_de_json(json: &str) -> Result<Sinais, String> {
    let num = |chave: &str| {
        campo_numero(json, chave).ok_or_else(|| format!("campo '{chave}' obrigatório"))
    };
    Ok(Sinais {
        local: campo_texto(json, "local").ok_or("campo 'local' obrigatório")?,
        chuva_mm_24h: num("chuva_mm_24h")?,
        nivel_rio_m: num("nivel_rio_m")?,
        umidade_pct: num("umidade_pct")?,
        vento_kmh: num("vento_kmh")?,
        tremor_magnitude: num("tremor_magnitude")?,
    })
}

pub fn avaliacao_json(a: &Avaliacao) -> String {
    format!(
        "{{\"simulacao\":true,\"rotulo\":\"{}\",\"local\":\"{}\",\"enchente\":{},\
         \"incendio\":{},\"sismo\":{},\"nivel\":\"{}\",\"ameaca_principal\":\"{}\",\
         \"lead_time_h\":{},\"falso_alarme_pct\":{},\"orientacao\":\"{}\"}}",
        escapar(ROTULO), escapar(&a.local), a.enchente, a.incendio, a.sismo,
        a.nivel, escapar(a.ameaca_principal), a.lead_time_h, a.falso_alarme_pct,
        escapar(a.orientacao)
    )
}

pub fn demo_json() -> String {
    let itens: Vec<String> = crate::alerta::avaliacoes_demo()
        .iter().map(avaliacao_json).collect();
    format!(
        "{{\"simulacao\":true,\"rotulo\":\"{}\",\"data_referencia\":\"2026-12-16\",\
         \"avaliacoes\":[{}]}}",
        escapar(ROTULO), itens.join(",")
    )
}
