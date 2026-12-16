# ARA 951 · Destilação de Modelos

![Demonstração do ARA 951 destilando gota a gota](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="Logo do ARA 951: alambique de cobre">

> **O professor ferve na caldeira; o aluno pinga, gota a gota, no frasco.**
> Modelos grandes ensinando modelos leves — temperatura, rótulos suaves e
> perda comparada ao rótulo duro, num alambique de cobre 100% local.

## ⚠️ Simulação rotulada — leia antes

Isto é uma **simulação didática**, não destilação de LLMs de verdade:

- O "professor" é um **classificador de protótipos de brinquedo** (4 centros
  em 6 dimensões) e o "aluno" é uma **redezinha MLP 6→3→4** sobre **dados
  sintéticos** (gato, cão, pássaro, peixe). Não são LLMs reais, nenhum peso
  é baixado e nada roda em GPU.
- O que **é** de verdade: a matemática da destilação de Hinton et al. (2015)
  — softmax com temperatura, rótulos suaves, perda
  `α·T²·KL(professor‖aluno) + (1−α)·CE(aluno, rótulo duro)`, backprop e
  gradiente descendente escritos à mão, e a comparação justa contra um aluno
  gêmeo treinado só com rótulo duro (mesma inicialização, mesmos dados).

## O que faz

- **Professor gera rótulos suaves**: em `T=1` ele é quase um rótulo duro
  ("gato, 90,5%"); em `T=3` a distribuição achata ("gato 67,9%, cão 32,0%")
  e revela o *conhecimento escuro* — quais classes se parecem.
- **Aluno leve aprende** com a perda combinada: `alfa` pesa o rótulo suave,
  o resto é entropia cruzada com a classe verdadeira.
- **Comparação honesta**: o mesmo aluno, sem destilação (`alfa=0`), treina ao
  lado. Na demo o destilado imita melhor a distribuição do professor
  (KL 0,0263 contra 0,0412) e tem perda dura menor (0,0332 contra 0,0702),
  mesmo com acurácia um fio menor (98,3% contra 99,2%) — destilação ensina
  *distribuição*, não só o palpite final.
- **Gráfico de convergência** época a época (perda suave, perda dura,
  acurácia de validação), na CLI, no `assets/grafico.svg` e na página.
- **Alambique interativo** em `127.0.0.1:9510`: caldeira de cobre do
  professor, pescoço de cisne, serpentina no barril, gota pingando no frasco
  do aluno e fogo tremulando. Mexa na temperatura, no alfa e nas épocas e
  destile de novo — a curva e os rótulos se redesenham com a resposta da API.

![Print da interface do alambique](assets/print.png)

## Demonstração (saída real, conferida)

```text
$ ./bin/ara951 demo
ARA 951 · Destilação de Modelos — o alambique do conhecimento
==============================================================
SIMULAÇÃO ROTULADA: professor-protótipo e aluno MLP de brinquedo
sobre dados sintéticos. Não são LLMs reais; a matemática da
destilação (temperatura, rótulos suaves, KL) é a de verdade.

Receita: temperatura T=3,0, alfa=0,70 (peso do rótulo suave), 120 épocas,
taxa=0,40, 160 amostras de treino, seed=951 (determinístico, offline).
Escala ilustrativa: professor MLP 6→64→4 teria 708 parâmetros;
o aluno 6→3→4 tem só 37 — é ele que sai do alambique.

Rótulo suave de uma amostra (classe verdadeira: gato):
  professor em T=1 (entropia 0,313 nats) — quase um rótulo duro:
    gato      90,5% ███████████████████████████
    cão        9,5% ███
    pássaro    0,0% 
    peixe      0,0% 
  professor em T=3,0 (entropia 0,634 nats) — o "conhecimento escuro"
  de quais classes se parecem aparece:
    gato      67,9% ████████████████████
    cão       32,0% ██████████
    pássaro    0,1% 
    peixe      0,0% 
  aluno destilado, depois do treino (T=1):
    gato      97,8% █████████████████████████████
    cão        2,2% █
    pássaro    0,0% 
    peixe      0,0% 

Convergência do aluno destilado (perda total da receita):
  época   0: perda 6,2433 (suave 0,9301 · dura 1,2782) · acurácia val. 40,0%
  época  20: perda 1,1124 (suave 0,1708 · dura 0,1219) · acurácia val. 97,5%
  época  40: perda 0,4829 (suave 0,0728 · dura 0,0805) · acurácia val. 98,3%
  época  60: perda 0,3215 (suave 0,0477 · dura 0,0705) · acurácia val. 97,5%
  época  80: perda 0,2538 (suave 0,0372 · dura 0,0644) · acurácia val. 97,5%
  época 100: perda 0,2158 (suave 0,0314 · dura 0,0595) · acurácia val. 98,3%
  época 120: perda 0,1900 (suave 0,0275 · dura 0,0555) · acurácia val. 98,3%

A perda caiu de 6,2433 para 0,1900 em 120 épocas.

Placar final na validação (120 amostras sintéticas novas):
  professor (teto)      acurácia 100,0% · perda dura 0,0268
  aluno destilado       acurácia 98,3% · perda dura 0,0332 · KL p/ professor 0,0263
  aluno só rótulo duro  acurácia 99,2% · perda dura 0,0702 · KL p/ professor 0,0412
```

## Gráfico de convergência

Gerado pelo próprio código (`./bin/ara951 grafico`), determinístico byte a
byte e conferido com `diff` no `make check` e no CI:

![Curva de convergência da destilação](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust (cargo) — **zero crates externas**, só a stdlib.

```sh
./bin/ara951 demo                          # demonstração determinística
./bin/ara951 destilar exemplo/config.json  # sua receita
./bin/ara951 grafico assets/grafico.svg    # curva de convergência em SVG
./bin/ara951 serve                         # alambique em http://127.0.0.1:9510/
./bin/ara951 --help
make check                                 # testes + diff do gráfico
```

A receita é um JSON simples (todos os campos opcionais; veja
[`exemplo/config.json`](exemplo/config.json)):

```json
{"temperatura": 3.0, "alfa": 0.7, "epocas": 120, "taxa": 0.4, "amostras": 160, "seed": 951}
```

| Campo | Faixa | Significado |
|---|---|---|
| `temperatura` | 0,5–10 | achata o rótulo do professor (T alto = mais suave) |
| `alfa` | 0–1 | peso da perda suave; o resto é rótulo duro |
| `epocas` | 1–1000 | épocas de gradiente descendente em lote cheio |
| `taxa` | 0,01–2 | taxa de aprendizado |
| `amostras` | 20–2000 | amostras sintéticas de treino |
| `seed` | inteiro | semente do PRNG (mesma seed = mesmo resultado) |

## API local (JSON)

Com `./bin/ara951 serve` no ar (só `127.0.0.1:9510`):

| Rota | Descrição |
|---|---|
| `GET /` | o alambique interativo |
| `GET /api/health` | `{"ok":true,"agente":"ara951","porta":9510}` |
| `GET /api/demo` | resultado completo da demo (séries, placar, rótulos) |
| `POST /api/destilar` | corpo = receita JSON; devolve o mesmo formato da demo |

Receita fora da faixa responde `400` com o motivo em português; rota
desconhecida, `404`; método errado, `405`.

## Testes

```sh
cargo test   # 17 testes de integração
```

Cobrem softmax com temperatura e entropia, KL, protótipos do professor,
determinismo das amostras, convergência, KL do destilado menor que a do
só-duro, `alfa=0` igualando o gêmeo, validação da receita, gráfico
determinístico e a API inteira (health/demo/POST/404/405/página offline).

## Privacidade

100% local e privado, como toda a família ARA: servidor só em `127.0.0.1`,
sem rede externa, sem CDN, sem contas, sem telemetria, sem baixar modelo
nenhum. Os dados são sintéticos e gerados na sua máquina a partir da seed.

## Estrutura

```text
src/destilacao.rs  núcleo: protótipos, softmax/T, KL, MLP, treino, relatório
src/grafico.rs     curva de convergência em SVG (determinística)
src/json.rs        JSON à mão (serialização + leitura de números)
src/web.rs         servidor std TcpListener + alambique de cobre
src/main.rs        CLI: demo, destilar, grafico, serve
tests/             17 testes de integração
tools/             make_assets.py (print.png + demo.gif com PIL)
assets/            logo.svg, print.png, demo.gif, grafico.svg
exemplo/           config.json de exemplo
```

Família **9xx · Inteligência & Pesquisa** dos agentes ARA.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
