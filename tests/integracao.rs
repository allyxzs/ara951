//! Testes de integração do ARA 951: núcleo da destilação, demo/grafico
//! determinísticos e API local (health/demo/POST/página).

use ara951::destilacao::*;
use ara951::grafico::grafico_svg;
use ara951::json::{campo_numero, demo_json};
use ara951::web::rotear;

#[test]
fn softmax_soma_um_e_temperatura_achata() {
    let z = [3.0, 1.0, 0.0, -1.0];
    let p1 = softmax_t(&z, 1.0);
    let p5 = softmax_t(&z, 5.0);
    assert!((p1.iter().sum::<f64>() - 1.0).abs() < 1e-9);
    assert!((p5.iter().sum::<f64>() - 1.0).abs() < 1e-9);
    assert!(p5[0] < p1[0], "T alto deve achatar o pico");
    assert!(entropia(&p5) > entropia(&p1), "T alto = mais entropia");
}

#[test]
fn kl_de_si_mesmo_e_zero_e_positiva_para_outra() {
    let q = [0.7, 0.2, 0.07, 0.03];
    let p = [0.25, 0.25, 0.25, 0.25];
    assert!(kl(&q, &q).abs() < 1e-12);
    assert!(kl(&q, &p) > 0.1);
}

#[test]
fn professor_acerta_o_proprio_centro() {
    for c in 0..4 {
        let z = logits_professor(&CENTROS[c]);
        let prev = (0..4).max_by(|&a, &b| z[a].partial_cmp(&z[b]).unwrap()).unwrap();
        assert_eq!(prev, c);
        assert!(softmax_t(&z, 1.0)[c] > 0.5);
    }
}

#[test]
fn amostras_deterministicas_e_equilibradas() {
    let a = gerar_amostras(160, 951);
    let b = gerar_amostras(160, 951);
    assert_eq!(a.len(), 160);
    for i in 0..160 {
        assert_eq!(a[i].x, b[i].x);
        assert_eq!(a[i].classe, i % 4);
    }
    let c = gerar_amostras(160, 952);
    assert_ne!(a[0].x, c[0].x);
}

#[test]
fn destilacao_converge_e_aprende() {
    let r = destilar(&Config::default());
    assert_eq!(r.serie_destilado.len(), 121);
    let ini = r.serie_destilado.first().unwrap();
    let fim = r.serie_destilado.last().unwrap();
    assert!(fim.perda < ini.perda * 0.5, "perda {} -> {}", ini.perda, fim.perda);
    assert!(fim.perda_suave < ini.perda_suave);
    assert!(r.destilado.acuracia > 0.8, "acurácia {}", r.destilado.acuracia);
    assert!(r.professor.acuracia >= r.destilado.acuracia - 0.05);
}

#[test]
fn destilado_imita_o_professor_melhor_que_o_so_duro() {
    let r = destilar(&Config::default());
    assert!(
        r.destilado.kl_professor < r.duro.kl_professor,
        "KL destilado {} vs duro {}",
        r.destilado.kl_professor,
        r.duro.kl_professor
    );
}

#[test]
fn alfa_zero_iguala_o_gemeo_duro() {
    let cfg = Config { alfa: 0.0, ..Config::default() };
    let r = destilar(&cfg);
    assert!((r.destilado.acuracia - r.duro.acuracia).abs() < 1e-12);
    assert!((r.destilado.kl_professor - r.duro.kl_professor).abs() < 1e-9);
}

#[test]
fn temperatura_maior_rotulo_mais_suave() {
    let quente = destilar(&Config { temperatura: 8.0, epocas: 5, ..Config::default() });
    let frio = destilar(&Config { temperatura: 0.6, epocas: 5, ..Config::default() });
    assert!(quente.entropia_t > frio.entropia_t);
    assert!(quente.entropia_t > quente.entropia_t1);
}

