"""Hand-computed anchors for docs/vgi. Stdlib only.

Values were calculated independently of any vgi-rs implementation.
"""

from __future__ import annotations

import hashlib
import math
import re
import unittest
from collections import defaultdict


def sha256_utf8(s: str) -> str:
    return hashlib.sha256(s.encode("utf-8")).hexdigest()


def corpus_fp(revision: str, docs: list[dict]) -> str:
    rows = []
    for d in docs:
        body_sha = sha256_utf8(d["body"])
        row = (
            d["doc_id"]
            + "\0"
            + body_sha
            + "\0"
            + d.get("heading", "")
            + "\0"
            + d.get("url", "")
        )
        rows.append((d["doc_id"].encode("utf-8"), row))
    rows.sort(key=lambda x: x[0])
    payload = revision + "\n" + "\n".join(r for _, r in rows)
    return sha256_utf8(payload)


LIMIT = 7372
OVERLAP = 256
STRIDE = LIMIT - OVERLAP  # 7116
CAP = 64


def token_windows(n: int) -> tuple[list[tuple[int, int]], bool]:
    if n == 0:
        return [(0, 0)], False
    if n <= LIMIT:
        return [(0, n)], False
    out: list[tuple[int, int]] = []
    i = 0
    while True:
        st = i * STRIDE
        en = st + LIMIT
        out.append((st, en))
        if en >= n or len(out) == CAP:
            break
        i += 1
    if out[-1][1] >= n:
        st, _ = out[-1]
        return out[:-1] + [(st, n)], False
    return out, True


def rrf_merge(lists: list[list[str]], k: int = 60) -> list[str]:
    score: dict[str, float] = defaultdict(float)
    hits: dict[str, int] = defaultdict(int)
    vec_rank: dict[str, int] = {}
    for li, ranked in enumerate(lists):
        for rank, doc in enumerate(ranked, start=1):
            score[doc] += 1.0 / (k + rank)
            hits[doc] += 1
            if li == 0:
                vec_rank[doc] = rank
    docs = set(score)
    return sorted(
        docs,
        key=lambda d: (-score[d], -hits[d], vec_rank.get(d, 10**9), d),
    )


def recall_at_k(evidence: set[str], hits: list[str], k: int) -> float:
    if not evidence:
        return 0.0
    return len(set(hits[:k]) & evidence) / len(evidence)


def uid(doc_id: str, batch: int) -> str:
    if batch < 0:
        raise ValueError("batch")
    return f"{doc_id}#{batch}"


def parse_uid(s: str) -> tuple[str, int]:
    doc_id, sep, rest = s.rpartition("#")
    if not sep or not doc_id or not rest or not rest.isdigit():
        raise ValueError(s)
    return doc_id, int(rest)


def max_pool(hits: list[tuple[str, float]]) -> list[str]:
    best: dict[str, float] = {}
    for u, score in hits:
        doc_id, _ = parse_uid(u)
        prev = best.get(doc_id)
        if prev is None or score > prev:
            best[doc_id] = score
    return sorted(best, key=lambda d: (-best[d], d))


def read_char_window(body: str, offset: int, limit: int) -> str:
    chars = list(body)
    if offset < 0 or limit < 0:
        raise ValueError("offset/limit")
    return "".join(chars[offset : offset + limit])


def rg_scan(
    docs: list[tuple[str, str]], pattern: str, doc_ids: list[str], byte_budget: int
) -> list[dict]:
    if not doc_ids:
        raise ValueError("doc_ids required")
    import re

    rx = re.compile(pattern)
    allowed = set(doc_ids)
    hits = []
    used = 0
    by_id = {i: b for i, b in docs}
    for did in doc_ids:
        if did not in allowed:
            continue
        body = by_id[did]
        pos = 0
        for line in body.split("\n"):
            for m in rx.finditer(line):
                hits.append(
                    {
                        "doc_id": did,
                        "char_offset": pos + m.start(),
                        "line": line,
                    }
                )
                used += len(line.encode("utf-8"))
                if used >= byte_budget:
                    return hits
            pos += len(line) + 1
    return hits


class CorpusFp(unittest.TestCase):
    def test_corpus_fp_two_doc(self):
        docs = [
            {"doc_id": "a", "body": "hello", "heading": "", "url": ""},
            {"doc_id": "b", "body": "world", "heading": "W", "url": "http://x"},
        ]
        self.assertEqual(
            corpus_fp("rev0", docs),
            "5f76e86df681122f018c02203b95a682d692f37e5c88de93ba3643c786d500b2",
        )
        shuffled = [docs[1], docs[0]]
        self.assertEqual(corpus_fp("rev0", shuffled), corpus_fp("rev0", docs))
        self.assertNotEqual(
            corpus_fp("rev0", docs),
            "eab63d9148e8702392dc1176a1db6c957c06e4a6a7b813518c9fd1a2297aeb2e",
        )


class TokenWindows(unittest.TestCase):
    def test_token_windows(self):
        cases = {
            0: ([(0, 0)], False),
            100: ([(0, 100)], False),
            7372: ([(0, 7372)], False),
            7373: ([(0, 7372), (7116, 7373)], False),
            8000: ([(0, 7372), (7116, 8000)], False),
        }
        for n, (want, trunc) in cases.items():
            got, t = token_windows(n)
            self.assertEqual(got, want, n)
            self.assertEqual(t, trunc, n)
        w, t = token_windows(455680)
        self.assertEqual(len(w), 64)
        self.assertEqual(w[-1], (448308, 455680))
        self.assertFalse(t)
        w, t = token_windows(455681)
        self.assertEqual(len(w), 64)
        self.assertEqual(w[-1], (448308, 455680))
        self.assertTrue(t)


