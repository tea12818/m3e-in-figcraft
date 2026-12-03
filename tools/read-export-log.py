"""读 `figcraft-cli run` 写出的 JSON 行，看一次导出都改了些什么。

PowerShell 的 `*>` 重定向写的是 UTF-16，所以编码按字节序标记（BOM）来判断。

    python tools/read-export-log.py run.log
"""
import json
import sys

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")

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
        "命令：", result.get("command"),
        "| 屏幕", output.get("screens"),
        "| 部件", output.get("parts"),
        "| 文字", output.get("labels"),
        "| 尺寸", output.get("sizes"),
    )
    notes = output.get("notes")
    if notes:
        print("备注：", notes)
    if "json" not in output:
        continue
    print("链接：", str(output.get("link"))[:110], "...")
    doc = json.loads(output["json"])
    for group in doc.get("groups", []):
        for item in group.get("items", []):
            if item.get("id") in wanted:
                print(item)
