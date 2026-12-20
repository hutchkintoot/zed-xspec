"""Print the LSP traffic that lsp-tee recorded, one line per message.

Usage: lsp-decode.py DIR [--line N] [--all]

DIR holds in.log (what Zed sent) and out.log (what the server answered), and
optionally in.mark and out.mark: byte offsets written before the steps to look
at, so only later messages are printed. --line N shows line N (1-based) of the
text in each didChange, which the servers sync in full. Without --all, only
changes and the requests with a position, with their answers, are printed.
"""
import json, os, sys

def messages(path, mark):
    data = open(path, "rb").read()[mark:]
    i = 0
    while (h := data.find(b"Content-Length:", i)) >= 0:
        e = data.find(b"\r\n\r\n", h)
        n = int(data[h + 15:e].strip())
        yield json.loads(data[e + 4:e + 4 + n])
        i = e + 4 + n

def mark(d, name):
    p = os.path.join(d, name)
    return int(open(p).read()) if os.path.exists(p) else 0

def summary(result):
    if isinstance(result, dict) and "items" in result:
        result = result["items"]
    if isinstance(result, list):
        labels = [r.get("label", r.get("uri", "?")) if isinstance(r, dict) else r for r in result]
        return f"{len(labels)}: {labels[:6]}"
    return json.dumps(result)[:160]

args = sys.argv[1:]
d = args[0]
line = int(args[args.index("--line") + 1]) if "--line" in args else None
everything = "--all" in args

asked = {}
for m in messages(os.path.join(d, "in.log"), mark(d, "in.mark")):
    method, p = m.get("method"), m.get("params") or {}
    if method == "textDocument/didChange":
        text = p["contentChanges"][-1]["text"]
        shown = f"line {line} = {text.split(chr(10))[line - 1]!r}" if line else f"{len(text)} chars"
        print(f"didChange v{p['textDocument']['version']}: {shown}")
    elif "position" in p:
        pos = p["position"]
        asked[m.get("id")] = method
        print(f"{method} id {m.get('id')} at line {pos['line'] + 1}, character {pos['character']}"
              + (f", context {p['context']}" if "context" in p else ""))
    elif everything:
        print(f"{method} id {m.get('id')}")

for m in messages(os.path.join(d, "out.log"), mark(d, "out.mark")):
    if "method" not in m and (m.get("id") in asked or everything):
        print(f"answer to {m.get('id')} ({asked.get(m.get('id'), '?')}): "
              + (f"error {m['error']}" if "error" in m else summary(m.get("result"))))
