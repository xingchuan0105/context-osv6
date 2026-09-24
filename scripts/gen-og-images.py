#!/usr/bin/env python3
"""Render 1200x630 Open Graph cards for the contextlm.top site family.

Usage: python3 scripts/gen-og-images.py <site> <output.png> [<site> <output.png> ...]
Sites: portal blog elo why canju sparklist
Requires Pillow and Noto Sans CJK (fonts-noto-cjk).
"""
import sys

from PIL import Image, ImageDraw, ImageFont

FONT = "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc"
FONT_SC_INDEX = 2  # Noto Sans CJK SC within the .ttc collection
BG, INK, MUTED, ACCENT = "#f7f7f4", "#26251e", "#5a5852", "#f54e00"

SITES = {
    "portal": ("ContextLM", "AI + Men：让 AI 增益人的知识与创造", "Context OS 个人 AI 知识库 · 创作者空间 · 工具家族", "contextlm.top"),
    "blog": ("邢川的博客 · ContextLM", "AI、知识工作与商业的观点与观察", "ContextLM 开发者邢川的长文与方法论", "blog.contextlm.top"),
    "elo": ("ELO-everything", "线下比赛记分与 ELO 排名", "记录员建赛事、登记胜负，排名自动更新 · 选手无需注册", "elo.contextlm.top"),
    "why": ("Why I Am Right", "你的立场，值得被「证实」", "一面照出确认偏误的趣味镜子 · 免费使用", "whyimright.contextlm.top"),
    "canju": ("象棋残局破解器", "在线中国象棋残局求解", "输入 FEN 局面，给出评分、连杀路线与最优着法 · 免费", "canju.contextlm.top"),
    "sparklist": ("点子王周报 · Sparklist", "从公开讨论里挖 Micro-SaaS niche", "V2EX / Linux.do 需求信号 · F/G/U 三维评分 · 人工终审", "sparklist.contextlm.top"),
}


def font(size):
    return ImageFont.truetype(FONT, size, index=FONT_SC_INDEX)


def render(site, out):
    name, headline, sub, host = SITES[site]
    img = Image.new("RGB", (1200, 630), BG)
    d = ImageDraw.Draw(img)
    d.text((80, 80), "CONTEXTLM", font=font(26), fill=MUTED)
    d.text((80, 130), name, font=font(64), fill=INK)
    d.text((80, 250), headline, font=font(44), fill=INK)
    d.text((80, 330), sub, font=font(28), fill=MUTED)
    d.ellipse((80, 527, 96, 543), fill=ACCENT)
    d.text((112, 516), host, font=font(28), fill=INK)
    img.save(out, optimize=True)


if __name__ == "__main__":
    args = sys.argv[1:]
    if not args or len(args) % 2:
        sys.exit(__doc__)
    for site, out in zip(args[::2], args[1::2]):
        render(site, out)
        print(f"{site} -> {out}")
