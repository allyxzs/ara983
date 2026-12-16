//! Núcleo: sinais fictícios (chuva, rio, umidade, vento, tremor) viram
//! escores de enchente/incêndio/sismo, nível de alerta, lead time simulado
//! e probabilidade de falso alarme. Modelo de brinquedo educacional.

#[derive(Debug, Clone, PartialEq)]
pub struct Sinais {
    pub local: String,
    pub chuva_mm_24h: f64,
    pub nivel_rio_m: f64,
    pub umidade_pct: f64,
    pub vento_kmh: f64,
    pub tremor_magnitude: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Avaliacao {
    pub local: String,
    pub enchente: f64,
    pub incendio: f64,
    pub sismo: f64,
    pub nivel: &'static str,
    pub ameaca_principal: &'static str,
    pub lead_time_h: f64,
    pub falso_alarme_pct: f64,
    pub orientacao: &'static str,
}

pub const ROTULO: &str =
    "SIMULAÇÃO educacional rotulada com sinais fictícios — NÃO é alerta oficial; em emergência real, ligue 193/199 e siga a Defesa Civil";

fn validar(s: &Sinais) -> Result<(), String> {
    if s.local.trim().is_empty() {
        return Err("campo 'local' obrigatório".into());
    }
    for (nome, v, min, max) in [
        ("chuva_mm_24h", s.chuva_mm_24h, 0.0, 1000.0),
        ("nivel_rio_m", s.nivel_rio_m, 0.0, 50.0),
        ("umidade_pct", s.umidade_pct, 0.0, 100.0),
        ("vento_kmh", s.vento_kmh, 0.0, 400.0),
        ("tremor_magnitude", s.tremor_magnitude, 0.0, 10.0),
    ] {
        if !v.is_finite() || v < min || v > max {
            return Err(format!("campo '{nome}' fora do intervalo {min}..{max}"));
        }
    }
    Ok(())
}

fn teto(x: f64) -> f64 {
    (x.clamp(0.0, 100.0) * 10.0).round() / 10.0
}

pub fn avaliar(s: &Sinais) -> Result<Avaliacao, String> {
    validar(s)?;
    // Escores 0..100 de brinquedo, pesos declarados e auditáveis.
    let enchente = teto(s.chuva_mm_24h * 0.45 + s.nivel_rio_m * 7.0);
    let incendio = teto((100.0 - s.umidade_pct) * 0.9 + s.vento_kmh * 0.55
        - s.chuva_mm_24h * 0.25);
    // Sismo NÃO se prevê: o escore só reflete o tremor fictício já sentido.
    let sismo = teto((s.tremor_magnitude - 2.0).max(0.0) * 22.0);
    let (ameaca_principal, maior) = if enchente >= incendio && enchente >= sismo {
        ("enchente", enchente)
    } else if incendio >= sismo {
        ("incêndio", incendio)
    } else {
        ("sismo (tremor já sentido; terremoto não se prevê)", sismo)
    };
    let (nivel, lead_time_h, falso_alarme_pct, orientacao) = if maior >= 75.0 {
        ("VERMELHO", 3.0, 12.0, "simulação: sair da área de risco e procurar abrigo oficial")
    } else if maior >= 55.0 {
        ("LARANJA", 8.0, 22.0, "simulação: preparar documentos, remédios e rota de fuga")
    } else if maior >= 35.0 {
        ("AMARELO", 18.0, 38.0, "simulação: acompanhar boletins oficiais e revisar o kit de emergência")
    } else {
        ("VERDE", 48.0, 60.0, "simulação: sem ameaça relevante nestes sinais fictícios")
    };
    Ok(Avaliacao {
        local: s.local.clone(),
        enchente,
        incendio,
        sismo,
        nivel,
        ameaca_principal,
        lead_time_h,
        falso_alarme_pct,
        orientacao,
    })
}

pub fn sinais_demo() -> Vec<Sinais> {
    vec![
        Sinais { local: "Vale do Rio Claro (fictício)".into(), chuva_mm_24h: 132.0,
                 nivel_rio_m: 5.6, umidade_pct: 88.0, vento_kmh: 22.0, tremor_magnitude: 1.2 },
        Sinais { local: "Chapada Seca (fictícia)".into(), chuva_mm_24h: 0.0,
                 nivel_rio_m: 0.4, umidade_pct: 14.0, vento_kmh: 46.0, tremor_magnitude: 0.8 },
        Sinais { local: "Serra Tranquila (fictícia)".into(), chuva_mm_24h: 18.0,
                 nivel_rio_m: 1.1, umidade_pct: 75.0, vento_kmh: 10.0, tremor_magnitude: 2.6 },
    ]
}

pub fn avaliacoes_demo() -> Vec<Avaliacao> {
    sinais_demo().iter().map(|s| avaliar(s).expect("demo válida")).collect()
}

pub fn texto_demo() -> String {
    let mut out = String::from(
        "ARA 983 — Previsão de Desastres (SIMULAÇÃO rotulada, sinais fictícios)\n\
         Data de referência fixa: 2026-12-16\n\n",
    );
    for a in avaliacoes_demo() {
        out += &format!(
            "{} — alerta {}\n  enchente {}/100 · incêndio {}/100 · sismo {}/100\n  \
             ameaça principal: {} · lead time simulado {} h · falso alarme ~{}%\n  {}\n\n",
            a.local, a.nivel, a.enchente, a.incendio, a.sismo,
            a.ameaca_principal, a.lead_time_h, a.falso_alarme_pct, a.orientacao
        );
    }
    out += "Não é alerta oficial: em emergência real, ligue 193/199 e siga a Defesa Civil.\n";
    out
}
