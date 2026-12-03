"""Read the JSON lines a `figcraft-cli run` wrote and show what an export patched.

PowerShell's `*>` redirect writes UTF-16, so the encoding is sniffed from the byte-order mark.

    python tools/read-export-log.py run.log
"""
import json
import sys

wanted = {"i-h1", "i-home-bar", "i-card1"}

raw_bytes = open(sys.argv[1], "rb").read()
if raw_bytes.startswith(b"\xff\xfe") or raw_bytes.startswith(b"\xfe\xff"):
    text = raw_bytes.decode("utf-16", errors="replace")
elif raw_bytes.startswith(b"\xef\xbb\xbf"):
    text = raw_bytes.decode("utf-8-sig", errors="replace")
else:
    text = raw_bytes.decode("utf-8", errors="replace")

for line in text.splitlines():
    line = line.strip()
    if not line.startswith("{"):
        continue
    try:
        step = json.loads(line)
    except json.JSONDecodeError:
        continue
    if step.get("command") != "plugin.run":
        continue
    result = step.get("result") or {}
    output = result.get("output")
    if not isinstance(output, dict):
        continue
    print(
        "command:", result.get("command"),
        "| screens", output.get("screens"),
        "| parts", output.get("parts"),
        "| labels", output.get("labels"),
        "| sizes", output.get("sizes"),
    )
    notes = output.get("notes")
    if notes:
        print("notes:", notes)
    if "json" not in output:
        continue
    print("link:", str(output.get("link"))[:110], "...")
    doc = json.loads(output["json"])
    for group in doc.get("groups", []):
        for item in group.get("items", []):
            if item.get("id") in wanted:
                print(item)
