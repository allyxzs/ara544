#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) do ARA 544 com PIL.

Desenha o mesmo objeto da interface: porta de geladeira verde-menta com
alça, ímãs coloridos e bilhetes tortinhos. No GIF, os ímãs de letras vão
sendo presos um a um e os bilhetes aparecem (12 quadros).
"""
import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parents[1]
SANS = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
SANS_B = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
CORES = [(217, 95, 75), (233, 180, 76), (91, 142, 125), (74, 111, 165),
         (155, 93, 229), (239, 122, 160)]
LETRAS = "FAMILIA544"


def fonte(caminho, tamanho):
    return ImageFont.truetype(caminho, tamanho)


def bilhete(img, caixa, titulo, linhas, angulo, fundo=(255, 253, 242)):
    x0, y0, x1, y1 = caixa
    papel = Image.new("RGBA", (x1 - x0 + 30, y1 - y0 + 30), (0, 0, 0, 0))
    d = ImageDraw.Draw(papel)
    d.rectangle([15, 15, x1 - x0 + 15, y1 - y0 + 15], fill=fundo + (255,))
    d.ellipse([ (x1 - x0) // 2 + 2, 2, (x1 - x0) // 2 + 28, 28], fill=(233, 180, 76, 255))
    d.text((28, 34), titulo, font=fonte(SANS_B, 16), fill=(51, 81, 74))
    for i, linha in enumerate(linhas):
        d.text((28, 62 + i * 23), linha, font=fonte(SANS, 14.5), fill=(70, 95, 86))
    papel = papel.rotate(angulo, expand=True, resample=Image.BICUBIC)
    img.paste(papel, (x0 - 15, y0 - 15), papel)


def cena(progresso: float) -> Image.Image:
    img = Image.new("RGB", (820, 460), (138, 111, 85))
    d = ImageDraw.Draw(img)
    for x in range(0, 820, 92):
        d.line([x, 0, x, 460], fill=(132, 106, 80), width=2)
    d.rounded_rectangle([60, 22, 760, 442], radius=26, fill=(169, 202, 190),
                        outline=(95, 132, 116), width=3)
    d.rounded_rectangle([716, 120, 730, 330], radius=7, fill=(215, 232, 223))
    d.text((100, 52), "Quadro da geladeira", font=fonte(SANS_B, 27), fill=(51, 81, 74))
    d.text((100, 88), "ARA 544 · Família — agenda, tarefas e memórias",
           font=fonte(SANS, 15), fill=(76, 111, 99))
    quantos = round(len(LETRAS) * min(1.0, progresso * 1.6))
    for i in range(quantos):
        x = 104 + i * 46
        y = 122 + round(4 * math.sin(i * 1.7 + progresso * 9))
        d.ellipse([x, y, x + 38, y + 38], fill=CORES[i % len(CORES)])
        d.text((x + 19, y + 19), LETRAS[i], font=fonte(SANS_B, 18),
               fill=(255, 255, 255), anchor="mm")
    if progresso > 0.25:
        bilhete(img, (100, 196, 386, 404), "Tarefas da casa", [
            "✓ Lavar a louça — Ana        2 pts",
            "✓ Fazer a feira — Ana        3 pts",
            "○ Limpar o banheiro — Bruno  3 pts",
            "○ Lavar o carro — Bruno      2 pts",
            "Placar: Ana 8 · Bruno 3 ·",
            "Clara 3 · Davi 1  (7/10 feitas)",
        ], 1.4)
    if progresso > 0.5:
        bilhete(img, (420, 196, 690, 300), "Não esquecer!", [
            "Aniversário do Davi em 3 dias",
            "Aniversário do Bruno em 10 dias",
            "3 tarefas abertas (7 pontos)",
        ], -1.6, fundo=(255, 233, 168))
    if progresso > 0.75:
        bilhete(img, (420, 322, 690, 404), "Memória no ímã", [
            "06/12 — Montamos a árvore",
            "de Natal ouvindo vinil",
        ], 1.2)
    return img


def main():
    assets = RAIZ / "assets"
    assets.mkdir(exist_ok=True)
    cena(1.0).save(assets / "print.png")
    quadros = [cena(i / 11) for i in range(12)]
    quadros[0].save(assets / "demo.gif", save_all=True, append_images=quadros[1:],
                    duration=420, loop=0)
    print("assets/print.png e assets/demo.gif gerados (820x460, 12 quadros)")


if __name__ == "__main__":
    main()