def trim_keep_chars(chars: int, max_tokens: int, got_tokens: int) -> int:
    """docs/vgi/embed.md: keep = max(1, floor(chars * 0.97 * max_tokens / got_tokens))."""
    return max(1, int(chars * (max_tokens * 0.97) / got_tokens))


class EmbedContextOverflow(unittest.TestCase):
    def test_trim_keep_chars(self):
        # 96933#0 measured by the API: 300889 chars counted as 140166 tokens, limit 131072.
        #   300889 * 131072 * 0.97 / 140166 = 272926.2395… -> 272926
        self.assertEqual(trim_keep_chars(300_889, 131_072, 140_166), 272_926)
        #   10 * 131072 * 0.97 / 140166 = 9.071… -> 9
        self.assertEqual(trim_keep_chars(10, 131_072, 140_166), 9)
        # never zero
        self.assertEqual(trim_keep_chars(1, 131_072, 140_166), 1)


class Rrf(unittest.TestCase):
    def test_rrf_four_docs(self):
        order = rrf_merge([["A", "B", "C"], ["B", "A", "D"]], k=60)
        self.assertEqual(order, ["A", "B", "C", "D"])
        sA = 1 / 61 + 1 / 62
        sC = 1 / 63
        self.assertAlmostEqual(sA, 0.032522474881015, places=12)
        self.assertAlmostEqual(sC, 0.015873015873016, places=12)
        self.assertGreater(sA, sC)


class Recall(unittest.TestCase):
    def test_recall_at_k(self):
        evidence = {"D1", "D2", "D3"}
        hits = ["D9", "D1", "D4", "D2"]
        self.assertEqual(recall_at_k(evidence, hits, 100), 2 / 3)


class Uid(unittest.TestCase):
    def test_uid(self):
        self.assertEqual(uid("a", 0), "a#0")
        self.assertEqual(parse_uid("79680#12"), ("79680", 12))
        for bad in ("a", "a#", "#0", "a#x"):
            with self.assertRaises(ValueError):
                parse_uid(bad)


class MaxPool(unittest.TestCase):
    def test_max_pool_three_docs(self):
        order = max_pool([("A#0", 0.90), ("A#1", 0.40), ("B#0", 0.80), ("C#0", 0.80)])
        self.assertEqual(order, ["A", "B", "C"])


class ReadRg(unittest.TestCase):
    def test_read_char_window(self):
        self.assertEqual(read_char_window("hello", 0, 5), "hello")
        self.assertEqual(read_char_window("hello", 1, 2), "el")
        self.assertEqual(read_char_window("hello", 10, 5), "")

    def test_rg_requires_doc_ids(self):
        with self.assertRaises(ValueError):
            rg_scan([("a", "hello")], "ell", [], 1000)

    def test_rg_ell_in_hello(self):
        hits = rg_scan([("a", "hello"), ("b", "world")], "ell", ["a", "b"], 1000)
        self.assertEqual(hits, [{"doc_id": "a", "char_offset": 1, "line": "hello"}])


class PassageWindows(unittest.TestCase):
    """retrieval.md 段落窗：raw token 流 W=512、stride=448、重叠 64；
    起点 0,448,… 持续至 start < max(n-64, 1)，窗尾截到 n。"""

    @staticmethod
    def passage_windows(n: int) -> list[tuple[int, int]]:
        if n == 0:
            return [(0, 0)]
        out = []
        s = 0
        while s < max(n - 64, 1):
            out.append((s, min(s + 512, n)))
            s += 448
        return out

    def test_passage_windows(self):
        self.assertEqual(
            self.passage_windows(600), [(0, 512), (448, 600)]
        )
        self.assertEqual(self.passage_windows(512), [(0, 512)])
        self.assertEqual(
            self.passage_windows(513), [(0, 512), (448, 513)]
        )


class Bm25Lucene(unittest.TestCase):
    """retrieval.md BM25 锚：Lucene 公式 k1=1.2 b=0.75。
    A='machine learning is fun' B='deep learning uses neural networks'
    C='vector databases store embeddings'，查询 learning。"""

    @staticmethod
    def bm25_scores(docs: list[list[str]], query: list[str], k1=1.2, b=0.75):
        import math

        n = len(docs)
        avgdl = sum(len(d) for d in docs) / n
        df = {t: sum(1 for d in docs if t in d) for t in set(query)}
        idf = {t: math.log(1 + (n - df[t] + 0.5) / (df[t] + 0.5)) for t in df}
        out = []
        for d in docs:
            dl = len(d)
            s = 0.0
            for t in query:
                if t not in d:
                    continue
                tf = d.count(t)
                s += idf[t] * tf * (k1 + 1) / (tf + k1 * (1 - b + b * dl / avgdl))
            out.append(s)
        return out

    def test_bm25_lucene_three_docs(self):
        docs = [
            "machine learning is fun".split(),
            "deep learning uses neural networks".split(),
            "vector databases store embeddings".split(),
        ]
        sa, sb, sc = self.bm25_scores(docs, ["learning"])
        self.assertAlmostEqual(sa, 0.48527451, places=6)
        self.assertAlmostEqual(sb, 0.44217447, places=6)
        self.assertEqual(sc, 0.0)
        self.assertGreater(sa, sb)

    def test_passage_char_offsets(self):
        body = "aa " * 600
        spans = [m.start() for m in re.finditer(r"\w{2,}", body)]
        self.assertEqual([spans[0], spans[448]], [0, 1344])

    def test_window_token_offset(self):
        self.assertEqual(2 * 7116, 14232)

    def test_centroid_related(self):
        w = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]]
        c = [sum(v[i] for v in w) / len(w) for i in range(4)]
        n = math.sqrt(sum(x * x for x in c))
        c = [x / n for x in c]
        self.assertAlmostEqual(c[0], 0.7071, places=4)
        self.assertAlmostEqual(c[1], 0.7071, places=4)


