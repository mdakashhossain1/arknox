"""Reads a phpMyAdmin / mysqldump file into {table: [row dict, ...]} without a database server."""

import re
from decimal import Decimal

ESCAPES = {"n": "\n", "r": "\r", "t": "\t", "0": "\0", "b": "\b", "Z": "\x1a"}
INSERT = re.compile(r"INSERT INTO `(\w+)` \(([^)]*)\) VALUES\s*", re.I)


def _value(text, i):
    while text[i] in " \r\n":
        i += 1
    c = text[i]
    if c == "'":
        out, i = [], i + 1
        while True:
            c = text[i]
            if c == "\\":
                n = text[i + 1]
                out.append(ESCAPES.get(n, n))
                i += 2
            elif c == "'":
                if text[i + 1] == "'":
                    out.append("'")
                    i += 2
                else:
                    return "".join(out), i + 1
            else:
                out.append(c)
                i += 1
    j = i
    while text[j] not in ",)":
        j += 1
    raw = text[i:j].strip()
    if raw.upper() == "NULL":
        return None, j
    return (Decimal(raw) if re.fullmatch(r"-?\d+(\.\d+)?", raw) else raw), j


def read_dump(path):
    text = open(path, encoding="utf8", errors="replace").read()
    tables, order = {}, []
    for m in re.finditer(r"CREATE TABLE `(\w+)`", text):
        tables[m.group(1)] = []
        order.append(m.group(1))
    pos = 0
    while True:
        m = INSERT.search(text, pos)
        if not m:
            break
        name = m.group(1)
        cols = [c.strip(" `") for c in m.group(2).split(",")]
        i = m.end()
        while True:
            assert text[i] == "(", text[i : i + 40]
            i += 1
            row = {}
            for col in cols:
                row[col], i = _value(text, i)
                if text[i] == ",":
                    i += 1
            assert text[i] == ")"
            i += 1
            tables.setdefault(name, []).append(row)
            if text[i] == ",":
                i += 1
                while text[i] in " \r\n":
                    i += 1
                continue
            break
        pos = i
    return tables
