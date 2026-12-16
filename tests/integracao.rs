use ara983::alerta::{avaliar, avaliacoes_demo, sinais_demo, texto_demo, Sinais};
use ara983::grafico::grafico_svg;
use ara983::json::{campo_numero, campo_texto, demo_json, sinais_de_json};
use ara983::web::PAGINA_HTML;

#[test]
fn rio_cheio_e_chuva_forte_geram_vermelho() {
    let a = avaliar(&sinais_demo()[0]).unwrap();
    assert_eq!(a.nivel, "VERMELHO");
    assert_eq!(a.ameaca_principal, "enchente");
    assert!(a.enchente >= 75.0);
}

#[test]
fn seca_e_vento_geram_alerta_de_incendio() {
    let a = avaliar(&sinais_demo()[1]).unwrap();
    assert_eq!(a.ameaca_principal, "incêndio");
    assert!(a.incendio > a.enchente);
}

#[test]
fn local_tranquilo_fica_verde_e_sismo_nao_se_preve() {
    let a = avaliar(&sinais_demo()[2]).unwrap();
    assert_eq!(a.nivel, "VERDE");
    let tremor = avaliar(&Sinais {
        local: "Teste".into(), chuva_mm_24h: 0.0, nivel_rio_m: 0.0,
        umidade_pct: 90.0, vento_kmh: 0.0, tremor_magnitude: 6.0,
    }).unwrap();
    assert!(tremor.ameaca_principal.contains("não se prevê"));
}

#[test]
fn lead_time_e_falso_alarme_coerentes() {
    // Alerta mais grave: menos lead time, menos falso alarme.
    let demo = avaliacoes_demo();
    let vermelho = &demo[0];
    let verde = &demo[2];
    assert!(vermelho.lead_time_h < verde.lead_time_h);
    assert!(vermelho.falso_alarme_pct < verde.falso_alarme_pct);
}

#[test]
fn validacao_e_json() {
    let ruim = Sinais { local: " ".into(), chuva_mm_24h: 0.0, nivel_rio_m: 0.0,
                        umidade_pct: 50.0, vento_kmh: 0.0, tremor_magnitude: 0.0 };
    assert!(avaliar(&ruim).is_err());
    let s = sinais_de_json(
        r#"{"local":"X","chuva_mm_24h":10,"nivel_rio_m":1.5,"umidade_pct":50,
            "vento_kmh":20,"tremor_magnitude":1}"#).unwrap();
    assert_eq!(s.local, "X");
    assert_eq!(campo_numero("{\"a\": 3.5}", "a"), Some(3.5));
    assert_eq!(campo_texto("{\"a\": \"b\"}", "a").as_deref(), Some("b"));
    assert!(sinais_de_json("{}").is_err());
}

#[test]
fn demo_grafico_e_pagina_rotulados() {
    assert_eq!(texto_demo(), texto_demo());
    assert!(texto_demo().contains("SIMULAÇÃO"));
    assert!(texto_demo().contains("193/199"));
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("não é alerta oficial"));
    assert!(demo_json().contains("\"simulacao\":true"));
    assert!(PAGINA_HTML.contains("TORRE DE VIGIA"));
    assert!(PAGINA_HTML.contains("NÃO é alerta oficial"));
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    use std::io::{Read, Write};
    std::thread::spawn(|| {
        let _ = ara983::web::servir(19830);
    });
    std::thread::sleep(std::time::Duration::from_millis(300));
    let pedir = |req: &str| -> String {
        let mut s = std::net::TcpStream::connect("127.0.0.1:19830").unwrap();
        s.write_all(req.as_bytes()).unwrap();
        let mut resp = String::new();
        s.read_to_string(&mut resp).unwrap();
        resp
    };
    assert!(pedir("GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n")
        .contains("\"agente\":\"ara983\""));
    assert!(pedir("GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n")
        .contains("VERMELHO"));
    assert!(pedir("GET / HTTP/1.1\r\nHost: x\r\n\r\n").contains("TORRE DE VIGIA"));
    let corpo = r#"{"local":"X","chuva_mm_24h":132,"nivel_rio_m":5.6,"umidade_pct":88,"vento_kmh":22,"tremor_magnitude":1.2}"#;
    let req = format!("POST /api/alerta HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{}",
                      corpo.len(), corpo);
    assert!(pedir(&req).contains("\"nivel\":\"VERMELHO\""));
}
