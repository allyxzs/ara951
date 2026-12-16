//! Núcleo da destilação simulada (e rotulada como simulação).
//!
//! Professor de brinquedo: classificador de protótipos — cada classe tem um
//! centro em 6 dimensões e o logit é `-0,9 · ‖x − centro‖²`. Aluno de
//! brinquedo: MLP 6→3→4 com tanh, treinada por gradiente descendente em
//! lote cheio, com backprop escrito à mão.
//!
//! Perda de destilação (Hinton et al., 2015):
//!   L = α · T² · KL(softmax(z_prof/T) ‖ softmax(z_aluno/T))
//!     + (1 − α) · CE(softmax(z_aluno), rótulo duro)
//! O aluno destilado é comparado a um gêmeo treinado só com rótulo duro
//! (α = 0), mesma inicialização e mesmos dados — a comparação é justa.
//! Tudo determinístico: PRNG xorshift64 com seed fixa da configuração.

pub const CLASSES: [&str; 4] = ["gato", "cão", "pássaro", "peixe"];
pub const DIM: usize = 6;
pub const OCULTA: usize = 3;

/// Centros (protótipos) do professor — o "conhecimento" dele.
pub const CENTROS: [[f64; DIM]; 4] = [
    [1.6, -0.4, 0.8, -1.0, 0.3, 0.9],   // gato
    [1.2, 0.9, -0.6, -0.8, 1.1, 0.2],   // cão
    [-1.1, 1.5, 0.4, 0.9, -0.7, -0.5],  // pássaro
    [-0.9, -1.2, -1.4, 1.3, 0.5, -1.0], // peixe
];

/// Parâmetros "grandes × leves" da simulação (contagem honesta do brinquedo):
/// professor-protótipo guarda 4 centros × 6 = 24 números; o aluno tem
/// 6·3+3 + 3·4+4 = 37. Para a metáfora de escala, reportamos também o
/// equivalente ilustrativo de um professor MLP 6→64→4.
pub const PARAMS_PROFESSOR_ILUSTRATIVO: usize = DIM * 64 + 64 + 64 * 4 + 4;
pub const PARAMS_ALUNO: usize = DIM * OCULTA + OCULTA + OCULTA * 4 + 4;

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub temperatura: f64,
    pub alfa: f64,
    pub epocas: usize,
    pub taxa: f64,
    pub amostras: usize,
    pub seed: u64,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            temperatura: 3.0,
            alfa: 0.7,
            epocas: 120,
            taxa: 0.4,
            amostras: 160,
            seed: 951,
        }
    }
}

impl Config {
    pub fn validar(&self) -> Result<(), String> {
        if !(0.5..=10.0).contains(&self.temperatura) {
            return Err(format!(
                "temperatura fora da faixa 0,5–10: {}",
                fmt(self.temperatura, 2)
            ));
        }
        if !(0.0..=1.0).contains(&self.alfa) {
            return Err(format!("alfa fora da faixa 0–1: {}", fmt(self.alfa, 2)));
        }
        if !(1..=1000).contains(&self.epocas) {
            return Err(format!("epocas fora da faixa 1–1000: {}", self.epocas));
        }
        if !(0.01..=2.0).contains(&self.taxa) {
            return Err(format!("taxa fora da faixa 0,01–2: {}", fmt(self.taxa, 2)));
        }
        if !(20..=2000).contains(&self.amostras) {
            return Err(format!("amostras fora da faixa 20–2000: {}", self.amostras));
        }
        Ok(())
    }

    /// Lê a configuração de um JSON simples (números), com padrões para
    /// campos ausentes. Erro em português para valor fora da faixa.
    pub fn de_json(texto: &str) -> Result<Config, String> {
        let mut c = Config::default();
        if let Some(v) = crate::json::campo_numero(texto, "temperatura") {
            c.temperatura = v;
        }
        if let Some(v) = crate::json::campo_numero(texto, "alfa") {
            c.alfa = v;
        }
        if let Some(v) = crate::json::campo_numero(texto, "epocas") {
            c.epocas = v as usize;
        }
        if let Some(v) = crate::json::campo_numero(texto, "taxa") {
            c.taxa = v;
        }
        if let Some(v) = crate::json::campo_numero(texto, "amostras") {
            c.amostras = v as usize;
        }
        if let Some(v) = crate::json::campo_numero(texto, "seed") {
            c.seed = v as u64;
        }
        c.validar()?;
        Ok(c)
    }
}

