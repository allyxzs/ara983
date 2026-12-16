#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (PIL): torre de vigia com sirene
e mapa de risco quadriculado; no GIF a sirene pulsa e o mapa acende."""
import os
from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
W, H = 960, 600
CORES = {"v": (168, 198, 134), "a": (232, 197, 71),
         "l": (224, 122, 44), "r": (192, 57, 43)}
PADRAO = "vvaallrrlaavvlaarrvvavvlaavvvv"

def fonte(tam, negrito=False):
    p = ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito
         else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
    return ImageFont.truetype(p, tam) if os.path.exists(p) else ImageFont.load_default()

def quadro(pulso, texto):
    img = Image.new("RGB", (W, H), (242, 200, 148))
    d = ImageDraw.Draw(img)
    d.rectangle([0, 470, W, H], fill=(201, 168, 118))
    # torre de vigia
    cx = 250
    r = 34 + pulso * 8
    d.ellipse([cx - r, 150 - r, cx + r, 150 + r], fill=(192, 57, 43))
    d.ellipse([cx - 15, 135, cx + 15, 165], fill=(247, 239, 228))
    d.rectangle([cx - 105, 196, cx + 105, 258], fill=(138, 90, 51), outline=(93, 61, 32), width=5)
    d.text((cx, 208), "TORRE DE VIGIA", font=fonte(24, True), fill=(255, 243, 214), anchor="ma")
    for x0, x1 in [(cx - 88, cx - 128), (cx + 88, cx + 128)]:
        d.line([x0, 258, x1, 500], fill=(93, 61, 32), width=11)
    for y in (320, 392, 464):
        d.line([cx - 104, y, cx + 104, y], fill=(138, 90, 51), width=9)
    d.line([cx - 104, 320, cx + 104, 464], fill=(93, 61, 32), width=7)
    d.line([cx + 104, 320, cx - 104, 464], fill=(93, 61, 32), width=7)
    # mapa de risco
    mx, my, cel = 520, 168, 58
    d.rectangle([mx - 16, my - 48, mx + 6 * cel + 16, my + 5 * cel + 16],
                fill=(247, 239, 228), outline=(93, 61, 32), width=5)
    d.text((mx + 3 * cel, my - 40), "MAPA DE RISCO (ficticio)",
           font=fonte(23, True), fill=(51, 36, 26), anchor="ma")
    for i, c in enumerate(PADRAO):
        x, y = mx + (i % 6) * cel, my + (i // 6) * cel
        cor = CORES[c]
        if c == "r" and pulso % 2 == 0:
            cor = (232, 90, 70)
        d.rounded_rectangle([x + 3, y + 3, x + cel - 3, y + cel - 3], 7, fill=cor)
    d.rectangle([0, 0, W, 86], fill=(255, 250, 240))
    d.text((28, 14), "ARA 983 — Previsão de Desastres", font=fonte(34, True), fill=(51, 36, 26))
    d.text((28, 54), "SIMULAÇÃO rotulada · sinais fictícios · NÃO é alerta oficial (193/199)",
           font=fonte(19), fill=(122, 101, 82))
    d.rounded_rectangle([262, 528, 698, 580], 12, fill=(176, 58, 46))
    d.text((480, 541), texto, font=fonte(24, True), fill=(255, 255, 255), anchor="ma")
    return img

def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    quadro(1, "ALERTA VERMELHO simulado: enchente").save(
        os.path.join(RAIZ, "assets", "print.png"))
    quadros = [quadro(p, f"sirene da torre… pulso {p + 1}") for p in range(6)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=200, loop=0)
    print("assets gerados: print.png, demo.gif")

if __name__ == "__main__":
    main()
