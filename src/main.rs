//! CLI do ARA 951 · Destilação de Modelos: demo, destilar, grafico,
//! serve, --version/--help.

use std::process::ExitCode;

use ara951::destilacao::{destilar, relatorio, relatorio_demo, Config};
use ara951::grafico::grafico_svg;
use ara951::web::{servir, PORTA_PADRAO};

const VERSAO: &str = "ara951 1.0.0";

const AJUDA: &str = "\
ARA 951 · Destilação de Modelos — o alambique do conhecimento
SIMULAÇÃO ROTULADA: professor-protótipo e aluno MLP de brinquedo sobre
dados sintéticos (não são LLMs reais). A matemática — temperatura,
rótulos suaves, perda KL × entropia cruzada — é a de verdade.

Uso:
  ara951 demo                    destilação de demonstração (determinística)
  ara951 destilar [config.json]  destila com a sua receita
                                 (padrão: exemplo/config.json se existir,
                                  senão a receita da demo)
  ara951 grafico [saida.svg]     curva de convergência em SVG
                                 (padrão: assets/grafico.svg)
  ara951 serve [porta]           alambique interativo em http://127.0.0.1:9510/
  ara951 --version               versão
  ara951 --help                  esta ajuda

Formato da configuração (JSON, todos os campos opcionais):
  {\"temperatura\": 3.0, \"alfa\": 0.7, \"epocas\": 120,
   \"taxa\": 0.4, \"amostras\": 160, \"seed\": 951}

  temperatura  0,5–10   achata o rótulo do professor (T alto = mais suave)
  alfa         0–1      peso da perda suave; o resto é rótulo duro
  epocas       1–1000   épocas de gradiente descendente
  taxa         0,01–2   taxa de aprendizado
  amostras     20–2000  amostras sintéticas de treino
  seed         inteiro  semente do PRNG (mesma seed = mesmo resultado)

Exemplos:
  ara951 demo
  ara951 destilar exemplo/config.json
  ara951 grafico assets/grafico.svg

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {}", msg);
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto: &[String] = if args.is_empty() { &[] } else { &args[1..] };

    match comando {
        "--help" | "-h" | "help" => {
            println!("{}", AJUDA);
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("{}", VERSAO);
            ExitCode::SUCCESS
        }
        "demo" => {
            print!("{}", relatorio_demo());
            ExitCode::SUCCESS
        }
        "destilar" => {
            let caminho = resto.first().cloned().or_else(|| {
                let padrao = "exemplo/config.json";
                if std::path::Path::new(padrao).exists() {
                    Some(padrao.to_string())
                } else {
                    None
                }
            });
            let cfg = match caminho {
                None => Config::default(),
                Some(c) => {
                    let texto = match std::fs::read_to_string(&c) {
                        Ok(t) => t,
                        Err(e) => return erro(&format!("não consegui ler '{}': {}", c, e)),
                    };
                    match Config::de_json(&texto) {
                        Ok(cfg) => cfg,
                        Err(e) => return erro(&format!("configuração inválida em '{}': {}", c, e)),
                    }
                }
            };
            print!("{}", relatorio(&destilar(&cfg)));
            ExitCode::SUCCESS
        }
        "grafico" => {
            let saida = resto
                .first()
                .cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&saida, grafico_svg()) {
                Ok(()) => {
                    println!("curva de convergência gravada em {}", saida);
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&format!("não consegui gravar '{}': {}", saida, e)),
            }
        }
        "serve" => {
            let porta = match resto.first() {
                None => PORTA_PADRAO,
                Some(v) => match v.parse::<u16>() {
                    Ok(p) => p,
                    Err(_) => return erro(&format!("porta inválida: '{}'", v)),
                },
            };
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&format!("não consegui subir o servidor: {}", e)),
            }
        }
        outro => erro(&format!(
            "comando desconhecido: '{}' (tente ara951 --help)",
            outro
        )),
    }
}