/// Formata com vírgula decimal (pt-BR).
pub fn fmt(v: f64, casas: usize) -> String {
    format!("{:.*}", casas, v).replace('.', ",")
}

/// PRNG xorshift64 determinístico.
pub struct Rng(u64);

impl Rng {
    pub fn novo(seed: u64) -> Rng {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15 | 1)
    }
    fn proximo(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// Uniforme em [0,1).
    pub fn uniforme(&mut self) -> f64 {
        (self.proximo() >> 11) as f64 / (1u64 << 53) as f64
    }
    /// Normal aproximada (soma de uniformes), média 0, desvio ~1.
    pub fn normal(&mut self) -> f64 {
        let s: f64 = (0..12).map(|_| self.uniforme()).sum();
        s - 6.0
    }
}

#[derive(Debug, Clone)]
pub struct Amostra {
    pub x: [f64; DIM],
    pub classe: usize,
}

/// Gera amostras sintéticas em volta dos centros (ruído σ=0,55), classes
/// equilibradas em rodízio. Determinístico para a seed dada.
pub fn gerar_amostras(n: usize, seed: u64) -> Vec<Amostra> {
    let mut rng = Rng::novo(seed);
    (0..n)
        .map(|i| {
            let classe = i % 4;
            let mut x = [0.0; DIM];
            for d in 0..DIM {
                x[d] = CENTROS[classe][d] + 0.55 * rng.normal();
            }
            Amostra { x, classe }
        })
        .collect()
}

/// Logits do professor-protótipo: `-0,9·‖x−centro‖²`.
pub fn logits_professor(x: &[f64; DIM]) -> [f64; 4] {
    let mut z = [0.0; 4];
    for (c, centro) in CENTROS.iter().enumerate() {
        let d2: f64 = (0..DIM).map(|d| (x[d] - centro[d]).powi(2)).sum();
        z[c] = -0.9 * d2;
    }
    z
}

/// Softmax com temperatura: T alto achata (rótulo mais suave), T baixo afia.
pub fn softmax_t(z: &[f64; 4], t: f64) -> [f64; 4] {
    let m = z.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let mut p = [0.0; 4];
    let mut soma = 0.0;
    for i in 0..4 {
        p[i] = ((z[i] - m) / t).exp();
        soma += p[i];
    }
    for v in p.iter_mut() {
        *v /= soma;
    }
    p
}

/// Entropia (nats) de uma distribuição — mede o "quão suave" ela é.
pub fn entropia(p: &[f64; 4]) -> f64 {
    -p.iter()
        .filter(|&&v| v > 0.0)
        .map(|v| v * v.ln())
        .sum::<f64>()
}

/// KL(q ‖ p) em nats.
pub fn kl(q: &[f64; 4], p: &[f64; 4]) -> f64 {
    (0..4)
        .filter(|&i| q[i] > 0.0)
        .map(|i| q[i] * (q[i] / p[i].max(1e-12)).ln())
        .sum()
}

/// Aluno MLP 6→3→4 (tanh).
#[derive(Debug, Clone)]
pub struct Aluno {
    pub w1: [[f64; DIM]; OCULTA],
    pub b1: [f64; OCULTA],
    pub w2: [[f64; OCULTA]; 4],
    pub b2: [f64; 4],
}

impl Aluno {
    pub fn novo(seed: u64) -> Aluno {
        let mut rng = Rng::novo(seed);
        let mut a = Aluno {
            w1: [[0.0; DIM]; OCULTA],
            b1: [0.0; OCULTA],
            w2: [[0.0; OCULTA]; 4],
            b2: [0.0; 4],
        };
        for h in 0..OCULTA {
            for d in 0..DIM {
                a.w1[h][d] = 0.35 * rng.normal();
            }
        }
        for c in 0..4 {
            for h in 0..OCULTA {
                a.w2[c][h] = 0.35 * rng.normal();
            }
        }
        a
    }

    fn oculta(&self, x: &[f64; DIM]) -> [f64; OCULTA] {
        let mut h = [0.0; OCULTA];
        for i in 0..OCULTA {
            let s: f64 = (0..DIM).map(|d| self.w1[i][d] * x[d]).sum::<f64>() + self.b1[i];
            h[i] = s.tanh();
        }
        h
    }

