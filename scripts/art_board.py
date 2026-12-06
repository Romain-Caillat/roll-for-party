#!/usr/bin/env python3
"""Build a self-contained HTML review board from front/public/art/manifest.json.

Images are inlined as data URIs, so the board opens on any machine.
Usage: python3 scripts/art_board.py [extra.png ...] > board.html
Extra PNGs (new candidates) are shown first, scaled the same way.
"""

import base64
import html
import json
import sys
from pathlib import Path

ART = Path(__file__).resolve().parent.parent / "front" / "public" / "art"
SCALE = 3


def data_uri(path: Path) -> str:
    return "data:image/png;base64," + base64.b64encode(path.read_bytes()).decode()


def card(path: Path, title: str, detail: str, size: list[int] | None) -> str:
    width = f' width="{size[0] * SCALE}"' if size else ""
    return (
        f'<figure><img src="{data_uri(path)}"{width} alt="">'
        f"<figcaption><b>{html.escape(title)}</b><br>{html.escape(detail)}</figcaption></figure>"
    )


def main() -> None:
    manifest = json.loads((ART / "manifest.json").read_text())
    palette = json.loads((ART / manifest["palette"]).read_text())["colors"]
    cards = [card(Path(p), Path(p).name, "candidate", None) for p in sys.argv[1:]]
    for asset in manifest["assets"]:
        cards.append(card(ART / asset["file"], asset["file"], asset.get("prompt", "")[:160], asset.get("size")))
    swatches = "".join(
        f'<span style="background:{c}" title="{n} {c}"></span>' for n, c in palette.items()
    )
    print(
        "<!doctype html><html lang='en'><head><meta charset='utf-8'><title>Roll for Party art board</title>"
        "<style>body{margin:0;padding:24px;background:#1a1220;color:#f2e3c0;font:14px system-ui}"
        "img{image-rendering:pixelated;display:block;max-width:100%}"
        "figure{display:inline-block;vertical-align:top;margin:0 16px 16px 0;padding:8px;background:#2a1a24;max-width:1060px}"
        "figcaption{max-width:360px;margin-top:6px;color:#e8a040}"
        ".pal span{display:inline-block;width:28px;height:28px;margin-right:2px}</style></head><body>"
        f"<h1>Roll for Party art board</h1><p class='pal'>{swatches}</p>{''.join(cards)}</body></html>"
    )


if __name__ == "__main__":
    main()
