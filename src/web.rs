//! Servidor web local (só 127.0.0.1) e o alambique de cobre interativo.
//! Sem CDN, sem fontes externas: 100% offline, CSS/SVG desenhados à mão.
//! A página posta temperatura/alfa/épocas em `/api/destilar` e desenha a
//! convergência e os rótulos suaves com o que a API devolve.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::destilacao::{destilar, Config};
use crate::json::{demo_json, escapar, resultado_json};

pub const PORTA_PADRAO: u16 = 9510;
const JSON: &str = "application/json; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 951 · Destilação de Modelos — alambique em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 262_144 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
    let (status, tipo, texto) = rotear(&metodo, &caminho, &corpo);
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        tipo,
        texto.len(),
        texto
    );
    s.write_all(resposta.as_bytes())
}

fn erro(status: &'static str, msg: &str) -> (&'static str, &'static str, String) {
    (status, JSON, format!("{{\"erro\":\"{}\"}}", escapar(msg)))
}

/// Roteamento puro, testável sem socket: (status, content-type, corpo).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (&'static str, &'static str, String) {
    let rota = caminho.split('?').next().unwrap_or(caminho);
    match (metodo, rota) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", pagina()),
        ("GET", "/api/health") => (
            "200 OK",
            JSON,
            "{\"ok\":true,\"agente\":\"ara951\",\"porta\":9510}".to_string(),
        ),
        ("GET", "/api/demo") => ("200 OK", JSON, demo_json()),
        ("POST", "/api/destilar") => match Config::de_json(corpo) {
            Ok(cfg) => ("200 OK", JSON, resultado_json(&destilar(&cfg))),
            Err(e) => erro("400 Bad Request", &e),
        },
        (_, "/") | (_, "/api/health") | (_, "/api/demo") | (_, "/api/destilar") => {
            erro("405 Method Not Allowed", "método não permitido nesta rota")
        }
        _ => erro("404 Not Found", "rota não encontrada"),
    }
}