    pub fn logits(&self, x: &[f64; DIM]) -> [f64; 4] {
        let h = self.oculta(x);
        let mut z = [0.0; 4];
        for c in 0..4 {
            z[c] = (0..OCULTA).map(|i| self.w2[c][i] * h[i]).sum::<f64>() + self.b2[c];
        }
        z
    }

    pub fn prever(&self, x: &[f64; DIM]) -> usize {
        let z = self.logits(x);
        (0..4)
            .max_by(|&a, &b| z[a].partial_cmp(&z[b]).unwrap())
            .unwrap()
    }
}

#[derive(Debug, Clone)]
pub struct Ponto {
    pub epoca: usize,
    pub perda: f64,
    pub perda_suave: f64,
    pub perda_dura: f64,
    pub acuracia: f64,
}

#[derive(Debug, Clone)]
pub struct Metricas {
    pub acuracia: f64,
    pub perda_dura: f64,
    pub kl_professor: f64,
}

pub fn avaliar(aluno: &Aluno, dados: &[Amostra]) -> Metricas {
    let mut acertos = 0usize;
    let mut ce = 0.0;
    let mut kl_total = 0.0;
    for a in dados {
        if aluno.prever(&a.x) == a.classe {
            acertos += 1;
        }
        let p = softmax_t(&aluno.logits(&a.x), 1.0);
        ce += -p[a.classe].max(1e-12).ln();
        let q = softmax_t(&logits_professor(&a.x), 1.0);
        kl_total += kl(&q, &p);
    }
    let n = dados.len() as f64;
    Metricas {
        acuracia: acertos as f64 / n,
        perda_dura: ce / n,
        kl_professor: kl_total / n,
    }
}

/// Treina um aluno e devolve a série de convergência (época 0 + cada época).
fn treinar(cfg: &Config, alfa: f64, dados: &[Amostra], validacao: &[Amostra]) -> (Aluno, Vec<Ponto>) {
    let mut aluno = Aluno::novo(cfg.seed.wrapping_add(999));
    let t = cfg.temperatura;
    let n = dados.len() as f64;
    let mut serie = Vec::with_capacity(cfg.epocas + 1);

    let registrar = |aluno: &Aluno, epoca: usize| -> Ponto {
        let (mut suave, mut dura) = (0.0, 0.0);
        for a in dados {
            let z = aluno.logits(&a.x);
            let q = softmax_t(&logits_professor(&a.x), t);
            suave += kl(&q, &softmax_t(&z, t));
            dura += -softmax_t(&z, 1.0)[a.classe].max(1e-12).ln();
        }
        Ponto {
            epoca,
            perda: alfa * t * t * suave / n + (1.0 - alfa) * dura / n,
            perda_suave: suave / n,
            perda_dura: dura / n,
            acuracia: avaliar(aluno, validacao).acuracia,
        }
    };
    serie.push(registrar(&aluno, 0));

    for epoca in 1..=cfg.epocas {
        let mut gw1 = [[0.0; DIM]; OCULTA];
        let mut gb1 = [0.0; OCULTA];
        let mut gw2 = [[0.0; OCULTA]; 4];
        let mut gb2 = [0.0; 4];
        for a in dados {
            let h = aluno.oculta(&a.x);
            let z = aluno.logits(&a.x);
            let p_t = softmax_t(&z, t);
            let q_t = softmax_t(&logits_professor(&a.x), t);
            let p_1 = softmax_t(&z, 1.0);
            // dL/dz = α·T·(p_T − q_T) + (1−α)·(p_1 − onehot)
            let mut dz = [0.0; 4];
            for c in 0..4 {
                let duro = p_1[c] - if c == a.classe { 1.0 } else { 0.0 };
                dz[c] = alfa * t * (p_t[c] - q_t[c]) + (1.0 - alfa) * duro;
            }
            let mut dh = [0.0; OCULTA];
            for c in 0..4 {
                gb2[c] += dz[c];
                for i in 0..OCULTA {
                    gw2[c][i] += dz[c] * h[i];
                    dh[i] += dz[c] * aluno.w2[c][i];
                }
            }
            for i in 0..OCULTA {
                let dpre = dh[i] * (1.0 - h[i] * h[i]);
                gb1[i] += dpre;
                for d in 0..DIM {
                    gw1[i][d] += dpre * a.x[d];
                }
            }
        }
        let passo = cfg.taxa / n;
        for i in 0..OCULTA {
            aluno.b1[i] -= passo * gb1[i];
            for d in 0..DIM {
                aluno.w1[i][d] -= passo * gw1[i][d];
            }
        }
        for c in 0..4 {
            aluno.b2[c] -= passo * gb2[c];
            for i in 0..OCULTA {
                aluno.w2[c][i] -= passo * gw2[c][i];
            }
        }
        serie.push(registrar(&aluno, epoca));
    }
    (aluno, serie)
}

