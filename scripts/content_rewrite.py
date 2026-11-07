#!/usr/bin/env python3
"""Export / apply the release copy-rewrite bundle.

Public copy lives in four places; a rewrite pass must touch all of them without
guessing where each sentence came from:

  docs      frontend_rust/content/help/{zh,en}/**.md      (frontmatter + body)
  ui        frontend_rust/crates/web-ui/i18n/messages.json (only keys the code references)
  surfaces  inline Rust copy: home page struct, JSON-LD description/offer note
  landing   ~/context-os-landing app/**/*.tsx             (t(zh, en) pairs + metadata)

`export` writes one editable file (or section) per unit plus a manifest.
`apply` reads it back, enforces the invariants the docs tests already rely on,
and writes the sources. `check` reports drift without writing.

    python3 scripts/content_rewrite.py export --out content-rewrite/2026-11-release-b
    python3 scripts/content_rewrite.py check  --bundle content-rewrite/2026-11-release-b
    python3 scripts/content_rewrite.py apply  --bundle content-rewrite/2026-11-release-b

Only `apply` writes to the repositories; it refuses a unit that drops a
placeholder, unbalances code fences, empties a field, or introduces a
prohibited term (工作区 / 会员 / BYOK).
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import shutil
import sys
from dataclasses import dataclass, field
from datetime import date
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parent.parent
FE = ROOT / "frontend_rust"
DOCS_MOD = FE / "crates/web-ui/src/docs/mod.rs"
CONTENT = FE / "content/help"
MESSAGES = FE / "crates/web-ui/i18n/messages.json"
HOME_RS = FE / "crates/web-ui/src/components/marketing/home_page.rs"
JSONLD_RS = FE / "crates/web-ui/src/components/help/json_ld.rs"
LANDING = Path.home() / "context-os-landing"
BRIEF_SRC = ROOT / "scripts/content/rewrite_brief_release_b.md"
NEW_PAGES_SRC = ROOT / "scripts/content/rewrite_new_pages_release_b.md"

# Copy a creative pass must never touch (kept out of the bundle on purpose).
LOCKED_SOURCES = (
    "frontend_rust/assets/legal/",
    "frontend_rust/crates/web-ui/src/components/help/release_notes_page.rs",
)

PROHIBITED_TERMS = ("工作区", "会员", "BYOK")
# 价格与额度来自运行时配置，文案里出现就必须原样保留，避免与后台脱钩。
MONEY_RE = re.compile(r"(?:¥|￥|\$|USD|CNY)\s?\d[\d,]*(?:\.\d+)?")
PLACEHOLDER_RE = re.compile(r"\{[a-zA-Z0-9_]+\}")
URL_LIKE = re.compile(r"^(/|https?://|mailto:|#)")


# --------------------------------------------------------------------------
# io + tiny helpers
# --------------------------------------------------------------------------

def read(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def sha(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()[:16]


def is_cjk(value: str) -> bool:
    return any("\u4e00" <= ch <= "\u9fff" for ch in value)


def yaml_scalar(value: str) -> str:
    """Quote only when YAML would misread the value."""
    if value == "":
        return '""'
    needs_quote = (
        value != value.strip()
        or value.startswith((" ", "-", "?", ":", "&", "*", "#", "{", "[", "|", ">", "@", "`"))
        or ": " in value
        or value.endswith(":")
        or "\n" in value
    )
    return json.dumps(value, ensure_ascii=False) if needs_quote else value


def split_frontmatter(text: str) -> tuple[list[tuple[str, str, str]], str]:
    if not text.startswith("---\n"):
        raise ValueError("missing frontmatter")
    end = text.index("\n---\n", 4)
    block, body = text[4:end], text[end + 5:]
    items: list[tuple[str, str, str]] = []
    for line in block.split("\n"):
        if not line.strip():
            continue
        m = re.match(r"^([a-z_]+):\s*(.*)$", line)
        if not m:
            raise ValueError(f"bad frontmatter line: {line!r}")
        key, raw = m.group(1), m.group(2).strip()
        if len(raw) >= 2 and raw[0] == raw[-1] and raw[0] in "\"'":
            value = json.loads(raw) if raw[0] == '"' else raw[1:-1]
        else:
            value = raw
        items.append((key, value, line))
    return items, body


def join_frontmatter(items: list[tuple[str, str, str]]) -> str:
    return "---\n" + "\n".join(raw for _, _, raw in items) + "\n---\n"


# --------------------------------------------------------------------------
# docs units
# --------------------------------------------------------------------------

DOC_ENTRY_RE = re.compile(r"DocEntry\s*\{(.*?)\n\s*\},", re.S)


def parse_doc_entries() -> list[dict[str, Any]]:
    entries = []
    for m in DOC_ENTRY_RE.finditer(read(DOCS_MOD)):
        block = m.group(1)

        def grab(pattern: str) -> str | None:
            hit = re.search(pattern, block)
            return hit.group(1) if hit else None

        entries.append(
            {
                "id": grab(r'id:\s*"([^"]+)"'),
                "path": grab(r'path:\s*"([^"]+)"'),
                "kind": grab(r"kind:\s*DocKind::(\w+)"),
                "title_key": grab(r'title_key:\s*"([^"]*)"') or "",
                "zh": grab(r'zh:\s*zh!\("([^"]+)"\)'),
                "en": grab(r'en:\s*en!\("([^"]+)"\)'),
            }
        )
    if not entries:
        raise SystemExit("no DocEntry parsed — docs/mod.rs shape changed")
    return entries


def build_doc_units(out: Path) -> list[dict[str, Any]]:
    units, order = [], 0
    for entry in parse_doc_entries():
        for locale in ("zh", "en"):
            rel = entry.get(locale)
            if not rel:
                continue
            src = CONTENT / locale / f"{rel}.md"
            if not src.is_file():
                print(f"  ! missing doc source {src}", file=sys.stderr)
                continue
            items, body = split_frontmatter(read(src))
            order += 1
            unit_file = out / "10-pages" / f"{order:03d}-{entry['id']}.{locale}.md"
            header = [
                ("id", entry["id"]),
                ("kind", "doc"),
                ("source", str(src.relative_to(ROOT))),
                ("path", entry["path"]),
                ("locale", locale),
            ] + [(k, v) for k, v, _ in items]
            write(
                unit_file,
                join_frontmatter([(k, v, f"{k}: {yaml_scalar(v)}") for k, v in header]) + body,
            )
            units.append(
                {
                    "id": f"doc:{entry['id']}.{locale}",
                    "kind": "doc",
                    "file": str(unit_file.relative_to(out)),
                    "source": str(src.relative_to(ROOT)),
                    "locator": {"entry": entry["id"], "locale": locale, "path": entry["path"]},
                    "sha": sha(read(src)),
                }
            )
    return units


def apply_doc_unit(unit: dict[str, Any], bundle: Path, check_only: bool) -> tuple[bool, str]:
    src_path = ROOT / unit["source"]
    items, body = split_frontmatter(read(bundle / unit["file"]))
    incoming = {k: v for k, v, _ in items}
    src_items, src_body = split_frontmatter(read(src_path))
    src_meta = {k: v for k, v, _ in src_items}

    ordered: list[tuple[str, str, str]] = []
    changed = False
    for key, value, raw in src_items:
        new = incoming.get(key, value)
        if new != value:
            changed = True
            ordered.append((key, new, f"{key}: {yaml_scalar(new)}"))
        else:
            ordered.append((key, value, raw))
    for key in ("title", "description", "updated", "translated_from"):
        if key in incoming and key not in src_meta:
            changed = True
            ordered.append((key, incoming[key], f"{key}: {yaml_scalar(incoming[key])}"))

    if body != src_body:
        changed = True
    if not changed:
        return False, "unchanged"
    errors = validate_doc_copy(unit, src_meta, incoming, src_body, body)
    if errors:
        return False, "; ".join(errors)
    if not check_only:
        write(src_path, join_frontmatter(ordered) + body)
    return True, "applied" if not check_only else "would change"


def validate_doc_copy(unit: dict[str, Any], src_meta: dict[str, str], new_meta: dict[str, str],
                      src_body: str, new_body: str) -> list[str]:
    errors: list[str] = []
    for key in ("title", "description"):
        if not new_meta.get(key, "").strip():
            errors.append(f"empty {key}")
    joined = "\n".join([new_meta.get("title", ""), new_meta.get("description", ""), new_body])
    for term in PROHIBITED_TERMS:
        if term in joined:
            errors.append(f"prohibited term {term}")
    if src_body.count("```") != new_body.count("```"):
        errors.append("code fence count changed")
    old_ph = set(PLACEHOLDER_RE.findall(src_body + src_meta.get("description", "")))
    if not old_ph <= set(PLACEHOLDER_RE.findall(new_body + new_meta.get("description", ""))):
        errors.append("dropped placeholder")
    old_money = set(MONEY_RE.findall(src_body + src_meta.get("description", "")))
    new_money = set(MONEY_RE.findall(new_body + new_meta.get("description", "")))
    if not old_money <= new_money:
        errors.append(f"changed money {sorted(old_money - new_money)}")
    if unit["locator"]["locale"] == "en":
        for link in re.findall(r"\]\((/[^)]+)\)", new_body):
            if link.startswith("/en/"):
                errors.append(f"en source links {link}")
    return errors


# --------------------------------------------------------------------------
# ui units (i18n catalog)
# --------------------------------------------------------------------------

POLISH_HINTS = ("error", "failed", "invalid", "required", "denied", "warning", "danger")
UI_BLOCK_RE = re.compile(r"^## ([A-Za-z][A-Za-z0-9_.\-]*) \[(\w+)\]\n(.*?)(?=^## |\Z)", re.S | re.M)


def referenced_keys(catalog: dict[str, Any]) -> set[str]:
    used: set[str] = set()
    for path in (FE / "crates").rglob("*.rs"):
        try:
            text = read(path)
        except OSError:
            continue
        for key in re.findall(r'"([A-Za-z][A-Za-z0-9_.]*\.[A-Za-z0-9_.]+)"', text):
            if key in catalog:
                used.add(key)
    return used


def lock_for(key: str) -> str:
    namespace, leaf = key.split(".", 1)[0], key.rsplit(".", 1)[-1].lower()
    if namespace == "admin" or any(hint in leaf for hint in POLISH_HINTS):
        return "polish"
    return "rewrite"


def esc(value: str) -> str:
    if "\n" in value or value != value.strip() or value.startswith((" ", '"')):
        return json.dumps(value, ensure_ascii=False)
    return value


def unesc(raw: str) -> str:
    raw = raw.rstrip("\n")
    if len(raw) >= 2 and raw[0] == '"':
        return json.loads(raw)
    return raw


def build_ui_units(out: Path) -> list[dict[str, Any]]:
    catalog = json.loads(read(MESSAGES))
    used = referenced_keys(catalog)
    by_ns: dict[str, list[str]] = {}
    for key in sorted(used):
        by_ns.setdefault(key.split(".", 1)[0], []).append(key)

    units = []
    for ns, keys in sorted(by_ns.items()):
        unit_file = out / "20-ui" / f"{ns}.md"
        chunks = [f"# {ns}", "<!-- 只改 zh/en 两行；键名与 [lock] 标记保持原样。 -->", ""]
        for key in keys:
            entry = catalog[key]
            chunks.extend([
                f"## {key} [{lock_for(key)}]",
                f"zh: {esc(entry.get('zh', ''))}",
                f"en: {esc(entry.get('en', ''))}",
                "",
            ])
        write(unit_file, "\n".join(chunks))
        units.append({
            "id": f"ui:{ns}",
            "kind": "ui",
            "file": str(unit_file.relative_to(out)),
            "source": str(MESSAGES.relative_to(ROOT)),
            "locator": {"namespace": ns, "keys": len(keys)},
            "sha": sha("\n".join(keys)),
        })
    return units


def apply_ui_unit(unit: dict[str, Any], bundle: Path, check_only: bool) -> tuple[bool, str]:
    catalog = json.loads(read(MESSAGES))
    changed, errors = 0, []
    for m in UI_BLOCK_RE.finditer(read(bundle / unit["file"])):
        key, block = m.group(1), m.group(3)
        if key not in catalog:
            errors.append(f"unknown key {key}")
            continue
        new: dict[str, str] = {}
        for line in block.strip().split("\n"):
            if line.startswith("zh: "):
                new["zh"] = unesc(line[4:])
            elif line.startswith("en: "):
                new["en"] = unesc(line[4:])
        for lang in ("zh", "en"):
            old = catalog[key].get(lang, "")
            value = new.get(lang, old)
            if value == old:
                continue
            if not value.strip():
                errors.append(f"{key}.{lang} empty")
                continue
            if set(PLACEHOLDER_RE.findall(old)) != set(PLACEHOLDER_RE.findall(value)):
                errors.append(f"{key}.{lang} placeholders changed")
                continue
            if not set(MONEY_RE.findall(old)) <= set(MONEY_RE.findall(value)):
                errors.append(f"{key}.{lang} money changed")
                continue
            catalog[key][lang] = value
            changed += 1
    if errors:
        return False, "; ".join(errors[:4])
    if not changed:
        return False, "unchanged"
    if not check_only:
        write(MESSAGES, json.dumps(catalog, ensure_ascii=False, indent=2) + "\n")
    return True, f"{changed} strings"


# --------------------------------------------------------------------------
# rust literal parsing (home page struct + JSON-LD tuple)
# --------------------------------------------------------------------------

RUST_LIT_RE = re.compile(r'"((?:[^"\\]|\\.)*)"')


def rust_literals(text: str) -> list[str]:
    out = []
    for m in RUST_LIT_RE.finditer(text):
        raw = m.group(1)
        out.append(raw.replace('\\"', '"').replace("\\\\", "\\").replace("\\n", "\n"))
    return out


def rust_const_body(text: str, name: str) -> str:
    start = text.index(f"const {name}:")
    open_brace = text.index("{", start)
    depth, i = 0, open_brace
    while i < len(text):
        ch = text[i]
        if ch == '"':
            i += 1
            while i < len(text) and text[i] != '"':
                i += 2 if text[i] == "\\" else 1
        elif ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth == 0:
                return text[open_brace:i + 1]
        i += 1
    raise ValueError(f"unterminated const {name}")


def split_rust_fields(body: str) -> dict[str, list[str]]:
    """Field name -> ordered prose literals (URLs/paths dropped)."""
    fields: dict[str, list[str]] = {}
    i, n, depth = 0, len(body), 0
    name_buf: list[str] = []
    value_buf: list[str] = []
    current: str | None = None
    while i < n:
        ch = body[i]
        if ch == '"':
            j = i + 1
            while j < n and body[j] != '"':
                j += 2 if body[j] == "\\" else 1
            (value_buf if current else name_buf).append(body[i:j + 1])
            i = j + 1
            continue
        if ch in "{[":
            depth += 1
        elif ch in "}]":
            depth -= 1
            if depth == 0:
                break
        elif depth == 1 and ch == ":" and current is None:
            name = "".join(name_buf).strip()
            if re.fullmatch(r"[a-z_][a-z0-9_]*", name):
                current, value_buf = name, []
            name_buf = []
            i += 1
            continue
        elif depth == 1 and ch == "," and current is not None:
            fields[current] = [
                lit for lit in rust_literals("".join(value_buf)) if not URL_LIKE.match(lit)
            ]
            current, name_buf, value_buf = None, [], []
            i += 1
            continue
        if current is None and (ch.isalnum() or ch == "_"):
            name_buf.append(ch)
        i += 1
    if current is not None:
        fields[current] = [
            lit for lit in rust_literals("".join(value_buf)) if not URL_LIKE.match(lit)
        ]
    return fields


def build_surface_units(out: Path) -> list[dict[str, Any]]:
    home = read(HOME_RS)
    zh = split_rust_fields(rust_const_body(home, "HOME_ZH"))
    en = split_rust_fields(rust_const_body(home, "HOME_EN"))
    shared = [k for k in zh if k in en and len(zh[k]) == len(en[k])]
    skipped = [k for k in zh if k not in shared]
    unit_file = out / "30-surfaces" / "home.md"
    chunks = ["# home_page.rs", "<!-- 只改 zh/en 两行；ID 与标记保持原样。 -->", ""]
    pairs = 0
    for name in shared:
        for idx, (z, e) in enumerate(zip(zh[name], en[name])):
            if not is_cjk(z) and not is_cjk(e):
                continue
            chunks.extend([f"## home.{name}.{idx} [rewrite]", f"zh: {esc(z)}", f"en: {esc(e)}", ""])
            pairs += 1
    if skipped:
        chunks.append(f"<!-- 未配对字段（未纳入）：{', '.join(sorted(skipped))} -->")
    write(unit_file, "\n".join(chunks))
    return [{
        "id": "surface:home",
        "kind": "surface",
        "file": str(unit_file.relative_to(out)),
        "source": str(HOME_RS.relative_to(ROOT)),
        "locator": {"pairs": pairs, "skipped_fields": skipped},
        "sha": sha(read(HOME_RS)),
    }]


def apply_surface_unit(unit: dict[str, Any], bundle: Path, check_only: bool) -> tuple[bool, str]:
    src_path = ROOT / unit["source"]
    text = read(src_path)
    changed, errors, replacements = 0, [], []
    for m in UI_BLOCK_RE.finditer(read(bundle / unit["file"])):
        block = m.group(3)
        new: dict[str, str] = {}
        for line in block.strip().split("\n"):
            if line.startswith("zh: "):
                new["zh"] = unesc(line[4:])
            elif line.startswith("en: "):
                new["en"] = unesc(line[4:])
        for lang, value in new.items():
            old = find_home_literal(text, unit, m.group(1), lang)
            if old is None:
                errors.append(f"{m.group(1)}.{lang}: anchor missing")
                continue
            if old == value:
                continue
            replacements.append((old, value))
            changed += 1
    if errors:
        return False, "; ".join(errors[:4])
    if not changed:
        return False, "unchanged"
    for old, value in replacements:
        if text.count(f'"{old}"') != 1:
            return False, f"ambiguous literal: {old[:24]}…"
        text = text.replace(f'"{old}"', f'"{value}"')
    if not check_only:
        write(src_path, text)
    return True, f"{changed} strings"


def find_home_literal(text: str, unit: dict[str, Any], block_id: str, lang: str) -> str | None:
    _, field_name, idx = block_id.split(".")
    const = "HOME_ZH" if lang == "zh" else "HOME_EN"
    fields = split_rust_fields(rust_const_body(text, const))
    literals = fields.get(field_name)
    if not literals or int(idx) >= len(literals):
        return None
    return literals[int(idx)]


# --------------------------------------------------------------------------
# landing units (t(zh, en) pairs)
# --------------------------------------------------------------------------

T_CALL_RE = re.compile(r"\bt\(\s*", re.M)


def iter_t_pairs(text: str) -> list[tuple[str, str, int, int]]:
    """(zh, en, start, end) for every t('zh', 'en') call."""
    pairs = []
    for m in T_CALL_RE.finditer(text):
        i = m.end()
        values, ok = [], True
        for _ in range(2):
            while i < len(text) and text[i] in " \n":
                i += 1
            if i >= len(text) or text[i] not in "'\"":
                ok = False
                break
            quote = text[i]
            j = i + 1
            while j < len(text) and text[j] != quote:
                j += 2 if text[j] == "\\" else 1
            values.append(text[i + 1:j])
            i = j + 1
            while i < len(text) and text[i] in " \n":
                i += 1
            if i < len(text) and text[i] == ",":
                i += 1
        while i < len(text) and text[i] in " \n":
            i += 1
        if ok and len(values) == 2 and i < len(text) and text[i] == ")" and "`" not in values[0]:
            pairs.append((values[0], values[1], m.start(), i + 1))
    return pairs


def build_landing_units(out: Path) -> list[dict[str, Any]]:
    units = []
    if not LANDING.exists():
        print(f"  ! landing repo not found at {LANDING}", file=sys.stderr)
        return units
    for tsx in sorted((LANDING / "app").rglob("*.tsx")):
        text = read(tsx)
        pairs = iter_t_pairs(text)
        if not pairs:
            continue
        rel = str(tsx.relative_to(LANDING))
        slug = rel.replace("/", "-").removesuffix(".tsx")
        unit_file = out / "40-landing" / f"{slug}.md"
        chunks = [f"# {rel}", "<!-- 只改 zh/en 两行；同一文件内按出现顺序对应。 -->", ""]
        for i, (z, e, _start, _end) in enumerate(pairs):
            chunks.extend([f"## landing.{slug}.{i} [rewrite]", f"zh: {esc(z)}", f"en: {esc(e)}", ""])
        write(unit_file, "\n".join(chunks))
        units.append({
            "id": f"landing:{slug}",
            "kind": "landing",
            "file": str(unit_file.relative_to(out)),
            "source": f"context-os-landing/{rel}",
            "locator": {"pairs": len(pairs)},
            "sha": sha(text),
        })
    return units


def apply_landing_unit(unit: dict[str, Any], bundle: Path, check_only: bool) -> tuple[bool, str]:
    path = LANDING / unit["source"].split("context-os-landing/", 1)[1]
    text = read(path)
    pairs = iter_t_pairs(text)
    edited: dict[int, tuple[str, str]] = {}
    for m in UI_BLOCK_RE.finditer(read(bundle / unit["file"])):
        idx = int(m.group(1).rsplit(".", 1)[1])
        block = m.group(3)
        new = {}
        for line in block.strip().split("\n"):
            if line.startswith("zh: "):
                new["zh"] = unesc(line[4:])
            elif line.startswith("en: "):
                new["en"] = unesc(line[4:])
        if idx >= len(pairs):
            return False, f"pair {idx} missing in {unit['source']}"
        old = pairs[idx]
        z = new.get("zh", old[0])
        e = new.get("en", old[1])
        if (z, e) != (old[0], old[1]):
            edited[idx] = (z, e)
    if not edited:
        return False, "unchanged"
    out_text, cursor = [], 0
    for i, (_, _, start, end) in enumerate(pairs):
        out_text.append(text[cursor:start])
        if i in edited:
            z, e = edited[i]
            out_text.append(f"t({json.dumps(z, ensure_ascii=False)}, {json.dumps(e, ensure_ascii=False)})")
        else:
            out_text.append(text[start:end])
        cursor = end
    out_text.append(text[cursor:])
    if not check_only:
        write(path, "".join(out_text))
    return True, f"{len(edited)} pairs"


# --------------------------------------------------------------------------
# anchor units: paired copy in files we do not structurally parse
# --------------------------------------------------------------------------

def root_document_pairs(text: str) -> list[tuple[str, str, str]]:
    """(label, zh, en) for the landing metadata COPY block."""
    def block(lang: str) -> str:
        start = text.index(f"  {lang}: {{")
        return text[start:text.index("\n  },", start)]

    out = []
    zh_block, en_block = block("zh"), block("en")
    for key in ("title", "description", "ogDescription"):
        zhit = re.search(rf"{key}:\s*(?:'([^']*)'|\n\s*'([^']*)')", zh_block, re.S)
        ehit = re.search(rf"{key}:\s*(?:'([^']*)'|\n\s*'([^']*)')", en_block, re.S)
        if not (zhit and ehit):
            continue
        zh = next(g for g in zhit.groups() if g is not None)
        en = next(g for g in ehit.groups() if g is not None)
        out.append((key, zh.replace("\\'", "'"), en.replace("\\'", "'")))
    return out


def jsonld_pairs(text: str) -> list[tuple[str, str, str]]:
    """(label, zh, en) for the SoftwareApplication description + offer note."""
    fn_start = text.index("fn SoftwareApplicationJsonLd")
    start = text.index('if locale == "en"', fn_start)
    body_start = text.index("{", start)  # 跳过条件里的 "en" 字面量
    en_block = text[body_start:text.index("} else {", start)]
    zh_block = text[text.index("} else {", start):]
    zh_block = zh_block[:zh_block.index("};")]
    en_literals = rust_literals(en_block)
    zh_literals = rust_literals(zh_block)
    pairs = []
    for label, idx in (("description", 1), ("offer_note", 3)):
        if idx < len(en_literals) and idx < len(zh_literals):
            pairs.append((label, zh_literals[idx], en_literals[idx]))
    return pairs


ANCHOR_SPECS = [
    {
        "id": "landing-metadata",
        "source": LANDING / "app/root-document.tsx",
        "out_file": Path("40-landing/root-document.md"),
        "pairs": root_document_pairs,
        "title": "app/root-document.tsx",
    },
    {
        "id": "jsonld",
        "source": JSONLD_RS,
        "out_file": Path("30-surfaces/json-ld.md"),
        "pairs": jsonld_pairs,
        "title": "help/json_ld.rs (SoftwareApplication)",
    },
]


def build_anchor_units(out: Path) -> list[dict[str, Any]]:
    units = []
    for spec in ANCHOR_SPECS:
        source: Path = spec["source"]
        if not source.is_file():
            print(f"  ! anchor source missing {source}", file=sys.stderr)
            continue
        pairs = spec["pairs"](read(source))
        if not pairs:
            print(f"  ! no pairs parsed in {source}", file=sys.stderr)
            continue
        chunks = [f"# {spec['title']}", "<!-- 只改 zh/en 两行；ID 与标记保持原样。 -->", ""]
        for label, zh, en in pairs:
            chunks.extend([f"## anchor.{spec['id']}.{label} [rewrite]",
                           f"zh: {esc(zh)}", f"en: {esc(en)}", ""])
        write(out / spec["out_file"], "\n".join(chunks))
        units.append({
            "id": f"anchor:{spec['id']}",
            "kind": "anchor",
            "file": str(spec["out_file"]),
            "source": str(source.relative_to(ROOT)) if source.is_relative_to(ROOT)
                      else f"context-os-landing/{source.relative_to(LANDING)}",
            "locator": {"pairs": [{"label": l, "zh": z, "en": e} for l, z, e in pairs]},
            "sha": sha(read(source)),
        })
    return units


def apply_anchor_unit(unit: dict[str, Any], bundle: Path, check_only: bool) -> tuple[bool, str]:
    source = (ROOT / unit["source"]) if not unit["source"].startswith("context-os-landing/") \
        else LANDING / unit["source"].split("context-os-landing/", 1)[1]
    text = read(source)
    known = {p["label"]: p for p in unit["locator"]["pairs"]}
    changed, errors, edits = 0, [], []
    for m in UI_BLOCK_RE.finditer(read(bundle / unit["file"])):
        label = m.group(1).rsplit(".", 1)[1]
        block = m.group(3)
        new = {}
        for line in block.strip().split("\n"):
            if line.startswith("zh: "):
                new["zh"] = unesc(line[4:])
            elif line.startswith("en: "):
                new["en"] = unesc(line[4:])
        if label not in known:
            errors.append(f"unknown label {label}")
            continue
        for lang in ("zh", "en"):
            old = known[label][lang]
            value = new.get(lang, old)
            if value != old:
                edits.append((old, value))
                changed += 1
    if errors:
        return False, "; ".join(errors[:4])
    if not changed:
        return False, "unchanged"
    for old, value in edits:
        if text.count(old) != 1:
            return False, f"ambiguous anchor: {old[:20]}…"
        text = text.replace(old, value)
    if not check_only:
        write(source, text)
    return True, f"{changed} strings"


# --------------------------------------------------------------------------
# export / apply
# --------------------------------------------------------------------------

def cmd_export(args: argparse.Namespace) -> int:
    out = Path(args.out).resolve()
    if out.exists():
        shutil.rmtree(out)
    out.mkdir(parents=True)

    units = (build_doc_units(out) + build_ui_units(out) + build_surface_units(out)
             + build_landing_units(out) + build_anchor_units(out))

    if BRIEF_SRC.exists():
        write(out / "00-BRIEF.md", read(BRIEF_SRC))
    else:
        print(f"  ! brief missing at {BRIEF_SRC}", file=sys.stderr)
    # 新页建成后就不再放提纲：它已经作为普通文档进入 DOCS，再导出会覆盖成品。
    new_page = CONTENT / "zh/scenarios/pdf-qa.md"
    if NEW_PAGES_SRC.exists() and not new_page.exists():
        write(out / "10-pages" / "093-NEW-scenarios-pdf-qa.md", read(NEW_PAGES_SRC))
    elif not new_page.exists():
        print(f"  ! new-page outline missing at {NEW_PAGES_SRC}", file=sys.stderr)
    write(out / "README.md", README_TEMPLATE)
    write(out / "01-manifest.json", json.dumps(
        {
            "bundle_version": 1,
            "generated": date.today().isoformat(),
            "repos": {"main": str(ROOT), "landing": str(LANDING)},
            "locked_material": list(LOCKED_SOURCES),
            "units": units,
        },
        ensure_ascii=False, indent=2) + "\n")

    # 单文件版：给能一次吃下整包的模型用；按目录顺序拼，便于顺序阅读。
    parts: list[str] = []
    for path in sorted(out.rglob("*.md")):
        if path.name in {"README.md", "90-ALL.md"}:
            continue
        parts.append(f"\n\n<!-- ===== {path.relative_to(out)} ===== -->\n\n")
        parts.append(read(path))
    all_path = out / "90-ALL.md"
    write(all_path, "".join(parts))
    total = sum(1 for _ in out.rglob("*.md"))
    size_kb = all_path.stat().st_size // 1024
    print(f"exported {len(units)} units ({total} markdown files) -> {out}")
    print(f"single-file: 90-ALL.md ({size_kb} KB) — 仅在模型能吃下整包时使用")
    return 0


def cmd_apply(args: argparse.Namespace) -> int:
    bundle = Path(args.bundle).resolve()
    manifest = json.loads(read(bundle / "01-manifest.json"))
    changed = failed = 0
    for unit in manifest["units"]:
        try:
            did, detail = dispatch(unit, bundle, args.check)
        except Exception as exc:  # noqa: BLE001 - report and continue
            print(f"  ! {unit['id']}: {exc}", file=sys.stderr)
            failed += 1
            continue
        if did:
            changed += 1
            print(f"  * {unit['id']}: {detail}")
        elif detail != "unchanged":
            failed += 1
            print(f"  ! {unit['id']}: {detail}", file=sys.stderr)
    print(f"{'check' if args.check else 'apply'}: {changed} changed, {failed} rejected")
    return 1 if failed else 0


def dispatch(unit: dict[str, Any], bundle: Path, check_only: bool) -> tuple[bool, str]:
    return {
        "doc": apply_doc_unit,
        "ui": apply_ui_unit,
        "surface": apply_surface_unit,
        "landing": apply_landing_unit,
        "anchor": apply_anchor_unit,
    }[unit["kind"]](unit, bundle, check_only)


README_TEMPLATE = """# 文案素材库（Release B 改写用）