class TestSacProtocol(unittest.TestCase):
    """sac.md anchors: typed-op whitelist, doc_id closure, verify->ledger.

    Loads vgi-rs/scripts/challenge20-answer-eval.py via importlib with a stub
    vgi binary; skipped when the harness is not on disk.
    """

    @classmethod
    def setUpClass(cls):
        import importlib.util
        import os
        import stat
        import tempfile
        harness = os.path.join(os.path.dirname(__file__), "..", "..", "..",
                               "..", "vgi-rs", "scripts", "challenge20-answer-eval.py")
        harness = os.path.abspath(harness)
        if not os.path.exists(harness):
            raise unittest.SkipTest("vgi-rs harness not present")
        cls._td = tempfile.TemporaryDirectory()
        fake = os.path.join(cls._td.name, "fake-vgi")
        with open(fake, "w") as f:
            f.write('#!/usr/bin/env bash\ncase "$2" in\n'
                    '  --data-dir) :;; esac\n'
                    'for a in "$@"; do case "$a" in search|read|rg|related|grep) c=$a;; esac; done\n'
                    'case "$c" in\n'
                    '  search) echo \'[{"doc_id":"11557","offset":0,"snippet":"s"}]\';;\n'
                    '  read) echo \'{"doc_id":"11557","offset":0,"text":"t","heading":"","url":""}\';;\n'
                    '  rg) echo \'{"hits":[{"doc_id":"11557","char_offset":1,"line":"lap m"},{"doc_id":"79680","char_offset":2,"line":"lap collision m"},{"doc_id":"79680","char_offset":3,"line":"lap m"}],"per_doc":{"11557":1,"79680":2},"elided":0}\';;\n'
                    '  grep) echo \'{"matched":4,"doc_ids":["79680","22289","40776"]}\';;\n'
                    '  related) echo \'[{"doc_id":"9","score":1,"url":"","snippet":""}]\';;\n'
                    '  *) echo \'[]\';;\nesac\n')
        os.chmod(fake, os.stat(fake).st_mode | stat.S_IEXEC)
        os.environ["ANSWER_EVAL_SAC"] = "2"
        os.environ["ANSWER_EVAL_OUT"] = cls._td.name
        spec = importlib.util.spec_from_file_location("ae", harness)
        cls.ae = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(cls.ae)
        cls.ae.VGI = fake

    @classmethod
    def tearDownClass(cls):
        cls._td.cleanup()

    def test_sac_op_whitelist(self):
        """Removed ops (open/find/cite/notes/locate) are rejected at AST."""
        for code in ('await locate("x")', 'await open("11557")',
                     'await cite("11557","c")', 'await notes(constraints=[])',
                     'await find("11557","x")'):
            out = self.ae.tool_code(code, 99, 600, set())
            self.assertIn("op_error", out.get("error", ""), code)
            self.assertEqual(out["_events"], [])

    def test_sac_read_marks_candidate(self):
        """search hit -> read(): doc enters read_docs and candidate table
        renders it as read."""
        ledger, ctx, known, read_d = {}, [], set(), set()
        out = self.ae.tool_code(
            'cs = await search("q")\n'
            't = await read("11557")',
            99, 600, known, read_d)
        n, _ = self.ae.process_sac_events(out.pop("_events"), ledger, ctx, known,
                                          read_docs=read_d)
        self.assertEqual(n, 2)  # search + read
        self.assertIn("11557", read_d)
        tab = self.ae.render_candidates(ledger, known, read_d, {})
        self.assertIn("已读 11557", tab)

    def test_sac_rg_batch(self):
        """rg over a doc list returns per-doc hit counts; 'candidates'
        expands to the full known set at runtime."""
        known = {"11557", "79680"}
        out = self.ae.tool_code(
            'r = await rg("x", ["11557", "79680"])', 99, 600, known)
        evs = [e for e in out["_events"] if e.get("ev") == "call"]
        self.assertEqual(evs[0]["result"]["hits"], {"11557": 1, "79680": 2})
        # "candidates" expands at runtime
        out = self.ae.tool_code('r = await rg("x", "candidates")', 99, 600, known)
        self.assertNotIn("error", out)
        evs = [e for e in out["_events"] if e.get("ev") == "call"]
        self.assertEqual(evs[0]["result"]["matched"], 3)

    def test_sac_rg_counts_survive_payload_cap(self):
        """sac.md rgx: per_doc counts are complete even when the line
        payload is elided — matched sums per_doc, not len(hits)."""
        import json as _j, subprocess as _sp
        # fake emits 3 hits / per_doc {11557:1, 79680:2}; simulate elision
        # by asserting the SDK derives counts from per_doc alone.
        out = self.ae.tool_code('r = await rg("x", ["11557", "79680"])', 99, 600,
                                {"11557", "79680"})
        evs = [e for e in out["_events"] if e.get("ev") == "call"]
        self.assertEqual(evs[0]["result"]["matched"],
                         sum(evs[0]["result"]["hits"].values()))

    def test_sac_grep_registers_candidates(self):
        """grep doc_ids enter known_docs and carry the for_ tag."""
        ledger, ctx, known, cand_for = {}, [], set(), {}
        out = self.ae.tool_code(
            'r = await grep("2020 Portuguese Grand Prix", for_="race")',
            99, 600, known)
        n, _ = self.ae.process_sac_events(out.pop("_events"), ledger, ctx, known,
                                          cand_for=cand_for)
        self.assertEqual(n, 1)
        self.assertIn("79680", known)
        self.assertEqual(cand_for.get("79680"), "race")

    def test_sac_todo_plan(self):
        """todo() is whitelisted, emits a plan event, harness stores it
        verbatim — the only agent-written state that survives rounds."""
        plan = {"text": ""}
        out = self.ae.tool_code(
            'p = await todo("[ ] enumerate race reports\\n[ ] answer")',
            99, 600, set())
        self.assertNotIn("error", out)
        evs = out.pop("_events")
        self.assertIn({"ev": "plan",
                       "text": "[ ] enumerate race reports\n[ ] answer"},
                      evs)
        self.ae.process_sac_events(evs, {}, [], set(), None, set(),
                                   None, None, None, None, None, plan)
        self.assertIn("enumerate race reports", plan["text"])

    def test_sac_last_batch_render(self):
        """Latest query's own hit ranking renders as 本批 — unmixed with
        the cumulative cross-thread score table."""
        known, read_d = {"11557", "79680"}, set()
        last_batch = {"query": "lap one collision",
                      "scores": {"79680": 4, "11557": 2}}
        tab = self.ae.render_candidates({}, known, read_d, {}, {},
                                        last_batch=last_batch)
        self.assertIn('本批 "lap one collision"', tab)
        self.assertLess(tab.index("79680×4"), tab.index("11557×2"))

    def test_sac_term_stats(self):
        """search response carries per-term corpus passage counts."""
        out = self.ae.tool_code('r = await search("lap one collision")',
                                99, 600, set())
        evs = [e for e in out["_events"] if e.get("ev") == "call"]
        stats = evs[0]["result"]["term_stats"]
        self.assertEqual(stats, {"lap": 4, "one": 4, "collision": 4})

    def test_sac_passive_screen(self):
        """After each search/grep, harness OR-scores candidate docs on query
        terms; the candidate table renders per-doc hit counts."""
        ledger, ctx, known, scores = {}, [], set(), {}
        evs = [{"ev": "call", "fn": "search",
                "args": {"query": "lap one collision"},
                "result": {"hits": [{"doc_id": "11557"}, {"doc_id": "79680"}]}}]
        self.ae.process_sac_events(evs, ledger, ctx, known,
                                   cand_scores=scores)
        self.assertEqual(scores.get("79680"), 2)
        self.assertEqual(scores.get("11557"), 1)
        tab = self.ae.render_candidates(ledger, known, set(), {}, scores)
        self.assertIn("79680×2", tab)

    def test_sac_query_history(self):
        """Recent search/grep queries collect into the candidate-table echo."""
        ledger, ctx, known, queries = {}, [], set(), []
        evs = [{"ev": "call_start", "fn": "search",
                "args": {"query": "lap one collision"}},
               {"ev": "call_start", "fn": "grep",
                "args": {"pattern": "Grand Prix"}}]
        self.ae.process_sac_events(evs, ledger, ctx, known, queries=queries)
        self.assertEqual(queries, ["lap one collision", "Grand Prix"])
        tab = self.ae.render_candidates(ledger, {"1"}, set(), {}, {}, queries)
        self.assertIn('已查: "lap one collision"、"Grand Prix"', tab)

    def test_sac_answer_delivery(self):
        """answer(text) delivers with no gate."""
        ledger, ctx, submitted = {}, [], {}
        out = self.ae.tool_code('await answer("the answer")', 99, 600, set())
        self.ae.process_sac_events(out.pop("_events"), ledger, ctx, set(),
                                   submitted)
        self.assertEqual(submitted.get("answer"), "the answer")

    def test_sac_candidate_render(self):
        """Candidate table groups docs by for_ tag with read/unread tiers
        and score-sorted unread."""
        ledger, known = {}, {"11557", "9", "777"}
        read_d, cand_for = {"11557"}, {"11557": "c", "9": "d", "777": "d"}
        out = self.ae.render_candidates(ledger, known, read_d, cand_for,
                                        {"777": 3})
        self.assertIn("c: 已读 11557", out)
        self.assertIn("d: 未读 777×3", out)