#[derive(Debug, Clone)]
pub struct Resultado {
    pub config: Config,
    pub serie_destilado: Vec<Ponto>,
    pub serie_duro: Vec<Ponto>,
    pub destilado: Metricas,
    pub duro: Metricas,
    pub professor: Metricas,
    /// Exemplo para mostrar rótulos suaves: primeira amostra de validação.
    pub exemplo_classe: usize,
    pub rotulo_professor_t1: [f64; 4],
    pub rotulo_professor_t: [f64; 4],
    pub rotulo_aluno: [f64; 4],
    pub entropia_t1: f64,
    pub entropia_t: f64,
}

/// Roda a destilação completa: aluno destilado (α da config) × gêmeo só-duro.
pub fn destilar(cfg: &Config) -> Resultado {
    let treino = gerar_amostras(cfg.amostras, cfg.seed);
    let validacao = gerar_amostras(120, cfg.seed.wrapping_add(777));
    let (aluno, serie_destilado) = treinar(cfg, cfg.alfa, &treino, &validacao);
    let (gemeo, serie_duro) = treinar(cfg, 0.0, &treino, &validacao);

    // Professor avaliado como se fosse um aluno (teto da simulação).
    let (mut acertos, mut ce) = (0usize, 0.0);
    for a in &validacao {
        let z = logits_professor(&a.x);
        let prev = (0..4).max_by(|&i, &j| z[i].partial_cmp(&z[j]).unwrap()).unwrap();
        if prev == a.classe {
            acertos += 1;
        }
        ce += -softmax_t(&z, 1.0)[a.classe].max(1e-12).ln();
    }
    let professor = Metricas {
        acuracia: acertos as f64 / validacao.len() as f64,
        perda_dura: ce / validacao.len() as f64,
        kl_professor: 0.0,
    };

    let ex = &validacao[0];
    let zp = logits_professor(&ex.x);
    let rotulo_professor_t1 = softmax_t(&zp, 1.0);
    let rotulo_professor_t = softmax_t(&zp, cfg.temperatura);
    Resultado {
        config: cfg.clone(),
        destilado: avaliar(&aluno, &validacao),
        duro: avaliar(&gemeo, &validacao),
        professor,
        serie_destilado,
        serie_duro,
        exemplo_classe: ex.classe,
        rotulo_professor_t1,
        rotulo_professor_t,
        rotulo_aluno: softmax_t(&aluno.logits(&ex.x), 1.0),
        entropia_t1: entropia(&rotulo_professor_t1),
        entropia_t: entropia(&rotulo_professor_t),
    }
}

fn barras(rotulo: &[f64; 4]) -> String {
    let mut s = String::new();
    for c in 0..4 {
        let cheios = (rotulo[c] * 30.0).round() as usize;
        s.push_str(&format!(
            "    {:<8} {:>5}% {}\n",
            CLASSES[c],
            fmt(rotulo[c] * 100.0, 1),
            "█".repeat(cheios)
        ));
    }
    s
}

/// Relatório da demonstração (determinístico, dados sintéticos fixos).
pub fn relatorio_demo() -> String {
    relatorio(&destilar(&Config::default()))
}

