//! Gráfico SVG determinístico: escores dos três locais fictícios.
use crate::alerta::avaliacoes_demo;

pub fn grafico_svg() -> String {
    let avaliacoes = avaliacoes_demo();
    let (w, h, base) = (880, 430, 340.0);
    let mut barras = String::new();
    for (i, a) in avaliacoes.iter().enumerate() {
        let x = 100.0 + i as f64 * 255.0;
        for (j, (valor, cor)) in [(a.enchente, "#3a7ca5"), (a.incendio, "#c7512c"),
                                  (a.sismo, "#7a6a3f")].iter().enumerate() {
            let altura = (valor * 2.4).max(2.0);
            barras += &format!(
                "<rect x=\"{:.0}\" y=\"{:.1}\" width=\"48\" height=\"{:.1}\" fill=\"{}\"/>",
                x + j as f64 * 54.0, base - altura, altura, cor
            );
        }
        barras += &format!(
            "<text x=\"{:.0}\" y=\"{:.0}\" text-anchor=\"middle\" font-size=\"13\" fill=\"#33241a\">{}</text>\
             <text x=\"{:.0}\" y=\"{:.0}\" text-anchor=\"middle\" font-size=\"14\" font-weight=\"bold\" fill=\"#8c2f1b\">alerta {}</text>",
            x + 78.0, base + 24.0, a.local.split(" (").next().unwrap_or(&a.local),
            x + 78.0, base + 46.0, a.nivel
        );
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">\n\
         <rect width=\"{w}\" height=\"{h}\" fill=\"#f7efe4\"/>\n\
         <text x=\"440\" y=\"42\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"24\" fill=\"#33241a\">Escores simulados por ameaça (locais fictícios)</text>\n\
         <text x=\"440\" y=\"68\" text-anchor=\"middle\" font-size=\"13\" fill=\"#7a6552\">azul: enchente · laranja: incêndio · ocre: sismo</text>\n\
         <line x1=\"60\" y1=\"{base}\" x2=\"840\" y2=\"{base}\" stroke=\"#33241a\" stroke-width=\"2\"/>\n\
         {barras}\n\
         <text x=\"440\" y=\"412\" text-anchor=\"middle\" font-size=\"12\" fill=\"#7a6552\">ARA 983 · simulação educacional rotulada — não é alerta oficial</text>\n\
         </svg>\n"
    )
}