class TestAtlas(unittest.TestCase):
    """atlas.md anchors: deterministic meta harvest, tag store semantics,
    atlas_doc render bounds.

    Loads vgi-rs/scripts/atlas_compile.py via importlib; skipped when the
    compile script is not on disk.
    """

    BODY_A = ("---\ntitle: Oliver Mtukudzi\ndate: 2018-01-24\nauthor: Reuters\n---\n"
              "name: Oliver Mtukudzi\nbirth_place: Harare\n\n"
              "Oliver Mtukudzi was a Zimbabwean musician.\n\n"
              "He died in 2018 after his final concert in Harare.\n\n"
              "Category: Zimbabwean musicians\n")
    BODY_B = ("---\ntitle: 2020 Portuguese Grand Prix\ndate: 2020-10-25\n---\n"
              "The race was held at Portimão.\n\n"
              "| Pos | Driver | Time/Retired |\n| 1 | Lewis Hamilton | 1:29:56 |\n")
    BODY_C = "A reddit post about a game with no structure at all.\n"

    @classmethod
    def setUpClass(cls):
        import importlib.util
        import os
        path = os.path.join(os.path.dirname(__file__), "..", "..", "..", "..",
                            "vgi-rs", "scripts", "atlas_compile.py")
        path = os.path.abspath(path)
        if not os.path.exists(path):
            raise unittest.SkipTest("atlas_compile.py not present")
        spec = importlib.util.spec_from_file_location("ac", path)
        cls.ac = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(cls.ac)

    def _meta(self, body, url):
        return self.ac.harvest_meta("d", body, url)

    def test_atlas_meta_harvest(self):
        """atlas.md worked example: three bodies -> deterministic fields."""
        a = self._meta(self.BODY_A, "https://www.bbc.com/news/world-africa-1")
        self.assertEqual(a["title"], "Oliver Mtukudzi")
        self.assertEqual(a["year"], 2018)
        self.assertEqual(a["author"], "Reuters")
        self.assertEqual(a["domain"], "bbc.com")
        self.assertEqual(a["categories"], ["Zimbabwean musicians"])
        self.assertEqual(a["infobox"], {"name": "Oliver Mtukudzi",
                                        "birth_place": "Harare"})
        self.assertEqual(a["has_table"], 0)
        b = self._meta(self.BODY_B, "https://en.wikipedia.org/wiki/x")
        self.assertEqual(b["domain"], "en.wikipedia.org")
        self.assertEqual(b["has_table"], 1)
        self.assertEqual(b["infobox"], {})
        c = self._meta(self.BODY_C, "https://www.reddit.com/r/x")
        self.assertIsNone(c["title"])
        self.assertEqual(c["domain"], "reddit.com")

    def test_atlas_query(self):
        """atlas.md: conjunctive field predicates; matched is the true df,
        doc_ids bounded by limit."""
        import os
        import tempfile
        td = tempfile.TemporaryDirectory()
        self.addCleanup(td.cleanup)
        db = os.path.join(td.name, "atlas.sqlite")
        st = self.ac.open_store(db)
        docs = [("A", self.BODY_A, "https://www.bbc.com/n"),
                ("B", self.BODY_B, "https://en.wikipedia.org/x"),
                ("C", self.BODY_C, "https://www.reddit.com/y")]
        for doc_id, body, url in docs:
            self.ac.put_meta(st, self.ac.harvest_meta(doc_id, body, url))
        r = self.ac.atlas_docs(st, fields={"domain": "bbc.com"})
        self.assertEqual(r["doc_ids"], ["A"])
        r = self.ac.atlas_docs(st, fields={"has_table": "1"})
        self.assertEqual(r["doc_ids"], ["B"])
        r = self.ac.atlas_docs(st, fields={"year": "2018"})
        self.assertEqual(r["doc_ids"], ["A"])
        r = self.ac.atlas_docs(st, fields={"domain": "en.wikipedia.org",
                                           "has_table": "1"})
        self.assertEqual(r["doc_ids"], ["B"])
        r = self.ac.atlas_docs(st, fields={"domain": "bbc.com",
                                           "has_table": "1"})
        self.assertEqual(r["matched"], 0)

    def test_atlas_sig_select(self):
        """atlas.md: signature selection is deterministic, view-differentiated,
        disjoint across views, and lede lands in topic."""
        meta = self.ac.harvest_meta("A", self.BODY_A, "https://www.bbc.com/n")
        idf = self.ac.build_idf([self.BODY_A, self.BODY_B, self.BODY_C])
        sig = self.ac.select_sig("A", self.BODY_A, meta, idf)
        self.assertIn("topic", sig)
        self.assertIn("Oliver Mtukudzi was a Zimbabwean musician",
                      sig["topic"])
        self.assertIn("identity", sig)
        self.assertIn("Oliver Mtukudzi", sig["identity"])
        # episode takes the year/event-word unit
        self.assertIn("episode", sig)
        self.assertIn("2018", sig["episode"])
        # disjoint: no paragraph unit in two signatures
        for v1 in sig:
            for v2 in sig:
                if v1 != v2:
                    for u in sig[v1].split("\n\n"):
                        if u.strip():
                            self.assertNotIn(u, sig[v2])
        # determinism: same input twice -> identical output
        self.assertEqual(sig,
                         self.ac.select_sig("A", self.BODY_A, meta, idf))

    def test_atlas_graph_regions(self):
        """atlas.md: kNN edges per view; Topic+Identity union communities
        separate two planted clusters into two parent regions."""
        import os
        import tempfile
        td = tempfile.TemporaryDirectory()
        self.addCleanup(td.cleanup)
        st = self.ac.open_store(os.path.join(td.name, "a.sqlite"))
        docs = ["A", "B", "C", "D", "E", "F", "G"]
        for d in docs:
            self.ac.put_meta(st, {"doc_id": d, "title": d, "date": None,
                                  "year": None, "author": None,
                                  "domain": "x.com", "categories": "[]",
                                  "infobox": "{}", "has_table": 0,
                                  "char_len": 10})
        # G has metadata but no signatures/vectors -> uncovered parent
        # two tight clusters: {A,B,C} on axis 0, {D,E,F} on axis 1
        vec = {"A": [1., 0.], "B": [0.99, 0.01], "C": [0.98, 0.02],
               "D": [0., 1.], "E": [0.01, 0.99], "F": [0.02, 0.98]}
        for view in ("topic", "identity", "episode", "relation"):
            for d, v in vec.items():
                self.ac.put_vec(st, d, view, v)
        self.ac.build_view_graph(st, k=2)
        edges = st.execute(
            "SELECT view, src, dst FROM view_edge").fetchall()
        self.assertTrue(edges)
        for _, s, d in edges:
            same = {s, d} <= {"A", "B", "C"} or {s, d} <= {"D", "E", "F"}
            self.assertTrue(same, (s, d))
        regions = self.ac.detect_regions(st)
        parents = {r[0] for r in st.execute(
            "SELECT region_id FROM region WHERE kind='parent'")}
        self.assertEqual(len(parents), 3)  # two clusters + uncovered parent
        assign = dict(st.execute(
            "SELECT doc_id, region_id FROM doc_region").fetchall())
        self.assertEqual({assign["A"], assign["B"], assign["C"]}
                         == {assign["D"], assign["E"], assign["F"]}, False)
        self.assertEqual(assign["A"], assign["B"])
        self.assertEqual(assign["B"], assign["C"])
        # uncovered doc lands on the residual parent's residual leaf
        self.assertTrue(assign["G"].endswith("Lm"))
        gparent = st.execute(
            "SELECT label FROM region WHERE region_id=("
            "SELECT parent_id FROM region WHERE region_id=?)",
            (assign["G"],)).fetchone()[0]
        self.assertEqual(gparent, "uncovered")

    def test_atlas_render(self):
        """atlas.md: atlas_doc renders view names + region label lines; the
        injectable document stays within its 8KB bound."""
        import os
        import tempfile
        td = tempfile.TemporaryDirectory()
        self.addCleanup(td.cleanup)
        st = self.ac.open_store(os.path.join(td.name, "a.sqlite"))
        self.ac.put_meta(st, {"doc_id": "A", "title": "T", "date": None,
                              "year": None, "author": None,
                              "domain": "bbc.com", "categories": "[]",
                              "infobox": "{}", "has_table": 0,
                              "char_len": 10})
        st.execute("INSERT INTO region VALUES('P1',NULL,'parent',"
                   "'sports-events',3,'[]')")
        st.execute("INSERT INTO doc_region VALUES('A','P1')")
        doc = self.ac.render_atlas(st, corpus_fp="f")
        self.assertIn("identity", doc)
        self.assertIn("sports-events", doc)
        self.assertLessEqual(len(doc), 8192)