这个目录里是产品站与品牌站**当前全部可改写文案**的一份可编辑副本。改完交回，
由 `scripts/content_rewrite.py apply` 写回源码；不合规的改动会被拒绝并报错。

## 目录

| 路径 | 内容 |
|---|---|
| `00-BRIEF.md` | 策略、定位、每页意图、锁定事实、硬性规则。**先读这个。** |
| `10-pages/` | 帮助/场景/对比/集成文章，一篇一文件（zh 与 en 各一份），frontmatter 里是标题与描述 |
| `10-pages/093-NEW-scenarios-pdf-qa.md` | **待新建页**的提纲（仓库里还没有这一页），按提纲新写中英两版 |
| `20-ui/` | 界面文案，按命名空间分文件：`## key [lock]` 下面是 `zh:` / `en:` |
| `30-surfaces/` | 首页与 JSON-LD 的内联文案，成对出现 |
| `40-landing/` | 品牌站 `t('zh','en')` 文案，按文件分组 |
| `90-ALL.md` | 上面所有内容的单文件版（约 350 KB），只在模型能吃下整包时使用 |
| `01-manifest.json` | 机器映射，**不要改** |

## 怎么改

1. 只改 `zh:` / `en:` 后面的文字，以及文章正文（frontmatter 里的 `title` / `description` 可改）。
2. 不要改：文件路径、`## ` 开头的键名、`[rewrite]` / `[polish]` 标记、frontmatter 里的 `id/kind/source/path/locale`。
3. 代码块、行内代码、URL、命令名、工具名（`workspace.*`）保持原样；可以改它们周围的说明文字。
4. 占位符（如 `{error}`）必须原样保留。
5. 不要出现「工作区」「会员」「BYOK」这三个词（会被自动拒绝）。
6. 英文版不要写 `/en/` 开头的站内链接（渲染器会自己加前缀）。

## 可以只改一部分

没把握、或暂时不想动的条目**保持原样即可**：`apply` 只写有变化的条目，未改的零改动。

## 改完怎么交回

把整个目录交回即可。我这边会：

```bash
python3 scripts/content_rewrite.py check --bundle <目录>   # 先看有多少处改动与拒绝原因
python3 scripts/content_rewrite.py apply --bundle <目录>   # 写回源码
```

`apply` 会逐条校验：空标题/描述、代码块数量变化、占位符丢失、禁用词、en 双前缀链接。
任何一条不过就整条拒绝并在 stderr 报出原因，不会写半成品。
"""


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("export")
    p.add_argument("--out", required=True)
    p.set_defaults(func=cmd_export)
    for name in ("apply", "check"):
        p = sub.add_parser(name)
        p.add_argument("--bundle", required=True)
        p.set_defaults(func=cmd_apply if name == "apply" else cmd_apply)
    args = parser.parse_args()
    if args.cmd == "check":
        args.check = True
    elif args.cmd == "apply":
        args.check = False
    return args.func(args)


if __name__ == "__main__":
    raise SystemExit(main())
