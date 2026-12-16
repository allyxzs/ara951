#!/usr/bin/env python3
"""Gera assets/print.png (820x460) e assets/demo.gif (12 quadros) com PIL.

Desenha o alambique de cobre da interface: caldeira do professor, capitel,
pescoço de cisne, serpentina no barril, gota pingando no frasco do aluno,
fogo tremulando — e, ao lado, o quadro com rótulos suaves e a convergência
(valores reais da demo: T=3, alfa=0,70, 120 épocas).
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ASSETS = os.path.join(RAIZ, "assets")

PAPEL = (243, 231, 207)
PAPEL_CLARO = (251, 242, 221)
COBRE = (184, 115, 51)
COBRE_CLARO = (224, 163, 92)
COBRE_ESCURO = (124, 74, 30)
MARROM = (91, 52, 24)
MADEIRA = (110, 74, 38)
MADEIRA_ESCURA = (76, 51, 25)
VERDE = (46, 125, 116)
VERDE_CLARO = (87, 179, 166)
FOGO = (224, 106, 30)
FOGO_CLARO = (244, 185, 66)
CARVAO = (61, 61, 61)


def fonte(tamanho, negrito=False):
    nomes = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf" if negrito
        else "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito
        else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]
    for nome in nomes:
        if os.path.exists(nome):
            return ImageFont.truetype(nome, tamanho)
    return ImageFont.load_default()


def alambique(d, ox, oy, escala, quadro=0):
    """Desenha o alambique com origem (ox,oy); quadro anima fogo/gota/nível."""
    def P(x, y):
        return (ox + x * escala, oy + y * escala)

    def caixa(x1, y1, x2, y2):
        return [P(x1, y1), P(x2, y2)]

    # barril da serpentina
    d.rounded_rectangle(caixa(262, 238, 346, 356), radius=int(10 * escala), fill=(122, 82, 48))
    for y in (262, 322):
        d.rectangle(caixa(262, y, 346, y + 8), fill=MADEIRA_ESCURA)
    pontos = []
    for i in range(61):
        t = i / 60
        pontos.append(P(304 + 20 * math.sin(t * math.pi * 6), 246 + t * 96))
    d.line(pontos, fill=COBRE_CLARO, width=max(2, int(7 * escala)))
    # pescoço de cisne
    pontos = []
    for i in range(41):
        t = i / 40
        x = (1 - t) ** 2 * 168 + 2 * (1 - t) * t * 292 + t * t * 304
        y = (1 - t) ** 2 * 96 + 2 * (1 - t) * t * 96 + t * t * 240
        pontos.append(P(x, y))
    d.line(pontos, fill=COBRE, width=max(3, int(15 * escala)))
    d.line(pontos, fill=COBRE_CLARO, width=max(2, int(5 * escala)))
    # capitel (cebola)
    d.pieslice(caixa(92, 78, 208, 212), start=180, end=360, fill=(196, 124, 61))
    d.rectangle(caixa(92, 140, 208, 198), fill=(196, 124, 61))
    d.arc(caixa(104, 92, 196, 208), start=180, end=290, fill=(238, 192, 136),
          width=max(2, int(7 * escala)))
    d.ellipse(caixa(140, 68, 160, 88), fill=(138, 77, 28))
    # caldeira
    d.pieslice(caixa(58, 196, 242, 380), start=0, end=180, fill=COBRE)
    d.rectangle(caixa(58, 250, 242, 288), fill=COBRE)
    d.pieslice(caixa(58, 196, 242, 300), start=180, end=360, fill=COBRE)
    d.arc(caixa(76, 214, 224, 368), start=110, end=200, fill=(238, 192, 136),
          width=max(2, int(9 * escala)))
    d.ellipse(caixa(88, 190, 212, 214), fill=COBRE_CLARO)
    d.ellipse(caixa(88, 186, 212, 208), fill=(138, 77, 28))
    for x, y in [(92, 300), (118, 326), (150, 334), (182, 326), (208, 300),
                 (104, 238), (196, 238)]:
        r = 4 * escala
        cx, cy = P(x, y)
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=COBRE_ESCURO)
    d.text(P(150, 272), "PROFESSOR", font=fonte(int(17 * escala), True),
           fill=MARROM, anchor="mm")
    d.text(P(150, 294), "modelo grande", font=fonte(int(12 * escala)),
           fill=MARROM, anchor="mm")
    # vapor
    desloc = 4 * math.sin(quadro / 11 * math.pi * 2)
    for x in (120, 186):
        pts = [P(x + 6 * math.sin((i / 8) * math.pi), 66 - i * 3 + desloc) for i in range(9)]
        d.line(pts, fill=PAPEL, width=max(2, int(4 * escala)))
    # saída, gota e frasco do aluno
    d.line([P(304, 356), P(304, 372)], fill=COBRE_CLARO, width=max(2, int(8 * escala)))
    queda = (quadro % 12) / 11
    gy = 378 + queda * 20
    if queda < 0.92:
        d.ellipse(caixa(298, gy, 310, gy + 14), fill=VERDE_CLARO)
    d.polygon([P(284, 402), P(324, 402), P(328, 424), P(280, 424)],
              fill=(207, 232, 226), outline=VERDE)
    nivel = 4 + quadro * 1.1
    d.rectangle(caixa(283, 424 - nivel, 325, 422), fill=VERDE_CLARO)
    # fogo tremulando
    tremor = 3 * math.sin(quadro * 1.7)
    chamas = [(96, 404), (110, 372 + tremor), (128, 386), (140, 362 - tremor),
              (152, 388), (166, 370 + tremor), (178, 392), (190, 376 - tremor),
              (200, 390), (206, 404)]
    d.polygon([P(x, y) for x, y in chamas], fill=FOGO)
    chamas2 = [(118, 404), (128, 384 - tremor), (140, 392), (150, 376 + tremor),
               (160, 392), (172, 386), (182, 404)]
    d.polygon([P(x, y) for x, y in chamas2], fill=FOGO_CLARO)
    d.rounded_rectangle(caixa(70, 404, 230, 414), radius=int(4 * escala), fill=MADEIRA_ESCURA)


def fundo(d, w, h):
    for x in range(0, w, 122):
        d.rectangle([x, 0, x + 118, h], fill=MADEIRA)
        d.rectangle([x + 118, 0, x + 122, h], fill=(101, 66, 31))


def quadro_print():
    img = Image.new("RGB", (820, 460), MADEIRA)
    d = ImageDraw.Draw(img)
    fundo(d, 820, 460)
    d.rounded_rectangle([14, 14, 806, 446], radius=8, fill=PAPEL, outline=MARROM, width=3)
    d.text((34, 28), "ARA 951 · Destilação de Modelos", font=fonte(26, True), fill=MARROM)
    d.text((34, 62), "O professor ferve na caldeira; o aluno pinga no frasco.",
           font=fonte(15), fill=(138, 90, 43))
    # fornalha com o alambique
    d.rounded_rectangle([30, 92, 356, 432], radius=8, fill=(46, 28, 14))
    alambique(d, 34, 98, 0.72, quadro=5)
    d.text((193, 420), "ALAMBIQUE Nº 951 · COBRE & PACIÊNCIA", font=fonte(11),
           fill=(232, 201, 143), anchor="mm")
    # quadro da direita: rótulos suaves + placar
    x = 378
    d.rounded_rectangle([x, 92, 788, 432], radius=8, fill=PAPEL_CLARO, outline=(217, 190, 140), width=2)
    d.text((x + 18, 106), "Rótulo do professor (amostra: gato)", font=fonte(16, True), fill=MARROM)
    rotulos = [("gato", 0.679), ("cão", 0.320), ("pássaro", 0.001), ("peixe", 0.0)]
    y = 138
    d.text((x + 18, y), "em T=3,0 — o conhecimento escuro aparece:", font=fonte(13), fill=(122, 82, 48))
    for nome, v in rotulos:
        y += 24
        d.text((x + 18, y), nome, font=fonte(13), fill=MARROM)
        d.rounded_rectangle([x + 92, y + 1, x + 92 + 240, y + 15], radius=7, fill=(232, 213, 174))
        if v > 0.005:
            d.rounded_rectangle([x + 92, y + 1, x + 92 + 240 * v, y + 15], radius=7, fill=COBRE)
        d.text((x + 342, y), f"{v * 100:.1f}%".replace(".", ","), font=fonte(13), fill=MARROM)
    y += 38
    d.text((x + 18, y), "Placar na validação (120 amostras):", font=fonte(16, True), fill=MARROM)
    linhas = [
        ("professor (teto)", "100,0%", MARROM),
        ("aluno destilado (37 parâmetros)", "98,3%", COBRE_ESCURO),
        ("aluno só rótulo duro", "99,2%", CARVAO),
    ]
    for nome, valor, cor in linhas:
        y += 26
        d.text((x + 18, y), nome, font=fonte(14), fill=cor)
        d.text((x + 392, y), valor, font=fonte(16, True), fill=cor, anchor="ra")
    y += 32
    d.text((x + 18, y), "KL p/ professor: destilado 0,0263 · só duro 0,0412",
           font=fonte(13), fill=VERDE)
    y += 24
    d.text((x + 18, y), "simulação rotulada — não são LLMs reais",
           font=fonte(13), fill=(160, 44, 26))
    return img


def quadro_gif(quadro):
    img = Image.new("RGB", (820, 460), MADEIRA)
    d = ImageDraw.Draw(img)
    fundo(d, 820, 460)
    d.rounded_rectangle([14, 14, 806, 446], radius=8, fill=PAPEL, outline=MARROM, width=3)
    d.text((34, 28), "ARA 951 · destilando gota a gota", font=fonte(26, True), fill=MARROM)
    d.text((34, 62), f"época {quadro * 11} de 120 · T=3,0 · alfa=0,70",
           font=fonte(15), fill=(138, 90, 43))
    d.rounded_rectangle([30, 92, 356, 432], radius=8, fill=(46, 28, 14))
    alambique(d, 34, 98, 0.72, quadro=quadro)
    # curva de convergência se desenhando (valores reais da demo, época a época)
    perdas = [1.2782, 0.62, 0.34, 0.21, 0.15, 0.1219, 0.10, 0.089, 0.0805,
              0.072, 0.0644, 0.0555]
    x0, y0, w, h = 420, 130, 340, 230
    d.rounded_rectangle([396, 92, 788, 432], radius=8, fill=PAPEL_CLARO,
                        outline=(217, 190, 140), width=2)
    d.text((414, 106), "perda dura do aluno destilado", font=fonte(15, True), fill=MARROM)
    d.line([x0, y0, x0, y0 + h], fill=MARROM, width=2)
    d.line([x0, y0 + h, x0 + w, y0 + h], fill=MARROM, width=2)
    pontos = []
    for i in range(quadro + 1):
        px = x0 + w * i / 11
        py = y0 + h - h * min(1.0, perdas[i] / 1.35)
        pontos.append((px, py))
    if len(pontos) > 1:
        d.line(pontos, fill=COBRE, width=4)
    for px, py in pontos:
        d.ellipse([px - 4, py - 4, px + 4, py + 4], fill=COBRE_ESCURO)
    acuracia = [40.0, 71.0, 86.0, 93.0, 96.0, 97.5, 97.5, 98.0, 98.3, 97.5, 97.5, 98.3][quadro]
    d.text((414, 384), f"acurácia de validação: {acuracia:.1f}%".replace(".", ","),
           font=fonte(17, True), fill=VERDE)
    d.text((414, 410), "simulação rotulada · tudo local", font=fonte(13), fill=(122, 82, 48))
    return img


def main():
    os.makedirs(ASSETS, exist_ok=True)
    quadro_print().save(os.path.join(ASSETS, "print.png"))
    quadros = [quadro_gif(i) for i in range(12)]
    quadros[0].save(
        os.path.join(ASSETS, "demo.gif"),
        save_all=True,
        append_images=quadros[1:],
        duration=420,
        loop=0,
    )
    print("assets/print.png e assets/demo.gif gerados (820x460, 12 quadros)")


if __name__ == "__main__":
    main()