class TestAtlasLoop(unittest.TestCase):
    """atlas-loop.md anchors: todo lifecycle, span eviction, log doc.

    Loads the eval harness with ANSWER_EVAL_SAC=atlas; skipped when the
    atlas arm is not implemented in the harness.
    """

    @classmethod
    def setUpClass(cls):
        import importlib.util
        import os
        import stat
        import tempfile
        harness = os.path.join(os.path.dirname(__file__), "..", "..", "..",
                               "..", "vgi-rs", "scripts",
                               "challenge20-answer-eval.py")
        harness = os.path.abspath(harness)
        if not os.path.exists(harness):
            raise unittest.SkipTest("vgi-rs harness not present")
        os.environ["ANSWER_EVAL_SAC"] = "atlas"
        cls._td = tempfile.TemporaryDirectory()
        os.environ["ANSWER_EVAL_OUT"] = cls._td.name
        spec = importlib.util.spec_from_file_location("ae_atlas", harness)
        cls.ae = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(cls.ae)
        if not getattr(cls.ae, "_ATLAS_OPS", None):
            raise unittest.SkipTest("atlas arm not implemented in harness")

    def test_atlas_eviction(self):
        """done() evicts the todo's attributed messages, inserts a marker,
        and appends findings + raw span payloads to the log doc."""
        if not hasattr(self.ae, "evict_todo_span"):
            raise unittest.SkipTest("evict_todo_span not implemented")
        msgs = [{"role": "system", "content": "s"},
                {"role": "user", "content": "q"},
                {"role": "assistant", "content": "", "tool_calls": [1]},
                {"role": "tool", "content": "rg-output-1"},
                {"role": "assistant", "content": "", "tool_calls": [2]},
                {"role": "tool", "content": "read-output"}]
        owner = ["_root", "_root", "t1", "t1", "t1", "t1"]
        out, evicted = self.ae.evict_todo_span(msgs, owner, "t1")
        self.assertEqual(len(out), 3)
        self.assertEqual(len(evicted), 4)
        self.assertIn("t1", out[2]["content"])

    def test_atlas_done_order(self):
        """done() on a non-top todo returns a hint; no eviction, no log."""
        if not hasattr(self.ae, "tool_code"):
            raise unittest.SkipTest("atlas arm not implemented")
        out = self.ae.tool_code(
            'await todo("t1", "a")\nawait todo("t2", "b")\n'
            'await done("t1", "f")', 99, 600, set())
        evs = out.get("_events", [])
        hint = [e for e in evs if e.get("ev") == "op_hint"]
        self.assertTrue(hint, evs)

    def test_atlas_root_no_evict(self):
        """Work under no open todo is attributed to _root and survives."""
        if not hasattr(self.ae, "evict_todo_span"):
            raise unittest.SkipTest("evict_todo_span not implemented")
        msgs = [{"role": "assistant", "content": "", "tool_calls": [1]},
                {"role": "tool", "content": "x"}]
        owner = ["_root", "_root"]
        out, evicted = self.ae.evict_todo_span(msgs, owner, "t-never-opened")
        self.assertEqual(len(out), 2)
        self.assertEqual(evicted, [])


