"""Check that an exported sketch would pass m3e Canvas' own `isProject` validator.

    python tools/check-export.py run.log

The rules are the canvas' (`lib/project.ts` plus the `Kind` list in `lib/tokens.ts`): a document is
`groups[]` and `frames[]` whose every entry has the fields the editor reads, no `null` where a
value belongs, and kinds drawn from the 36 the canvas knows.
"""
import json
import sys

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
        return ["the document is not an object"]
    for key in ("groups", "frames"):
        if not isinstance(doc.get(key), list):
            fail(problems, key, "missing or not a list")
    for i, frame in enumerate(doc.get("frames") or []):
        at = f"frames[{i}]"
        for key in ("id", "name"):
            if not isinstance(frame.get(key), str):
                fail(problems, at, f"`{key}` is not a string")
        for key in ("x", "y"):
            if not isinstance(frame.get(key), (int, float)):
                fail(problems, at, f"`{key}` is not a finite number")
        if "w" in frame and not frame["w"]:
            fail(problems, at, "`w` is null")
        if "place" in frame and frame["place"] not in {"top", "center", "bottom", "spread"}:
            fail(problems, at, "`place` is not one the canvas knows")
    for i, group in enumerate(doc.get("groups") or []):
        at = f"groups[{i}]"
        if group.get("axis") not in {"x", "y"}:
            fail(problems, at, "`axis` is not x or y")
        for key in ("x", "y"):
            if not isinstance(group.get(key), (int, float)):
                fail(problems, at, f"`{key}` is not a number")
        items = group.get("items")
        if not isinstance(items, list) or not items:
            fail(problems, at, "`items` is missing or empty")
            continue
        for j, item in enumerate(items):
            iat = f"{at}.items[{j}]"
            if not isinstance(item.get("id"), str):
                fail(problems, iat, "`id` is not a string")
            if item.get("kind") not in KINDS:
                fail(problems, iat, f"`kind` {item.get('kind')!r} is not one the canvas draws")
            if not isinstance(item.get("label"), str):
                fail(problems, iat, "`label` is not a string")
            if item.get("icon") is not None and not isinstance(item.get("icon"), str):
                fail(problems, iat, "`icon` is neither a name nor null")
            if "variant" in item and item["variant"] not in VARIANTS:
                fail(problems, iat, f"`variant` {item['variant']!r} is not an M3 variant")
            for key, value in item.items():
                if value is None:
                    fail(problems, iat, f"`{key}` is null where the canvas expects a value or nothing")
            for key in ("size", "size2", "value", "selected", "count", "imageSize"):
                if key in item and not isinstance(item[key], (int, float)):
                    fail(problems, iat, f"`{key}` is not a number")
            if "tabs" in item:
                if not isinstance(item["tabs"], list):
                    fail(problems, iat, "`tabs` is not a list")
                else:
                    for k, tab in enumerate(item["tabs"]):
                        if not isinstance(tab.get("label"), str):
                            fail(problems, iat, f"`tabs[{k}].label` is not a string")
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
        print(f"export #{checked}: {len(problems)} problems")
        for problem in problems[:20]:
            print("  -", problem)
        if not problems:
            print("  ok: groups", len(doc.get("groups", [])), "frames", len(doc.get("frames", [])),
                  "items", sum(len(g.get("items", [])) for g in doc.get("groups", [])))


main()
