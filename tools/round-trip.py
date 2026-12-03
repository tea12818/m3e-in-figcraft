"""把导出产出的链接再读回来，和导出的草图逐字段比一比。

    python tools/round-trip.py run.log

脚本从日志里找到导出那一步，取出它的 `link` 和 `json`，再确认链接解出来的就是同一份草图
（同样的 groups、frames 和文字）—— 也就是画布打开这条链接时会拿到的东西。
"""
import base64
import json
import sys

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
import zlib


def docz(link):
    payload = link.split("#docz=", 1)[1]
    payload = payload.split("&", 1)[0]
    padded = payload + "=" * (-len(payload) % 4)
    raw = base64.urlsafe_b64decode(padded)
    # deflate-raw 没有 zlib 头，所以 decompressobj 用 wbits=-15
    return json.loads(zlib.decompressobj(-15).decompress(raw).decode("utf-8"))


def main():
    raw = open(sys.argv[1], "rb").read()
    text = raw.decode("utf-16", errors="replace") if raw.startswith(b"\xff\xfe") else raw.decode("utf-8-sig", errors="replace")
    export = None
    for line in text.splitlines():
        line = line.strip()
        if not line.startswith("{"):
            continue
        try:
            step = json.loads(line)
        except json.JSONDecodeError:
            continue
        result = step.get("result")
        output = result.get("output") if isinstance(result, dict) else None
        if isinstance(output, dict) and "link" in output:
            export = output
    if export is None:
        print("这个日志里没有导出步骤")
        return
    decoded = docz(export["link"])
    patched = json.loads(export["json"])
    print("链接字符数：", len(export["link"]))
    print("解回来和导出的草图一致：", decoded == patched)
    print("groups：", len(decoded["groups"]), "frames：", len(decoded["frames"]),
          "items：", sum(len(g["items"]) for g in decoded["groups"]))
    words = [it["label"] for g in decoded["groups"] for it in g["items"] if it.get("label")]
    print("开头几个文字：", words[:6])


main()