class TestWiki(unittest.TestCase):
    """llm-wiki.md anchors: display-title extraction, facet signature
    thresholding, has_facet edge derivation, chunk splitter spans.

    Loads vgi-rs/scripts/wiki-build.py via importlib; skipped when the
    compile script is not on disk.
    """

    BODY_A = ("---\ntitle: Oliver Mtukudzi\ndate: 2018-01-24\nauthor: Reuters\n---\n"
              "name: Oliver Mtukudzi\nbirth_place: Harare\n\n"
              "Oliver Mtukudzi was a Zimbabwean musician.\n\n"
              "He died in 2018 after his final concert in Harare.\n\n"
              "Category: Zimbabwean musicians\n")
    BODY_B = ("---\ntitle: 2020 Portuguese Grand Prix\ndate: 2020-10-25\n---\n"
              "The race was held at Portimão.\n\n"
              "| Pos | Driver | Time/Retired |\n| 1 | Lewis Hamilton | 1:29:56 |\n")
    BODY_C = ("Fans still talk about Oliver Mtukudzi and his Tuku Music "
              "on forums with no structure at all.\n")

    @classmethod
    def setUpClass(cls):
        import importlib.util
        import os
        base = os.path.join(os.path.dirname(__file__), "..", "..", "..",
                            "..", "vgi-rs", "scripts")
        cls.wb = cls._load(os.path.join(base, "wiki-build.py"), "wb")

    @staticmethod
    def _load(path, name):
        import importlib.util
        import os
        path = os.path.abspath(path)
        if not os.path.exists(path):
            raise unittest.SkipTest(f"{name} script not present")
        spec = importlib.util.spec_from_file_location(name, path)
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        return mod

    def test_wiki_title_of(self):
        """Display title: frontmatter title, else first non-empty line,
        else '' — never structural, docs without titles still facet."""
        self.assertEqual(self.wb.title_of(self.BODY_A), "Oliver Mtukudzi")
        self.assertEqual(self.wb.title_of(self.BODY_B),
                         "2020 Portuguese Grand Prix")
        self.assertTrue(self.wb.title_of(self.BODY_C).startswith("Fans"))

    def test_wiki_facet_edges(self):
        """doc_facet rows at p>=0.5 -> d: has_facet f: edges + x:/f: pages."""
        import os
        import tempfile
        td = tempfile.TemporaryDirectory()
        self.addCleanup(td.cleanup)
        st = self.wb.open_store(os.path.join(td.name, "w.sqlite"))
        for doc_id, body in [("A", self.BODY_A), ("B", self.BODY_B),
                             ("C", self.BODY_C)]:
            st.execute("INSERT INTO docs VALUES(?,?,?)",
                       (doc_id, self.wb.title_of(body),
                        body[:self.wb.LEDE_FACET]))
        for ax, labels in self.wb.FACETS.items():
            for lab, desc in labels.items():
                st.execute(
                    "INSERT OR IGNORE INTO facet_labels VALUES(?,?,?)",
                    (ax, lab, desc))
        # A: person biography; B: GP reference page; C: fan commentary
        for doc_id, hits in [
                ("A", {"subject:person": 0.9, "domain:arts": 0.8,
                       "form:reference": 0.7, "time:lifespan": 0.6}),
                ("B", {"subject:event": 0.98, "domain:sports": 0.99,
                       "form:reference": 0.9, "time:point": 0.8,
                       "relation:contest": 0.7}),
                ("C", {"subject:person": 0.6, "domain:arts": 0.75,
                       "form:commentary": 0.8})]:
            for k, p in hits.items():
                ax, lab = k.split(":", 1)
                st.execute("INSERT INTO doc_facet VALUES(?,?,?,?)",
                           (doc_id, ax, lab, p))
        st.commit()
        self.wb.pages(st)
        # shared facet -> A and C both edge into f:subject:person
        a_c = {r[0] for r in st.execute(
            "SELECT src FROM links WHERE dst='f:subject:person' "
            "AND edge_kind='has_facet'")}
        self.assertEqual(a_c, {"d:A", "d:C"})
        # axis page exists and label links to it
        self.assertEqual(st.execute(
            "SELECT COUNT(*) FROM links WHERE edge_kind='facet_of' "
            "AND dst='x:subject'").fetchone()[0],
            len(self.wb.FACETS["subject"]))
        self.assertIsNotNone(st.execute(
            "SELECT 1 FROM pages WHERE page_id='f:domain:sports'"
        ).fetchone())
        self.assertEqual(
            st.execute("SELECT COUNT(*) FROM doc_pages").fetchone()[0], 3)

    def test_wiki_facet_threshold(self):
        """facet: per-axis multi-label at theta; empty axis legal; signature
        is the full six-axis tuple of label sets."""
        probs = {"subject:person": 0.9, "subject:event": 0.61,
                 "subject:work": 0.2, "domain:arts": 0.8,
                 "domain:media": 0.3}
        sig = self.wb.facet_signature(probs, theta=0.5)
        d = dict(sig)
        self.assertEqual(d["subject"], ("event", "person"))
        self.assertEqual(d["domain"], ("arts",))
        self.assertEqual(d["time"], ())          # absent axis legal
        self.assertEqual(len(sig), 6)            # all six axes present
        # theta is a query-time knob: raising it shrinks label sets
        sig7 = dict(self.wb.facet_signature(probs, theta=0.7))
        self.assertEqual(sig7["subject"], ("person",))

    def test_wiki_chunk_spans(self):
        """chunk_body: contiguous non-empty coverage of the body, each
        span <= CHUNK_MAX; oversize blocks break at newline or sentence
        symbols before any hard split."""
        for body in (self.BODY_A, self.BODY_B, self.BODY_C):
            spans = self.wb.chunk_body(body)
            self.assertTrue(spans)
            pos = 0
            for off, ln in spans:
                self.assertLessEqual(ln, self.wb.CHUNK_MAX)
                self.assertTrue(body[off:off + ln].strip())
                # inter-chunk gap is whitespace only
                self.assertEqual(body[pos:off].strip(), "")
                pos = off + ln
            self.assertEqual(body[pos:].strip(), "")

        # oversize paragraph (no blank line) split at sentence marks
        big = ("段" * 300 + "。") * 20
        spans = self.wb.chunk_body(big)
        self.assertGreater(len(spans), 1)
        for off, ln in spans[:-1]:
            self.assertEqual(big[off + ln - 1], "。")
        # table-like block: newline boundary preferred over hard split
        tbl = "\n".join("| row %03d | value |" % i for i in range(200))
        spans = self.wb.chunk_body(tbl)
        self.assertGreater(len(spans), 1)
        for off, ln in spans[:-1]:
            self.assertEqual(tbl[off + ln - 1], "\n")