pub fn relatorio(r: &Resultado) -> String {
    let c = &r.config;
    let ini = &r.serie_destilado[0];
    let fim = r.serie_destilado.last().unwrap();
    let mut s = String::new();
    s.push_str("ARA 951 · Destilação de Modelos — o alambique do conhecimento\n");
    s.push_str("==============================================================\n");
    s.push_str("SIMULAÇÃO ROTULADA: professor-protótipo e aluno MLP de brinquedo\n");
    s.push_str("sobre dados sintéticos. Não são LLMs reais; a matemática da\n");
    s.push_str("destilação (temperatura, rótulos suaves, KL) é a de verdade.\n\n");
    s.push_str(&format!(
        "Receita: temperatura T={}, alfa={} (peso do rótulo suave), {} épocas,\n",
        fmt(c.temperatura, 1),
        fmt(c.alfa, 2),
        c.epocas
    ));
    s.push_str(&format!(
        "taxa={}, {} amostras de treino, seed={} (determinístico, offline).\n",
        fmt(c.taxa, 2),
        c.amostras,
        c.seed
    ));
    s.push_str(&format!(
        "Escala ilustrativa: professor MLP 6→64→4 teria {} parâmetros;\n",
        PARAMS_PROFESSOR_ILUSTRATIVO
    ));
    s.push_str(&format!(
        "o aluno 6→3→4 tem só {} — é ele que sai do alambique.\n\n",
        PARAMS_ALUNO
    ));
    s.push_str(&format!(
        "Rótulo suave de uma amostra (classe verdadeira: {}):\n",
        CLASSES[r.exemplo_classe]
    ));
    s.push_str(&format!(
        "  professor em T=1 (entropia {} nats) — quase um rótulo duro:\n{}",
        fmt(r.entropia_t1, 3),
        barras(&r.rotulo_professor_t1)
    ));
    s.push_str(&format!(
        "  professor em T={} (entropia {} nats) — o \"conhecimento escuro\"\n  de quais classes se parecem aparece:\n{}",
        fmt(c.temperatura, 1),
        fmt(r.entropia_t, 3),
        barras(&r.rotulo_professor_t)
    ));
    s.push_str(&format!(
        "  aluno destilado, depois do treino (T=1):\n{}\n",
        barras(&r.rotulo_aluno)
    ));
    s.push_str("Convergência do aluno destilado (perda total da receita):\n");
    for p in r.serie_destilado.iter().step_by(20) {
        s.push_str(&format!(
            "  época {:>3}: perda {} (suave {} · dura {}) · acurácia val. {}%\n",
            p.epoca,
            fmt(p.perda, 4),
            fmt(p.perda_suave, 4),
            fmt(p.perda_dura, 4),
            fmt(p.acuracia * 100.0, 1)
        ));
    }
    if fim.epoca % 20 != 0 {
        s.push_str(&format!(
            "  época {:>3}: perda {} (suave {} · dura {}) · acurácia val. {}%\n",
            fim.epoca,
            fmt(fim.perda, 4),
            fmt(fim.perda_suave, 4),
            fmt(fim.perda_dura, 4),
            fmt(fim.acuracia * 100.0, 1)
        ));
    }
    s.push_str(&format!(
        "\nA perda caiu de {} para {} em {} épocas.\n\n",
        fmt(ini.perda, 4),
        fmt(fim.perda, 4),
        c.epocas
    ));
    s.push_str("Placar final na validação (120 amostras sintéticas novas):\n");
    s.push_str(&format!(
        "  professor (teto)      acurácia {}% · perda dura {}\n",
        fmt(r.professor.acuracia * 100.0, 1),
        fmt(r.professor.perda_dura, 4)
    ));
    s.push_str(&format!(
        "  aluno destilado       acurácia {}% · perda dura {} · KL p/ professor {}\n",
        fmt(r.destilado.acuracia * 100.0, 1),
        fmt(r.destilado.perda_dura, 4),
        fmt(r.destilado.kl_professor, 4)
    ));
    s.push_str(&format!(
        "  aluno só rótulo duro  acurácia {}% · perda dura {} · KL p/ professor {}\n",
        fmt(r.duro.acuracia * 100.0, 1),
        fmt(r.duro.perda_dura, 4),
        fmt(r.duro.kl_professor, 4)
    ));
    s.push_str(
        "\nLeitura: o rótulo suave ensina também as semelhanças entre classes,\n\
         então o destilado imita a distribuição do professor (KL menor)\n\
         mesmo sendo minúsculo. Rode `ara951 serve` e mexa na temperatura\n\
         do alambique em http://127.0.0.1:9510/ — tudo local, sem rede.\n",
    );
    s
}
