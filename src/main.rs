use std::process::ExitCode;

use ara983::alerta::{avaliar, texto_demo};
use ara983::grafico::grafico_svg;
use ara983::json::{avaliacao_json, sinais_de_json};
use ara983::web::{servir, PORTA_PADRAO};

fn ajuda() {
    println!("ara983 1.0.0 — Previsão de Desastres (simulação rotulada, local/privado)\n\
              Uso:\n  ara983 demo                     alertas dos 3 locais fictícios\n  \
              ara983 alerta <sinais.json>     avaliação simulada de um local\n  \
              ara983 grafico [arquivo.svg]    gráfico SVG determinístico\n  \
              ara983 serve [--porta N]        página + API em 127.0.0.1:{PORTA_PADRAO}\n  \
              ara983 --version");
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--version") | Some("-v") => println!("ara983 1.0.0"),
        Some("demo") => print!("{}", texto_demo()),
        Some("alerta") => {
            let Some(caminho) = args.get(1) else {
                eprintln!("uso: ara983 alerta <sinais.json>");
                return ExitCode::from(2);
            };
            let resultado = std::fs::read_to_string(caminho)
                .map_err(|e| e.to_string())
                .and_then(|txt| sinais_de_json(&txt))
                .and_then(|s| avaliar(&s));
            match resultado {
                Ok(a) => println!("{}", avaliacao_json(&a)),
                Err(e) => {
                    eprintln!("erro: {e}");
                    return ExitCode::from(2);
                }
            }
        }
        Some("grafico") => {
            let destino = args.get(1).map(String::as_str).unwrap_or("assets/grafico.svg");
            match std::fs::write(destino, grafico_svg()) {
                Ok(()) => println!("gráfico gravado em {destino}"),
                Err(e) => {
                    eprintln!("erro: {e}");
                    return ExitCode::from(2);
                }
            }
        }
        Some("serve") => {
            let porta = args.iter().position(|a| a == "--porta")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| v.parse().ok())
                .unwrap_or(PORTA_PADRAO);
            if let Err(e) = servir(porta) {
                eprintln!("erro: {e}");
                return ExitCode::from(2);
            }
        }
        _ => ajuda(),
    }
    ExitCode::SUCCESS
}