fn pagina() -> String {
    PAGINA.to_string()
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 951 · Destilação de Modelos — o alambique</title>
<style>
  * { box-sizing: border-box; }
  body { margin:0; font-family: Georgia, "Times New Roman", serif; color:#3a2410;
    background:
      repeating-linear-gradient(90deg, #6e4a26 0 118px, #65421f 118px 122px),
      #6e4a26; }
  .tampo { max-width:1060px; margin:18px auto; padding:22px 26px 28px;
    background:#f3e7cf; border:3px solid #5b3418; border-radius:6px;
    box-shadow:0 10px 30px rgba(0,0,0,.45), inset 0 0 60px rgba(184,115,51,.18); }
  h1 { margin:0; font-size:30px; letter-spacing:.5px; color:#5b3418; }
  .slogan { font-style:italic; color:#8a5a2b; margin:4px 0 2px; }
  .selo { display:inline-block; border:2px dashed #b87333; color:#8a4d1c;
    padding:2px 10px; border-radius:20px; font-size:13px; transform:rotate(-1.5deg);
    background:#fbf2dd; margin:8px 0 14px; }
  .bancada { display:grid; grid-template-columns: 380px 1fr; gap:24px; }
  @media (max-width:820px){ .bancada{grid-template-columns:1fr;} }
  .fornalha { background:#2e1c0e; border-radius:8px; padding:10px 6px 4px;
    box-shadow: inset 0 0 40px #000; text-align:center; }
  .chama { transform-origin:150px 392px; animation: tremula 1.1s ease-in-out infinite alternate; }
  @keyframes tremula { from{transform:scaleY(.92) skewX(-2deg)} to{transform:scaleY(1.06) skewX(2deg)} }
  .gota { animation: pinga 2.2s ease-in infinite; }
  @keyframes pinga { 0%{transform:translateY(0);opacity:0} 18%{opacity:1}
    78%{transform:translateY(58px);opacity:1} 92%,100%{transform:translateY(66px);opacity:0} }
  .vapor { animation: sobe 3s ease-in-out infinite alternate; opacity:.55; }
  @keyframes sobe { from{transform:translateY(4px)} to{transform:translateY(-6px)} }
  .placa { color:#e8c98f; font-size:13px; letter-spacing:2px; padding:6px 0 8px; }
  .receita { background:#fbf2dd; border:1px solid #d9be8c; border-radius:6px; padding:14px 16px; }
  .receita h2, .quadro h2 { margin:0 0 10px; font-size:18px; color:#5b3418;
    border-bottom:2px solid #d9be8c; padding-bottom:5px; }
  label { display:block; font-size:14px; margin:10px 0 2px; }
  label b { color:#8a4d1c; }
  input[type=range]{ width:100%; accent-color:#b87333; }
  button { margin-top:14px; width:100%; padding:11px; font-family:inherit; font-size:17px;
    background:linear-gradient(#d98e4a,#b87333); color:#fff7e8; border:2px solid #7c4a1e;
    border-radius:24px; cursor:pointer; box-shadow:0 3px 0 #7c4a1e; }
  button:active{ transform:translateY(2px); box-shadow:0 1px 0 #7c4a1e; }
  .quadro { margin-top:16px; background:#fdf8ec; border:1px solid #d9be8c;
    border-radius:6px; padding:14px 16px; }
  .frascos { display:grid; grid-template-columns:repeat(3,1fr); gap:10px; text-align:center; }
  .frasco { border:2px solid #b87333; border-top-width:8px; border-radius:4px 4px 12px 12px;
    padding:8px 4px; background:linear-gradient(#fffdf6,#f7e8c8); }
  .frasco .num { font-size:24px; font-weight:bold; color:#7c4a1e; }
  .frasco .rot { font-size:12px; color:#8a5a2b; }
  .linha-rotulo { display:grid; grid-template-columns:74px 1fr 52px; gap:8px;
    align-items:center; font-size:13px; margin:3px 0; }
  .calha { height:14px; background:#e8d5ae; border-radius:7px; overflow:hidden; }
  .calha i { display:block; height:100%; background:linear-gradient(90deg,#b87333,#e0a35c); }
  .calha.aluno i { background:linear-gradient(90deg,#2e7d74,#57b3a6); }
  .nota { font-size:13px; color:#7a5230; font-style:italic; }
  #erro { color:#a02c1a; font-weight:bold; min-height:18px; }
  footer { margin-top:18px; font-size:13px; color:#8a5a2b; text-align:center; }
</style>
</head>
<body>
<div class="tampo">
  <h1>ARA 951 · Destilação de Modelos</h1>
  <p class="slogan">O professor ferve na caldeira; o aluno pinga, gota a gota, no frasco.</p>
  <span class="selo">simulação rotulada — professor e aluno de brinquedo, não são LLMs reais</span>

  <div class="bancada">
    <div class="fornalha">
      <svg viewBox="0 0 360 430" width="100%" role="img" aria-label="Alambique de cobre destilando">
        <!-- serpentina no barril -->
        <rect x="262" y="238" width="84" height="118" rx="10" fill="#7a5230"/>
        <rect x="262" y="262" width="84" height="8" fill="#4c3319"/>
        <rect x="262" y="322" width="84" height="8" fill="#4c3319"/>
        <path d="M286 246 q34 14 0 28 q-34 14 0 28 q34 14 0 28" fill="none" stroke="#d98e4a" stroke-width="7" stroke-linecap="round"/>
        <!-- pescoço de cisne -->
        <path d="M168 96 C 240 60, 300 120, 304 240" fill="none" stroke="#b87333" stroke-width="15" stroke-linecap="round"/>
        <path d="M168 96 C 240 60, 300 120, 304 240" fill="none" stroke="#e0a35c" stroke-width="5" stroke-linecap="round"/>
        <!-- capitel (cebola) -->
        <path d="M96 196 C 84 130, 116 96, 150 82 C 184 96, 216 130, 204 196 Z" fill="#c47c3d"/>
        <path d="M110 190 C 102 140, 124 112, 146 98" fill="none" stroke="#eec088" stroke-width="7" stroke-linecap="round"/>
        <circle cx="150" cy="78" r="10" fill="#8a4d1c"/>
        <!-- caldeira -->
        <path d="M62 356 C 52 268, 84 210, 150 202 C 216 210, 248 268, 238 356 Z" fill="#b87333"/>
        <path d="M84 340 C 78 278, 100 238, 132 224" fill="none" stroke="#eec088" stroke-width="9" stroke-linecap="round"/>
        <ellipse cx="150" cy="204" rx="62" ry="12" fill="#8a4d1c"/>
        <ellipse cx="150" cy="200" rx="62" ry="12" fill="#d98e4a"/>
        <!-- rebites -->
        <g fill="#7c4a1e">
          <circle cx="92" cy="300" r="4"/><circle cx="118" cy="326" r="4"/><circle cx="150" cy="334" r="4"/>
          <circle cx="182" cy="326" r="4"/><circle cx="208" cy="300" r="4"/>
          <circle cx="104" cy="238" r="4"/><circle cx="196" cy="238" r="4"/>
        </g>
        <text x="150" y="286" text-anchor="middle" font-family="Georgia,serif" font-size="17" fill="#5b3418">PROFESSOR</text>
        <text x="150" y="306" text-anchor="middle" font-family="Georgia,serif" font-size="12" fill="#5b3418">modelo grande</text>
        <!-- vapor -->
        <g class="vapor" stroke="#f3e7cf" stroke-width="4" fill="none" stroke-linecap="round">
          <path d="M120 66 q6 -12 0 -24"/><path d="M186 60 q6 -12 0 -24"/>
        </g>
        <!-- saída e gota -->
        <path d="M304 356 L304 372" stroke="#d98e4a" stroke-width="8" stroke-linecap="round"/>
        <path class="gota" d="M304 378 c7 10 7 16 0 20 c-7 -4 -7 -10 0 -20" fill="#57b3a6"/>
        <!-- frasco do aluno -->
        <path d="M284 402 h40 l4 22 h-48 Z" fill="#cfe8e2" stroke="#2e7d74" stroke-width="2"/>
        <rect id="nivel" x="283" y="414" width="42" height="8" fill="#57b3a6"/>
        <!-- fogo -->
        <g class="chama">
          <path d="M96 404 C 110 372, 128 386, 140 362 C 152 388, 166 370, 178 392 C 190 376, 200 390, 206 404 Z" fill="#e06a1e"/>
          <path d="M118 404 C 128 384, 140 392, 150 376 C 160 392, 172 386, 182 404 Z" fill="#f4b942"/>
        </g>
        <rect x="70" y="404" width="160" height="10" rx="4" fill="#4c3319"/>
      </svg>
      <div class="placa">ALAMBIQUE Nº 951 · COBRE &amp; PACIÊNCIA</div>
    </div>

    <div>
      <div class="receita">
        <h2>Receita da destilação</h2>
        <label>Temperatura T do rótulo suave: <b id="vT">3,0</b>
          <input id="temperatura" type="range" min="0.5" max="10" step="0.1" value="3"></label>
        <label>Alfa — peso do rótulo suave (resto é rótulo duro): <b id="vA">0,70</b>
          <input id="alfa" type="range" min="0" max="1" step="0.05" value="0.7"></label>
        <label>Épocas no fogo: <b id="vE">120</b>
          <input id="epocas" type="range" min="10" max="400" step="10" value="120"></label>
        <button id="destilar">Acender o fogo e destilar</button>
        <p id="erro"></p>
        <p class="nota">T alto achata a distribuição do professor e revela quais
        classes se parecem (o “conhecimento escuro”); T baixo volta a ser quase
        rótulo duro. Alfa = 0 é o aluno que só decora a resposta certa.</p>
      </div>

      <div class="quadro">
        <h2>Frascos do resultado (validação)</h2>
        <div class="frascos">
          <div class="frasco"><div class="num" id="fProf">–</div><div class="rot">professor (teto)</div></div>
          <div class="frasco"><div class="num" id="fDest">–</div><div class="rot">aluno destilado</div></div>
          <div class="frasco"><div class="num" id="fDuro">–</div><div class="rot">aluno só duro</div></div>
        </div>
        <p class="nota" id="kl"></p>
        <svg id="curva" viewBox="0 0 560 220" width="100%" role="img" aria-label="Curva de convergência"></svg>
        <p class="nota">perda dura por época — cobre: destilado · carvão tracejado: só duro</p>
      </div>

      <div class="quadro">
        <h2>Rótulos de uma amostra <span id="classeEx"></span></h2>
        <div id="rotulos"></div>
        <p class="nota" id="entropia"></p>
      </div>
    </div>
  </div>
  <footer>ARA 951 · família 9xx Inteligência &amp; Pesquisa · 100% local em 127.0.0.1:9510,
  sem rede, sem contas, sem telemetria. Dados sintéticos; nenhum modelo real é baixado.</footer>
</div>
<script>
const $ = id => document.getElementById(id);
const pct = v => (v*100).toFixed(1).replace(".", ",") + "%";
const num = (v,c) => v.toFixed(c).replace(".", ",");
function sincronizar(){
  $("vT").textContent = num(parseFloat($("temperatura").value),1);
  $("vA").textContent = num(parseFloat($("alfa").value),2);
  $("vE").textContent = $("epocas").value;
}
["temperatura","alfa","epocas"].forEach(id => $(id).addEventListener("input", sincronizar));

function desenharCurva(r){
  const W=560,H=220,x0=44,y0=14,w=W-x0-14,h=H-y0-30;
  const maxE = r.config.epocas;
  let maxP = 0.01;
  r.serie_destilado.concat(r.serie_duro).forEach(p=>{ maxP=Math.max(maxP,p.perda_dura); });
  const caminho = serie => serie.map((p,i)=>{
    const x=x0+w*p.epoca/maxE, y=y0+h-h*Math.min(1,p.perda_dura/maxP);
    return (i?"L":"M")+x.toFixed(1)+","+y.toFixed(1);
  }).join(" ");
  $("curva").innerHTML =
    '<line x1="'+x0+'" y1="'+y0+'" x2="'+x0+'" y2="'+(y0+h)+'" stroke="#5b3418" stroke-width="2"/>' +
    '<line x1="'+x0+'" y1="'+(y0+h)+'" x2="'+(x0+w)+'" y2="'+(y0+h)+'" stroke="#5b3418" stroke-width="2"/>' +
    '<text x="'+(x0-6)+'" y="'+(y0+10)+'" text-anchor="end" font-size="12" fill="#7a5230">'+num(maxP,2)+'</text>' +
    '<text x="'+(x0+w)+'" y="'+(y0+h+20)+'" text-anchor="end" font-size="12" fill="#7a5230">época '+maxE+'</text>' +
    '<path d="'+caminho(r.serie_duro)+'" fill="none" stroke="#3d3d3d" stroke-width="2.5" stroke-dasharray="7 5"/>' +
    '<path d="'+caminho(r.serie_destilado)+'" fill="none" stroke="#b87333" stroke-width="3"/>';
}

function mostrar(r){
  $("fProf").textContent = pct(r.professor.acuracia);
  $("fDest").textContent = pct(r.destilado.acuracia);
  $("fDuro").textContent = pct(r.so_duro.acuracia);
  $("kl").textContent = "KL para o professor — destilado: " + num(r.destilado.kl_professor,4) +
    " · só duro: " + num(r.so_duro.kl_professor,4) +
    " (menor = imita melhor a distribuição do professor). Aluno com " +
    r.params_aluno + " parâmetros; professor ilustrativo teria " + r.params_professor_ilustrativo + ".";
  $("nivel").setAttribute("height", Math.max(2, 16*r.destilado.acuracia));
  $("nivel").setAttribute("y", 422 - Math.max(2, 16*r.destilado.acuracia));
  desenharCurva(r);
  $("classeEx").textContent = "(classe verdadeira: " + r.exemplo.classe + ")";
  let html = "";
  const bloco = (titulo, vetor, classe) => {
    html += '<p class="nota" style="margin:8px 0 2px">' + titulo + '</p>';
    r.classes.forEach((nome,i)=>{
      html += '<div class="linha-rotulo"><span>'+nome+'</span>' +
        '<span class="calha '+classe+'"><i style="width:'+(vetor[i]*100).toFixed(1)+'%"></i></span>' +
        '<span>'+pct(vetor[i])+'</span></div>';
    });
  };
  bloco("professor em T=1 (quase duro)", r.exemplo.rotulo_professor_t1, "");
  bloco("professor em T=" + num(r.config.temperatura,1) + " (suave)", r.exemplo.rotulo_professor_t, "");
  bloco("aluno destilado depois do treino", r.exemplo.rotulo_aluno, "aluno");
  $("rotulos").innerHTML = html;
  $("entropia").textContent = "Entropia do rótulo do professor: " + num(r.exemplo.entropia_t1,3) +
    " nats em T=1 → " + num(r.exemplo.entropia_t,3) + " nats em T=" + num(r.config.temperatura,1) +
    ". É esse achatamento que carrega as semelhanças entre classes.";
}

async function destilar(){
  $("erro").textContent = "";
  try {
    const resp = await fetch("/api/destilar", {method:"POST",
      headers:{"Content-Type":"application/json"},
      body: JSON.stringify({temperatura:parseFloat($("temperatura").value),
        alfa:parseFloat($("alfa").value), epocas:parseInt($("epocas").value,10)})});
    const dados = await resp.json();
    if (!resp.ok) throw new Error(dados.erro || resp.status);
    mostrar(dados);
  } catch(e){ $("erro").textContent = "O alambique falhou: " + e.message; }
}
$("destilar").addEventListener("click", destilar);
sincronizar();
fetch("/api/demo").then(r=>r.json()).then(mostrar)
  .catch(e=>{ $("erro").textContent = "Não consegui ler /api/demo: " + e.message; });
</script>
</body>
</html>
"##;
