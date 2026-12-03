"""检查导出的草图能不能通过 m3e Canvas 自己的 `isProject` 校验。

    python tools/check-export.py run.log

规则就是画布的规则（`lib/project.ts` 加上 `lib/tokens.ts` 里的 `Kind` 列表）：
文档是 `groups[]` 和 `frames[]`，每一条都得有编辑器要读的字段，该有值的地方不能是 `null`，
kind 必须是画布认识的 36 种之一。
"""
import json
import sys

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")

KINDS = {
    "box", "bottomSheet", "button", "iconButton", "fab", "extendedFab", "chip", "topAppBar",
    "bottomNav", "navRail", "searchBar", "card", "listItem", "dialog", "snackbar", "textField",
    "select", "switch", "checkbox", "slider", "text", "image", "camera", "map", "divider",
    "loadingIndicator", "linearProgress", "circularProgress", "splitButton", "fabMenu", "toolbar",
    "tabs", "radio", "carousel", "datePicker", "timePicker",
}
VARIANTS = {"filled", "tonal", "elevated", "outlined", "text"}


def fail(problems, path, message):
    problems.append(f"{path}: {message}")


def check(doc):
    problems = []
    if not isinstance(doc, dict):
        return ["文档不是一个对象"]
    for key in ("groups", "frames"):
        if not isinstance(doc.get(key), list):
            fail(problems, key, "缺失，或者不是数组")
    for i, frame in enumerate(doc.get("frames") or []):
        at = f"frames[{i}]"
        for key in ("id", "name"):
            if not isinstance(frame.get(key), str):
                fail(problems, at, f"`{key}` 不是字符串")
        for key in ("x", "y"):
            if not isinstance(frame.get(key), (int, float)):
                fail(problems, at, f"`{key}` 不是有限数字")
        if "w" in frame and not frame["w"]:
            fail(problems, at, "`w` 是 null")
        if "place" in frame and frame["place"] not in {"top", "center", "bottom", "spread"}:
            fail(problems, at, "`place` 不是画布认识的值")
    for i, group in enumerate(doc.get("groups") or []):
        at = f"groups[{i}]"
        if group.get("axis") not in {"x", "y"}:
            fail(problems, at, "`axis` 不是 x 或 y")
        for key in ("x", "y"):
            if not isinstance(group.get(key), (int, float)):
                fail(problems, at, f"`{key}` 不是数字")
        items = group.get("items")
        if not isinstance(items, list) or not items:
            fail(problems, at, "`items` 缺失或为空")
            continue
        for j, item in enumerate(items):
            iat = f"{at}.items[{j}]"
            if not isinstance(item.get("id"), str):
                fail(problems, iat, "`id` 不是字符串")
            if item.get("kind") not in KINDS:
                fail(problems, iat, f"`kind` {item.get('kind')!r} 不是画布能画的类型")
            if not isinstance(item.get("label"), str):
                fail(problems, iat, "`label` 不是字符串")
            if item.get("icon") is not None and not isinstance(item.get("icon"), str):
                fail(problems, iat, "`icon` 既不是名字也不是 null")
            if "variant" in item and item["variant"] not in VARIANTS:
                fail(problems, iat, f"`variant` {item['variant']!r} 不是 M3 变体")
            for key, value in item.items():
                if value is None:
                    fail(problems, iat, f"`{key}` 是 null；画布这里要值，或者干脆没有这个键")
            for key in ("size", "size2", "value", "selected", "count", "imageSize"):
                if key in item and not isinstance(item[key], (int, float)):
                    fail(problems, iat, f"`{key}` 不是数字")
            if "tabs" in item:
                if not isinstance(item["tabs"], list):
                    fail(problems, iat, "`tabs` 不是数组")
                else:
                    for k, tab in enumerate(item["tabs"]):
                        if not isinstance(tab.get("label"), str):
                            fail(problems, iat, f"`tabs[{k}].label` 不是字符串")
    return problems


def main():
    path = sys.argv[1]
    raw = open(path, "rb").read()
    if raw.startswith(b"\xff\xfe") or raw.startswith(b"\xfe\xff"):
        text = raw.decode("utf-16", errors="replace")
    else:
        text = raw.decode("utf-8-sig", errors="replace")
    checked = 0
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
        if not isinstance(output, dict) or "json" not in output:
            continue
        doc = json.loads(output["json"])
        checked += 1
        problems = check(doc)
        print(f"第 {checked} 次导出：{len(problems)} 个问题")
        for problem in problems[:20]:
            print("  -", problem)
        if not problems:
            print("  通过：groups", len(doc.get("groups", [])), "frames", len(doc.get("frames", [])),
                  "items", sum(len(g.get("items", [])) for g in doc.get("groups", [])))


main()
