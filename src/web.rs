//! UI-objeto: torre de vigia de madeira com sirene no topo e mapa de risco
//! quadriculado ao lado. Servidor HTTP mínimo só com std, 127.0.0.1:9830.
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::alerta::avaliar;
use crate::json::{avaliacao_json, demo_json, escapar, sinais_de_json};

pub const PORTA_PADRAO: u16 = 9830;

pub const PAGINA_HTML: &str = r##"<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 983 — Previsão de Desastres</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Georgia,serif;color:#33241a;
background:linear-gradient(#f2c894 0 58%,#c9a876 58% 100%);min-height:100vh}
header{text-align:center;padding:18px 12px 2px}h1{margin:0;font-size:32px}
.sub{font-style:italic}.selo{display:inline-block;background:#fff3cd;border:2px dashed #b03a2e;
border-radius:8px;padding:4px 12px;font-size:13px;margin-top:8px}
.cena{display:flex;justify-content:center;align-items:flex-end;gap:70px;padding:14px 10px 0;flex-wrap:wrap}
.torre{text-align:center}
.sirene{font-size:52px;animation:pulsa 1.6s ease-in-out infinite}
@keyframes pulsa{50%{transform:scale(1.18) rotate(-6deg)}}
.cabine{background:#8a5a33;border:4px solid #5d3d20;border-radius:8px;color:#fff3d6;
padding:10px 16px;font-size:15px}
.pernas{width:150px;height:150px;margin:auto;background:
linear-gradient(72deg,transparent 46%,#5d3d20 46% 54%,transparent 54%),
linear-gradient(-72deg,transparent 46%,#5d3d20 46% 54%,transparent 54%),
repeating-linear-gradient(#8a5a33 0 10px,transparent 10px 38px)}
.mapa{background:#f7efe4;border:4px solid #5d3d20;border-radius:10px;padding:14px;
box-shadow:0 8px 20px rgba(0,0,0,.25)}
.mapa h2{margin:0 0 8px;font-size:17px;text-align:center}
.grade{display:grid;grid-template-columns:repeat(6,44px);gap:4px}
.cel{height:40px;border-radius:5px;display:flex;align-items:center;justify-content:center;font-size:19px}
.v{background:#a8c686}.a{background:#e8c547}.l{background:#e07a2c}.r{background:#c0392b}
.painel{max-width:900px;margin:16px auto 34px;background:#fffaf0;border:3px solid #5d3d20;
border-radius:14px;padding:18px 22px;box-shadow:0 8px 22px rgba(0,0,0,.2)}
label{display:block;font-size:14px;margin:10px 0 2px}input[type=range]{width:100%}
button{background:#b03a2e;color:#fff;border:0;border-radius:9px;padding:11px 22px;
font-size:16px;cursor:pointer;font-family:inherit}
#saida{white-space:pre-wrap;background:#f7efe4;border-radius:9px;padding:12px;margin-top:14px;font-size:15px}
</style></head><body>
<header><h1>🗼 ARA 983 — Previsão de Desastres</h1>
<div class="sub">Da torre de vigia: enchentes, incêndios e tremores antecipados em simulação.</div>
<div class="selo">⚠ SIMULAÇÃO rotulada — NÃO é alerta oficial · emergência real: 193/199</div></header>
<div class="cena">
<div class="torre"><div class="sirene">🚨</div>
<div class="cabine">TORRE DE VIGIA<br>🔭 vigia de plantão</div>
<div class="pernas"></div></div>
<div class="mapa"><h2>🗺 Mapa de risco (fictício)</h2><div class="grade" id="grade"></div></div>
</div>
<main class="painel">
<label>Chuva em 24 h: <b id="vchuva">132</b> mm</label>
<input id="chuva" type="range" min="0" max="250" value="132">
<label>Nível do rio: <b id="vrio">5.6</b> m</label>
<input id="rio" type="range" min="0" max="10" step="0.1" value="5.6">
<label>Umidade do ar: <b id="vumi">88</b>%</label>
<input id="umi" type="range" min="0" max="100" value="88">
<label>Vento: <b id="vvento">22</b> km/h</label>
<input id="vento" type="range" min="0" max="100" value="22">
<p><button id="rodar">Avaliar sinais fictícios</button></p>
<div id="saida">Ajuste os sinais e peça a avaliação da torre.</div>
</main>
<script>
const $=id=>document.getElementById(id);
const padrao="vvaallrrlaavvlaarrvvavvlaavvvv";
const icones={v:"🌳",a:"🏠",l:"🌊",r:"🔥"};
$("grade").innerHTML=[...padrao].map(c=>'<div class="cel '+c+'">'+icones[c]+'</div>').join("");
for(const [r,v] of [["chuva","vchuva"],["rio","vrio"],["umi","vumi"],["vento","vvento"]])
  $(r).addEventListener("input",()=>$(v).textContent=$(r).value);
$("rodar").onclick=async()=>{
  const corpo={local:"Local do painel (fictício)",chuva_mm_24h:+$("chuva").value,
    nivel_rio_m:+$("rio").value,umidade_pct:+$("umi").value,vento_kmh:+$("vento").value,
    tremor_magnitude:1.2};
  const r=await fetch("/api/alerta",{method:"POST",headers:{"Content-Type":"application/json"},
    body:JSON.stringify(corpo)});
  const a=await r.json();
  $("saida").textContent=r.ok?
    "ALERTA "+a.nivel+" — ameaça principal: "+a.ameaca_principal+
    "\nenchente "+a.enchente+"/100 · incêndio "+a.incendio+"/100 · sismo "+a.sismo+"/100"+
    "\nlead time simulado "+a.lead_time_h+" h · falso alarme ~"+a.falso_alarme_pct+"%"+
    "\n"+a.orientacao+"\n("+a.rotulo+")"
    :"Erro: "+a.erro;
};
</script></body></html>
"##;

fn responder(stream: &mut TcpStream, status: u16, tipo: &str, corpo: &str) {
    let cab = format!(
        "HTTP/1.1 {status} OK\r\nContent-Type: {tipo}; charset=utf-8\r\n\
         Cache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        corpo.len()
    );
    let _ = stream.write_all(cab.as_bytes());
    let _ = stream.write_all(corpo.as_bytes());
}

fn atender(mut stream: TcpStream) {
    let mut buf = [0u8; 16384];
    let n = stream.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..n]).into_owned();
    let mut partes = req.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalho.lines().next().unwrap_or("").split_whitespace();
    let metodo = linha.next().unwrap_or("");
    let rota = linha.next().unwrap_or("/").split('?').next().unwrap_or("/");
    match (metodo, rota) {
        ("GET", "/") => responder(&mut stream, 200, "text/html", PAGINA_HTML),
        ("GET", "/api/health") => responder(
            &mut stream, 200, "application/json",
            &format!("{{\"ok\":true,\"agente\":\"ara983\",\"porta\":{PORTA_PADRAO}}}"),
        ),
        ("GET", "/api/demo") => responder(&mut stream, 200, "application/json", &demo_json()),
        ("POST", "/api/alerta") => {
            match sinais_de_json(corpo).and_then(|s| avaliar(&s)) {
                Ok(a) => responder(&mut stream, 200, "application/json", &avaliacao_json(&a)),
                Err(e) => responder(&mut stream, 400, "application/json",
                                     &format!("{{\"erro\":\"{}\"}}", escapar(&e))),
            }
        }
        (_, "/") | (_, "/api/health") | (_, "/api/demo") | (_, "/api/alerta") => {
            responder(&mut stream, 405, "application/json",
                      "{\"erro\":\"método não permitido\"}")
        }
        _ => responder(&mut stream, 404, "application/json",
                       "{\"erro\":\"rota desconhecida\"}"),
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 983 em http://127.0.0.1:{porta} (só local)");
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || atender(s));
        }
    }
    Ok(())
}