#[test]
fn demo_deterministica_e_rotulada() {
    let a = relatorio_demo();
    let b = relatorio_demo();
    assert_eq!(a, b);
    assert!(a.contains("SIMULAÇÃO ROTULADA"));
    assert!(a.contains("Não são LLMs reais"));
    assert!(a.contains("aluno destilado"));
    assert!(a.contains("127.0.0.1:9510"));
}

#[test]
fn config_json_valida_e_rejeita_fora_da_faixa() {
    let c = Config::de_json(r#"{"temperatura":2.5,"alfa":0.5,"epocas":40}"#).unwrap();
    assert_eq!(c.temperatura, 2.5);
    assert_eq!(c.alfa, 0.5);
    assert_eq!(c.epocas, 40);
    assert_eq!(c.seed, 951);
    assert!(Config::de_json(r#"{"temperatura":99}"#).is_err());
    assert!(Config::de_json(r#"{"alfa":1.5}"#).is_err());
    assert!(Config::de_json(r#"{"epocas":0}"#).is_err());
    assert!(Config::de_json("{}").is_ok());
}

#[test]
fn campo_numero_le_json_simples() {
    assert_eq!(campo_numero(r#"{"alfa": 0.7, "epocas": 120}"#, "alfa"), Some(0.7));
    assert_eq!(campo_numero(r#"{"epocas":120}"#, "epocas"), Some(120.0));
    assert_eq!(campo_numero(r#"{}"#, "alfa"), None);
    assert_eq!(campo_numero(r#"{"alfa":"x"}"#, "alfa"), None);
}

#[test]
fn grafico_deterministico_e_completo() {
    let a = grafico_svg();
    assert_eq!(a, grafico_svg());
    assert!(a.starts_with("<svg"));
    assert!(a.contains("convergência da destilação"));
    assert!(a.contains("só rótulo duro"));
    assert_eq!(a.matches("<path").count(), 3);
}

#[test]
fn api_health_exata() {
    let (status, tipo, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, "200 OK");
    assert!(tipo.contains("application/json"));
    assert_eq!(corpo, r#"{"ok":true,"agente":"ara951","porta":9510}"#);
}

#[test]
fn api_demo_json_com_series() {
    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, "200 OK");
    assert_eq!(corpo, demo_json());
    assert!(corpo.contains(r#""simulacao":true"#));
    assert!(corpo.contains(r#""serie_destilado""#));
    assert!(corpo.contains(r#""params_aluno":37"#));
}

#[test]
fn api_post_destilar_respeita_receita() {
    let (status, _, corpo) = rotear(
        "POST",
        "/api/destilar",
        r#"{"temperatura":2.0,"alfa":0.9,"epocas":30}"#,
    );
    assert_eq!(status, "200 OK");
    assert!(corpo.contains(r#""temperatura":2"#));
    assert!(corpo.contains(r#""epocas":30"#));
    let (status, _, corpo) = rotear("POST", "/api/destilar", r#"{"alfa":7}"#);
    assert_eq!(status, "400 Bad Request");
    assert!(corpo.contains("alfa"));
}

#[test]
fn api_erros_404_e_405() {
    assert_eq!(rotear("GET", "/nada", "").0, "404 Not Found");
    assert_eq!(rotear("DELETE", "/api/health", "").0, "405 Method Not Allowed");
    assert_eq!(rotear("GET", "/api/destilar", "").0, "405 Method Not Allowed");
}

#[test]
fn pagina_e_o_alambique_offline() {
    let (status, tipo, corpo) = rotear("GET", "/", "");
    assert_eq!(status, "200 OK");
    assert!(tipo.contains("text/html"));
    assert!(corpo.contains("ALAMBIQUE Nº 951"));
    assert!(corpo.contains("simulação rotulada"));
    assert!(corpo.contains("/api/destilar"));
    assert!(!corpo.contains("http://cdn"));
    assert!(!corpo.contains("https://"));
}
