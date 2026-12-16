# Changelog — ARA 951 · Destilação de Modelos

## 1.0.0 — 2026-12-16

- Primeira versão: destilação de modelos **simulada e rotulada** em Rust
  (só stdlib, sem crates externas), família 9xx Inteligência & Pesquisa.
  Professor-protótipo e aluno MLP 6→3→4 de brinquedo sobre dados sintéticos
  (não são LLMs reais); a matemática é a de Hinton et al. (2015).
- Núcleo: softmax com temperatura, rótulos suaves e entropia, perda
  combinada `α·T²·KL + (1−α)·CE`, backprop à mão, gradiente descendente em
  lote cheio, comparação justa contra aluno gêmeo só-rótulo-duro, série de
  convergência época a época. Determinístico (xorshift64, seed da receita).
- Demo (T=3, alfa=0,70, 120 épocas): perda 6,2433 → 0,1900; validação —
  professor 100,0%, destilado 98,3% (KL 0,0263), só duro 99,2% (KL 0,0412).
- CLI: `demo`, `destilar [config.json]`, `grafico`, `serve`,
  `--version`/`--help`; receita JSON validada com erros em português.
- Alambique de cobre interativo em `127.0.0.1:9510`: caldeira do professor,
  capitel, pescoço de cisne, serpentina no barril, gota pingando no frasco
  do aluno, fogo tremulando; sliders de temperatura/alfa/épocas redesenham
  curva e rótulos via API.
- API JSON local: `/api/health`, `/api/demo`, `POST /api/destilar`
  (200/400/404/405).
- `assets/grafico.svg` gerado pelo próprio código e conferido byte a byte
  no CI; `demo.gif` (12 quadros) e `print.png` (820×460) gerados com PIL
  (`tools/make_assets.py`) com os valores reais da demo.
- 17 testes de integração (núcleo, demo, API, gráfico, página offline).
