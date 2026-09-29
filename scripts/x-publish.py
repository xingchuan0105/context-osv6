#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
X (Twitter) Thread Publisher (X 推文串拆分与发布工具)

Usage:
  python3 scripts/x-publish.py split --input posts/<dir>/en.md \
      --output posts/<dir>/thread.json --title "..." \
      --link https://blog.contextlm.top/en-<slug>/
  python3 scripts/x-publish.py post --thread posts/<dir>/thread.json \
      --result posts/<dir>/x-result.json --dry-run
  python3 scripts/x-publish.py post --thread posts/<dir>/thread.json \
      --result posts/<dir>/x-result.json
"""

import base64
import hashlib
import hmac
import json
import os
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
import uuid
import argparse

SCRIPTS_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPTS_DIR not in sys.path:
    sys.path.insert(0, SCRIPTS_DIR)

from article_html import IMG_RE, LINK_RE, parse_blocks, resolve_path  # noqa: E402

API_URL = "https://api.x.com/2/tweets"
TWEET_LIMIT = 280
COST_PLAIN = 0.015
COST_WITH_URL = 0.20

URL_RE = re.compile(r"https?://\S+")
SENTENCE_END = re.compile(r"(?<=[.!?\u201d\u2019])\s+")


def load_env_credentials():
    env_path = os.path.join(os.path.dirname(__file__), "..", "avrag-rs", ".env")
    keys = ("X_API_KEY", "X_API_SECRET", "X_ACCESS_TOKEN", "X_ACCESS_TOKEN_SECRET")
    creds = {k: os.getenv(k, "") for k in keys}
    if os.path.exists(env_path):
        with open(env_path, "r", encoding="utf-8") as f:
            for line in f:
                line = line.strip()
                for k in keys:
                    if line.startswith(k + "="):
                        creds[k] = line.split("=", 1)[1].strip().strip('"').strip("'")
    return creds


def plain_inline(text):
    """Strip markdown inline formatting to plain tweet text. Link hrefs are dropped."""
    text = re.sub(r"`([^`]+)`", r"\1", text)
    text = re.sub(r"\*\*(.+?)\*\*", r"\1", text)
    text = re.sub(r"(?<!\*)\*(?!\*)(.+?)(?<!\*)\*(?!\*)", r"\1", text)
    text = LINK_RE.sub(lambda m: m.group(1), text)
    return IMG_RE.sub("", text).strip()


def md_to_segments(md_text):
    """Convert article markdown to ordered plain-text segments via parse_blocks."""
    segs = []
    for b in parse_blocks(md_text):
        t = b["type"]
        if t in ("image", "hr"):
            continue
        if t in ("h2", "h3") and re.match(
                r"references|引用|参考|素材", plain_inline(b["text"]), re.I):
            break
        if t in ("h2", "h3", "p"):
            s = plain_inline(b["text"])
        elif t == "quote":
            s = "\n\n".join(plain_inline(p) for p in b["paras"])
        elif t == "ul":
            s = "\n".join("\u2022 " + plain_inline(i) for i in b["items"])
        elif t == "ol":
            s = "\n".join(f"{n}. {plain_inline(i)}" for n, i in enumerate(b["items"], 1))
        elif t == "code":
            s = b["text"].strip()
        elif t == "table":
            lines = [" | ".join(b["header"])]
            lines += [" | ".join(r) for r in b["rows"]]
            s = "\n".join(lines)
        else:
            continue
        if s:
            segs.append(s)
    return segs


def tweet_len(text):
    """Approximate X weighted length: CJK/emoji = 2, each URL = 23, else 1."""
    weight = 0
    for ch in URL_RE.sub("\x00" * 23, text):
        o = ord(ch)
        if (0x1100 <= o <= 0x115F or 0x2E80 <= o <= 0xA4CF or 0xAC00 <= o <= 0xD7AF
                or 0xF900 <= o <= 0xFAFF or 0xFE30 <= o <= 0xFE6F
                or 0xFF00 <= o <= 0xFFEF or 0x20000 <= o <= 0x2FA1F or o > 0xFFFF):
            weight += 2
        else:
            weight += 1
    return weight


def split_segment(seg, limit):
    """Split one over-limit segment at sentence boundaries, then word boundaries."""
    if tweet_len(seg) <= limit:
        return [seg]
    pieces = []
    cur = ""
    for sent in SENTENCE_END.split(seg):
        candidate = sent if not cur else cur + " " + sent
        if tweet_len(candidate) <= limit:
            cur = candidate
        else:
            if cur:
                pieces.append(cur)
            cur = sent
    if cur:
        pieces.append(cur)

    out = []
    for p in pieces:
        if tweet_len(p) <= limit:
            out.append(p)
            continue
        # 均衡词级拆分：按目标长度切块，避免末尾碎片
        inner = max(10, limit - 6)  # 预留 \u2026 标记位
        n = max(2, -(-tweet_len(p) // inner))
        target = -(-tweet_len(p) // n)
        chunks, cur = [], ""
        for w in p.split(" "):
            candidate = w if not cur else cur + " " + w
            if cur and tweet_len(candidate) > target:
                chunks.append(cur)
                cur = w
            else:
                cur = candidate
        if cur:
            chunks.append(cur)
        for j, c in enumerate(chunks):
            if j > 0:
                c = "\u2026 " + c
            if j < len(chunks) - 1:
                c = c + " \u2026"
            out.append(c)
    return [p for p in out if p]


def build_thread(segments, limit):
    """Greedily pack segments into tweets <= limit, splitting over-long segments."""
    tweets = []
    cur = ""
    for seg in segments:
        for piece in split_segment(seg, limit):
            candidate = piece if not cur else cur + "\n\n" + piece
            if tweet_len(candidate) <= limit:
                cur = candidate
            else:
                if cur:
                    tweets.append(cur)
                cur = piece
    if cur:
        tweets.append(cur)
    return tweets


def tweets_hash(tweets):
    return hashlib.sha1("\x00".join(tweets).encode("utf-8")).hexdigest()


def tweet_cost(text):
    return COST_WITH_URL if URL_RE.search(text) else COST_PLAIN


def oauth1_header(method, url, creds):
    params = dict(urllib.parse.parse_qsl(urllib.parse.urlsplit(url).query))
    params.update({
        "oauth_consumer_key": creds["X_API_KEY"],
        "oauth_nonce": uuid.uuid4().hex,
        "oauth_signature_method": "HMAC-SHA1",
        "oauth_timestamp": str(int(time.time())),
        "oauth_token": creds["X_ACCESS_TOKEN"],
        "oauth_version": "1.0",
    })
    q = urllib.parse.quote
    base = "&".join(f"{q(k, safe='')}={q(v, safe='')}" for k, v in sorted(params.items()))
    base_url = url.split("?", 1)[0]
    base_string = f"{method}&{q(base_url, safe='')}&{q(base, safe='')}"
    key = f"{q(creds['X_API_SECRET'], safe='')}&{q(creds['X_ACCESS_TOKEN_SECRET'], safe='')}"
    sig = base64.b64encode(
        hmac.new(key.encode(), base_string.encode(), hashlib.sha1).digest()
    ).decode()
    params["oauth_signature"] = sig
    return "OAuth " + ", ".join(
        f'{k}="{q(v, safe="")}"' for k, v in sorted(params.items()) if k.startswith("oauth_"))


def post_tweet(text, reply_to, creds):
    body = {"text": text}
    if reply_to:
        body["reply"] = {"in_reply_to_tweet_id": reply_to}
    req = urllib.request.Request(
        API_URL,
        data=json.dumps(body).encode("utf-8"),
        headers={
            "Content-Type": "application/json",
            "Authorization": oauth1_header("POST", API_URL, creds),
        },
        method="POST",
    )
    with urllib.request.urlopen(req) as resp:
        data = json.loads(resp.read().decode("utf-8"))
    return data["data"]["id"]


def cmd_split(args):
    input_path = resolve_path(args.input)
    with open(input_path, "r", encoding="utf-8") as f:
        md_text = f.read()

    segments = md_to_segments(md_text)
    if args.title:
        segments.insert(0, plain_inline(args.title))
    if args.link:
        segments.append(f"Full version with images: {args.link}")

    numbered_limit = args.limit - 10  # headroom for "NN/NN " prefix
    tweets = build_thread(segments, numbered_limit)
    total = len(tweets)
    tweets = [f"{i}/{total} {t}" for i, t in enumerate(tweets, 1)]

    over = [i for i, t in enumerate(tweets, 1) if tweet_len(t) > args.limit]
    if over:
        print(f"[ERROR] {len(over)} 条超过 {args.limit} 字符: {over}", file=sys.stderr)
        sys.exit(1)

    thread = {"source": os.path.abspath(input_path),
              "limit": args.limit, "tweets": tweets}
    output_path = resolve_path(args.output)
    with open(output_path, "w", encoding="utf-8") as f:
        json.dump(thread, f, ensure_ascii=False, indent=2)
        f.write("\n")

    cost = sum(tweet_cost(t) for t in tweets)
    print(f"[OK] thread.json: {total} 条推文，预估费用 ${cost:.3f}")
    for i, t in enumerate(tweets, 1):
        head = t.split("\n", 1)[0]
        print(f"  {i:>2}/{total} [{tweet_len(t):>3}] {head[:70]}")


def cmd_post(args):
    thread_path = resolve_path(args.thread)
    with open(thread_path, "r", encoding="utf-8") as f:
        thread = json.load(f)
    tweets = thread["tweets"]
    limit = thread.get("limit", TWEET_LIMIT)

    bad = [i for i, t in enumerate(tweets, 1) if tweet_len(t) > limit]
    if bad:
        print(f"[ERROR] 第 {bad} 条超过 {limit} 字符", file=sys.stderr)
        sys.exit(1)

    if args.dry_run:
        cost = sum(tweet_cost(t) for t in tweets)
        print(f"[DRY-RUN] {len(tweets)} 条推文，预估费用 ${cost:.3f}")
        for i, t in enumerate(tweets, 1):
            marker = " [URL+$0.20]" if URL_RE.search(t) else ""
            print(f"--- {i}/{len(tweets)} [{tweet_len(t)}]{marker}\n{t}\n")
        return

    creds = load_env_credentials()
    if not all(creds.values()):
        print("[ERROR] X_API_KEY/X_API_SECRET/X_ACCESS_TOKEN/X_ACCESS_TOKEN_SECRET "
              "未在 avrag-rs/.env 中配置！", file=sys.stderr)
        sys.exit(1)

    result_path = resolve_path(args.result)
    result = {"thread": os.path.abspath(thread_path),
              "hash": tweets_hash(tweets), "tweet_ids": [], "status": "partial"}
    if os.path.exists(result_path):
        with open(result_path, "r", encoding="utf-8") as f:
            old = json.load(f)
        if old.get("hash") == result["hash"]:
            result["tweet_ids"] = old.get("tweet_ids", [])
            if result["tweet_ids"]:
                print(f"[RESUME] 已发 {len(result['tweet_ids'])} 条，从第 "
                      f"{len(result['tweet_ids']) + 1} 条继续")
        else:
            print("[WARN] thread.json 已变更，忽略旧回执从头发布")

    def save():
        with open(result_path, "w", encoding="utf-8") as f:
            json.dump(result, f, ensure_ascii=False, indent=2)
            f.write("\n")

    prev_id = result["tweet_ids"][-1] if result["tweet_ids"] else None
    for i, text in enumerate(tweets[len(result["tweet_ids"]):], len(result["tweet_ids"]) + 1):
        for attempt in range(2):
            try:
                tweet_id = post_tweet(text, prev_id, creds)
                break
            except urllib.error.HTTPError as e:
                body = e.read().decode("utf-8", "replace")
                if e.code == 429 and attempt == 0:
                    wait = int(e.headers.get("Retry-After", "60") or "60")
                    print(f"[RATE-LIMIT] 第 {i} 条触发限速，{wait}s 后重试")
                    time.sleep(wait)
                    continue
                result["status"] = "failed"
                result["error"] = f"tweet {i}: HTTP {e.code} {body[:300]}"
                save()
                if e.code == 402:
                    print("[ERROR] X API credit 余额不足（HTTP 402）。充值后重跑本命令可断点续传。",
                          file=sys.stderr)
                else:
                    print(f"[ERROR] 第 {i} 条发布失败: HTTP {e.code}\n{body[:500]}",
                          file=sys.stderr)
                sys.exit(3)
        result["tweet_ids"].append(tweet_id)
        prev_id = tweet_id
        save()
        print(f"[OK] {i}/{len(tweets)} posted: https://x.com/i/status/{tweet_id}")
        if i < len(tweets):
            time.sleep(args.interval)

    result["status"] = "done"
    save()
    print(f"\n[DONE] thread 发布完成，共 {len(tweets)} 条。"
          f"首条: https://x.com/i/status/{result['tweet_ids'][0]}")


def main():
    parser = argparse.ArgumentParser(description="X thread splitter & publisher")
    sub = parser.add_subparsers(dest="cmd", required=True)

    p_split = sub.add_parser("split", help="en.md -> thread.json")
    p_split.add_argument("--input", required=True, help="English manuscript markdown")
    p_split.add_argument("--output", required=True, help="Output thread.json path")
    p_split.add_argument("--title", default="", help="Prepend as the first tweet")
    p_split.add_argument("--link", default="", help="Blog URL appended as the last tweet")
    p_split.add_argument("--limit", type=int, default=TWEET_LIMIT,
                        help="Per-post char limit; Premium accounts can use up to 25000")

    p_post = sub.add_parser("post", help="Post thread.json to X")
    p_post.add_argument("--thread", required=True)
    p_post.add_argument("--result", required=True, help="Resume/receipt JSON path")
    p_post.add_argument("--interval", type=float, default=2.0,
                       help="Seconds between posts (default 2)")
    p_post.add_argument("--dry-run", action="store_true",
                       help="Print tweets + cost estimate without posting")

    args = parser.parse_args()
    if args.cmd == "split":
        cmd_split(args)
    else:
        cmd_post(args)


if __name__ == "__main__":
    main()