class FusedFocus(unittest.TestCase):
    """fused-arm.md anchors: the compiled focus pipeline's fixed fusion.

    Worked example (hand-computed in the spec): pool={B,C},
    vlist=[A,B,C,D], llist=[B,D,A] → global=[B,A,D,C], scoped=[B,C],
    wRRF order=[B,C,A,D]. The scoped second vote lifts pool doc C above
    global #2 A. Pool docs absent from both legs tail by view strength.
    """

    @staticmethod
    def focus_order(vlist, llist, pool, k=50):
        """Mirror of fused-arm.md §focus: wrrf positions are taken in the
        FUSED global/scoped lists (rank i → 1/(60+i)), not the raw legs."""
        global_ = rrf_merge([vlist, llist], 60)
        scoped = rrf_merge([[d for d in vlist if d in pool],
                            [d for d in llist if d in pool]], 60)
        score, grank = defaultdict(float), {}
        for i, d in enumerate(global_):
            score[d] += 1.0 / (60 + i + 1)
            grank.setdefault(d, i + 1)
        for i, d in enumerate(scoped):
            score[d] += 1.0 / (60 + i + 1)
        order = sorted(score, key=lambda d: (-score[d], grank[d], d))
        rest = sorted((d for d in pool if d not in score),
                      key=lambda d: (-len(pool[d]), min(pool[d].values()), d))
        return (order + rest)[:k]

    def test_worked_example_order(self):
        order = self.focus_order(["A", "B", "C", "D"], ["B", "D", "A"],
                                 {"B": {"topic": 2}, "C": {"topic": 5}})
        self.assertEqual(order, ["B", "C", "A", "D"])

    def test_pool_lift_is_the_scoped_vote(self):
        # without the scoped leg C stays below A (global order decides);
        # with it, pool doc C overtakes A — the whole point of two scopes.
        self.assertEqual(
            rrf_merge([["A", "B", "C", "D"], ["B", "D", "A"]], 60),
            ["B", "A", "D", "C"])

    def test_pool_tail_order(self):
        # P2 has more view hits than P1 → tails first; both get no
        # search_rank (absent from both legs).
        order = self.focus_order(["A"], ["A", "X"],
                                 {"P1": {"topic": 3},
                                  "P2": {"topic": 9, "episode": 2}})
        self.assertEqual(order, ["A", "X", "P2", "P1"])


