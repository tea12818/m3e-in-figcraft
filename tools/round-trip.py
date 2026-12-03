"""Take the link an export produced and import it again, then compare what came back.

    python tools/round-trip.py run.log

It reads the export step out of the log, pulls its `link` and `json`, then checks that the link
decodes to the same sketch (the same groups, frames and words) — which is what the canvas would do
when the link is opened there.
"""
import base64
import json
import sys
import zlib


def docz(link):
    payload = link.split("#docz=", 1)[1]
    payload = payload.split("&", 1)[0]
    padded = payload + "=" * (-len(payload) % 4)
    raw = base64.urlsafe_b64decode(padded)
    # deflate-raw: no zlib header, so decompressobj with wbits=-15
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
        print("no export step in this log")
        return
    decoded = docz(export["link"])
    patched = json.loads(export["json"])
    print("link chars:", len(export["link"]))
    print("same sketch:", decoded == patched)
    print("groups:", len(decoded["groups"]), "frames:", len(decoded["frames"]),
          "items:", sum(len(g["items"]) for g in decoded["groups"]))
    words = [it["label"] for g in decoded["groups"] for it in g["items"] if it.get("label")]
    print("first words:", words[:6])


main()
