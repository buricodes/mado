import re
import subprocess
import sys
from pathlib import Path

SLASHES = {".swift", ".rs", ".ts", ".tsx", ".js", ".css", ".h"}
HASHES = {".sh", ".yml", ".toml", ".py"}
PAGES = {".html", ".plist", ".entitlements"}
RAW_START = {".swift": re.compile(r'(#+)"'), ".rs": re.compile(r'b?r(#*)"')}


def end_of_text(code, at, quote, hashes=""):
    while at < len(code):
        if code[at] == "\\" and not hashes:
            if code[at + 1 : at + 2] == "(" and quote.startswith('"'):
                at = end_of_brackets(code, at + 2)
            else:
                at += 2
        elif code.startswith(quote + hashes, at):
            return at + len(quote + hashes)
        else:
            at += 1
    return at


def end_of_brackets(code, at):
    depth = 1
    while at < len(code) and depth:
        if code[at] == '"':
            at = end_of_text(code, at + 1, '"')
            continue
        depth += {"(": 1, ")": -1}.get(code[at], 0)
        at += 1
    return at


def end_of_block(code, at, nests):
    depth = 1
    while at < len(code) and depth:
        if nests and code.startswith("/*", at):
            depth, at = depth + 1, at + 2
        elif code.startswith("*/", at):
            depth, at = depth - 1, at + 2
        else:
            at += 1
    return at


def slash_comments(code, kind):
    at = 0
    while at < len(code):
        raw = RAW_START.get(kind) and RAW_START[kind].match(code, at)
        if raw and not (at and code[at - 1].isalnum()):
            at = end_of_text(code, raw.end(), '"', raw.group(1))
        elif code.startswith('"""', at) and kind == ".swift":
            at = end_of_text(code, at + 3, '"""')
        elif kind == ".rs" and re.match(r"'(\\.[^']*|[^\\'])'", code[at : at + 12]):
            at += re.match(r"'(\\.[^']*|[^\\'])'", code[at : at + 12]).end()
        elif code[at] == '"' or (code[at] in "'`" and kind in {".ts", ".tsx", ".js", ".css"} and not is_apostrophe(code, at)):
            at = end_of_text(code, at + 1, code[at])
        elif code.startswith("//", at) and kind != ".css" and code[at - 1 : at] != ":":
            end = code.find("\n", at)
            end = len(code) if end < 0 else end
            yield at, end
            at = end
        elif code.startswith("/*", at):
            end = end_of_block(code, at + 2, kind in {".swift", ".rs"})
            yield at, end
            at = end
        else:
            at += 1


def is_apostrophe(code, at):
    return code[at] == "'" and code[at - 1 : at].isalpha() and code[at + 1 : at + 2].isalpha()


def hash_comments(code):
    for match in re.finditer(r"(?m)(^|(?<=\s))#(?!!).*$", code):
        line = code[code.rfind("\n", 0, match.start()) + 1 : match.start()]
        if line.count('"') % 2 == 0 and line.count("'") % 2 == 0:
            yield match.span()


def page_comments(code):
    return (match.span() for match in re.finditer(r"<!--.*?-->", code, re.S))


def comments(path):
    code, kind = path.read_text(), path.suffix
    if kind in SLASHES:
        return code, list(slash_comments(code, kind))
    if kind in HASHES:
        return code, list(hash_comments(code))
    return code, list(page_comments(code)) if kind in PAGES else []


def without(code, spans):
    lost = "\0"
    for start, end in reversed(spans):
        code = code[:start] + lost + code[end:]
    lines = [line.replace(lost, "").rstrip() for line in code.split("\n") if line.replace(lost, "").strip() or lost not in line]
    return re.sub(r"\n{3,}", "\n\n", "\n".join(lines)).lstrip("\n")


def main():
    listed = subprocess.run(["git", "ls-files", "-co", "--exclude-standard"], capture_output=True, text=True, check=True).stdout.split("\n")
    found = 0
    for path in (Path(name) for name in listed if name and Path(name).is_file()):
        if path.suffix not in SLASHES | HASHES | PAGES:
            continue
        code, spans = comments(path)
        found += len(spans)
        if spans and "--remove" in sys.argv:
            path.write_text(without(code, spans))
        else:
            for start, _ in spans:
                print(f"{path}:{code.count(chr(10), 0, start) + 1}: comment")
    print(f"{found} comments")
    sys.exit(bool(found) and "--remove" not in sys.argv)


main()
