//! `assets/grafico.svg`: curva de convergência desenhada pelo próprio
//! código (determinística byte a byte; `make check` faz o diff).
//! Papel de caderno de destilaria, tinta cobre e carvão.

use crate::destilacao::{destilar, fmt, Config, Ponto};

fn escapar(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn caminho(serie: &[Ponto], x0: f64, y0: f64, w: f64, h: f64, max_ep: f64, max_perda: f64, suave: bool) -> String {
    let mut d = String::new();
    for (i, p) in serie.iter().enumerate() {
        let x = x0 + w * p.epoca as f64 / max_ep;
        let v = if suave { p.perda_suave } else { p.perda_dura };
        let y = y0 + h - h * (v / max_perda).min(1.0);
        d.push_str(&format!("{}{:.1},{:.1}", if i == 0 { "M" } else { " L" }, x, y));
    }
    d
}

pub fn grafico_svg() -> String {
    let r = destilar(&Config::default());
    let (x0, y0, w, h) = (90.0, 70.0, 640.0, 330.0);
    let max_ep = r.config.epocas as f64;
    let max_perda = r
        .serie_destilado
        .iter()
        .chain(r.serie_duro.iter())
        .map(|p| p.perda_dura.max(p.perda_suave))
        .fold(0.0f64, f64::max)
        * 1.05;
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"500\" viewBox=\"0 0 820 500\">\n");
    s.push_str("<rect width=\"820\" height=\"500\" fill=\"#f3e7cf\"/>\n");
    // pautas do caderno
    for i in 0..12 {
        let y = 40 + i * 40;
        s.push_str(&format!(
            "<line x1=\"24\" y1=\"{y}\" x2=\"796\" y2=\"{y}\" stroke=\"#e0cda3\" stroke-width=\"1\"/>\n"
        ));
    }
    s.push_str("<text x=\"90\" y=\"42\" font-family=\"Georgia,serif\" font-size=\"24\" fill=\"#5b3418\">ARA 951 · convergência da destilação (simulação)</text>\n");
    // eixos
    s.push_str(&format!(
        "<line x1=\"{x0}\" y1=\"{y0}\" x2=\"{x0}\" y2=\"{}\" stroke=\"#5b3418\" stroke-width=\"2\"/>\n",
        y0 + h
    ));
    s.push_str(&format!(
        "<line x1=\"{x0}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#5b3418\" stroke-width=\"2\"/>\n",
        y0 + h,
        x0 + w,
        y0 + h
    ));
    for i in 0..=4 {
        let v = max_perda * i as f64 / 4.0;
        let y = y0 + h - h * i as f64 / 4.0;
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{:.1}\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#7a5230\" text-anchor=\"end\">{}</text>\n",
            x0 - 8.0,
            y + 4.0,
            fmt(v, 2)
        ));
        let ep = (max_ep * i as f64 / 4.0) as usize;
        let x = x0 + w * i as f64 / 4.0;
        s.push_str(&format!(
            "<text x=\"{x:.1}\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#7a5230\" text-anchor=\"middle\">{ep}</text>\n",
            y0 + h + 22.0
        ));
    }
    // curvas: perda dura do destilado (cobre), do só-duro (carvão tracejado),
    // perda suave do destilado (verde-azulado da serpentina)
    s.push_str(&format!(
        "<path d=\"{}\" fill=\"none\" stroke=\"#b87333\" stroke-width=\"3\"/>\n",
        caminho(&r.serie_destilado, x0, y0, w, h, max_ep, max_perda, false)
    ));
    s.push_str(&format!(
        "<path d=\"{}\" fill=\"none\" stroke=\"#3d3d3d\" stroke-width=\"2.5\" stroke-dasharray=\"7 5\"/>\n",
        caminho(&r.serie_duro, x0, y0, w, h, max_ep, max_perda, false)
    ));
    s.push_str(&format!(
        "<path d=\"{}\" fill=\"none\" stroke=\"#2e7d74\" stroke-width=\"2.5\"/>\n",
        caminho(&r.serie_destilado, x0, y0, w, h, max_ep, max_perda, true)
    ));
    let legenda = [
        ("#b87333", "perda dura — aluno destilado"),
        ("#3d3d3d", "perda dura — aluno só rótulo duro"),
        ("#2e7d74", "perda suave KL — aluno destilado"),
    ];
    for (i, (cor, texto)) in legenda.iter().enumerate() {
        let y = 448.0 + i as f64 * 20.0;
        s.push_str(&format!(
            "<line x1=\"90\" y1=\"{y:.0}\" x2=\"126\" y2=\"{y:.0}\" stroke=\"{cor}\" stroke-width=\"3\"/>\n<text x=\"134\" y=\"{:.0}\" font-family=\"Georgia,serif\" font-size=\"14\" fill=\"#5b3418\">{}</text>\n",
            y + 4.0,
            escapar(texto)
        ));
    }
    s.push_str(&format!(
        "<text x=\"730\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#7a5230\" text-anchor=\"end\">épocas (T={}, alfa={})</text>\n",
        y0 + h + 22.0,
        fmt(r.config.temperatura, 1),
        fmt(r.config.alfa, 2)
    ));
    s.push_str("</svg>\n");
    s
}