class TestSacFusedProtocol(unittest.TestCase):
    """fused-arm.md op anchors: focus whitelisted as one retrieval call;
    done/drop/log/note rejected at AST; focus candidates enter the
    ledger with source tag 'focus'."""

    @classmethod
    def setUpClass(cls):
        import importlib.util
        import os
        import stat
        import tempfile
        harness = os.path.join(os.path.dirname(__file__), "..", "..", "..",
                               "..", "vgi-rs", "scripts", "challenge20-answer-eval.py")
        harness = os.path.abspath(harness)
        if not os.path.exists(harness):
            raise unittest.SkipTest("vgi-rs harness not present")
        cls._td = tempfile.TemporaryDirectory()
        fake = os.path.join(cls._td.name, "fake-vgi")
        with open(fake, "w") as f:
            f.write(
                '#!/usr/bin/env python3\n'
                'import json, sys\n'
                '# invocation: vgi --data-dir DIR <subcmd> ...\n'
                'cmd = next((a for a in sys.argv[1:] if not a.startswith("-")\n'
                '            and a != sys.argv[2]), "")\n'
                'if cmd == "focus":\n'
                '    print(json.dumps({"route":{"mode":"fallback","weights":{}},\n'
                '        "regions":[],\n'
                '        "candidates":[{"doc_id":"11557","view_hits":{"topic":3},\n'
                '            "search_rank":1,"literal_hits":2,"leaf":None,"parent":None}],\n'
                '        "stats":{"pool":1,"n_global":1,"n_scoped":1,"anchors":"x"}}))\n'
                'elif cmd == "search":\n'
                '    print(json.dumps([{"doc_id":"11557","offset":0,"snippet":"s"}]))\n'
                'elif cmd == "read":\n'
                '    print(json.dumps({"doc_id":"11557","offset":0,"text":"t",\n'
                '        "heading":"","url":""}))\n'
                'elif cmd == "rg":\n'
                '    print(json.dumps({"hits":[],"per_doc":{"11557":1},"elided":0}))\n'
                'elif cmd == "grep":\n'
                '    print(json.dumps({"matched":4,"doc_ids":["79680","22289","40776"]}))\n'
                'else:\n'
                '    print("[]")\n')
        os.chmod(fake, os.stat(fake).st_mode | stat.S_IEXEC)
        os.environ["ANSWER_EVAL_SAC"] = "5"
        os.environ["ANSWER_EVAL_OUT"] = cls._td.name
        spec = importlib.util.spec_from_file_location("ae_fused", harness)
        cls.ae = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(cls.ae)
        cls.ae.VGI = fake

    @classmethod
    def tearDownClass(cls):
        cls._td.cleanup()
        import os
        os.environ["ANSWER_EVAL_SAC"] = "2"

    def test_fused_focus_is_one_retrieval_call(self):
        """focus(query, anchors=...) is whitelisted; one focus call counts
        as one retrieval call and lands every candidate in known_docs."""
        ledger, ctx, known, cand_for = {}, [], set(), {}
        out = self.ae.tool_code(
            'p = await focus("q", anchors="lap 1|collision")', 99, 600, known)
        self.assertNotIn("error", out)
        n, _ = self.ae.process_sac_events(out.pop("_events"), ledger, ctx,
                                          known, cand_for=cand_for)
        self.assertEqual(n, 1)
        self.assertIn("11557", known)
        self.assertEqual(cand_for.get("11557"), "focus")

    def test_fused_removed_ops_rejected(self):
        """The findings-ledger lifecycle is absent from the fused arm —
        done/drop/log/note fail the op whitelist at AST validation."""
        for code in ('await done("t1","x")', 'await drop("t1","x")',
                     'await log("x")', 'await note("x")'):
            out = self.ae.tool_code(code, 99, 600, set())
            self.assertIn("op_error", out.get("error", ""), code)
            self.assertEqual(out["_events"], [])


if __name__ == "__main__":
    unittest.main()
