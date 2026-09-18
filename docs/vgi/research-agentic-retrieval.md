# Agentic retrieval: primary-source findings for the SAC harness

Research for the closed-corpus (100k-doc) BrowseComp-Plus-style agent harness failure mode:
model holds a strong parametric candidate, writes "let me verify with the corpus", issues
answer-shaped search queries, dismisses snippets as "noisy", never calls verify/read on the
decisive constraint (0 reads across 6 runs), answers from memory. No budget reasoning observed.

Constraints assumed throughout: no training; no rigid phase machine; mechanisms must be
harness-level (prompts, tool-result shaping, injection, sampling) and preserve the model's
freedom of op order.

## Q1. What BrowseComp / BrowseComp-Plus report

**(a) search calls / retrieved docs vs accuracy**

- Accuracy scales smoothly with test-time browsing compute; each point in the curve is a full
  eval at a different browsing effort. [BrowseComp, arXiv:2504.12516, Fig. 1, §4.3]
- BrowseComp-Plus Fig. 1: deep-research agents "mostly improve final accuracy at a cost of
  more search calls"; better retrievers raise accuracy while *reducing* calls.
  [arXiv:2508.06600, Fig. 1]
- gpt-5 and o3 average >20 search calls/query; Qwen3-32B and SearchR1-32B make <2 "despite
  being explicitly prompted to use the tool". gpt-5+Qwen3-Embed-8B: 70.12% acc, 78.98%
  evidence recall, 21.74 calls; Qwen3-32B same retriever: 10.36% acc, 7.80% recall, 0.94
  calls. [arXiv:2508.06600, Table 1, §4.5]
- Raising gpt-oss reasoning effort low→high roughly 10x-es search calls and doubles/triples
  accuracy+recall (oss-20B+QE8B: 13.37→34.58% acc, 17.37→49.29% recall, ~1.9→23.9 calls).
  [arXiv:2508.06600, Table 4, §4.8.2]

**(b) evidence recall vs answer accuracy**

- Accuracy tracks evidence recall monotonically across every model–retriever pair in Table 1
  (e.g., gpt-5 BM25 61.7% recall/55.9% acc → QE8B 78.98%/70.12%).
  [arXiv:2508.06600, Table 1]
- Oracle: giving the agent all labeled positive docs lifts gpt-4.1 from 14.58% (BM25) to
  93.49%, and Qwen3-32B to 83.25% — open models do not substantially lag once evidence is in
  context; "their primary limitation lies in performing interleaved reasoning with the search
  tool". [arXiv:2508.06600, §4.8.1]
- Retrieval on the raw question is very hard: best retriever gets evidence-doc Recall@100 of
  only 47.7% (QE8B) and BM25 4.7%; monolithic question-as-query under-retrieves by a wide
  margin. [arXiv:2508.06600, Table 2]

**(c) get_document / read-tool usage, strong vs weak agents**

- Enabling a whole-document get_document tool: gpt-4.1 accuracy 35.42→43.61% at 1.85 get-doc
  calls/query; Qwen3-32B gains only 10.36→11.69% because it calls get-doc just 0.27×/query.
  "Its effectiveness depends heavily on the agent's capability to recognize when and how to
  use the tool." [arXiv:2508.06600, Table 5, §4.8.3]
- Agents were shown only the first 512 tokens of each doc as a search preview; in 86.5% of
  queries the gold answer still lies within the first 512 tokens of ≥1 gold doc — i.e.,
  previews alone are often sufficient, which removes pressure to open docs.
  [arXiv:2508.06600, §4.3, Fig. 4b]
- Citation quality is poor for weak agents: Qwen3-32B citation precision 8.7–20.0% vs gpt-5
  71.8–83.4% and o3 86.7–91.8% (Table 3). [arXiv:2508.06600, Table 3]

**(d) calibration / overconfidence**

- Browsing models are *more* miscalibrated: GPT-4o 0.6% acc/69% calib err; GPT-4o+browsing
  1.9%/82%; Deep Research 51.5%/**91%** calib err — "access to web tools may increase the
  model's confidence in incorrect answers". [arXiv:2504.12516, Table 3, §4.2]
- Yet confidence is still informative: 64 samples + best-of-N (pick highest-confidence answer)
  adds 15–25% over a single attempt — the model "knows when it's right" even while its
  probabilities are uncalibrated. [arXiv:2504.12516, §4.4, Fig. 4]
- Higher reasoning effort *reduces* calibration error on BrowseComp-Plus (oss-20B QE8B:
  36.34→27.81% low→high). [arXiv:2508.06600, Table 4]
- OpenAI Deep Research system card: PersonQA accuracy 0.86, hallucination rate 0.13 (GPT-4o
  0.50/0.30, o1 0.55/0.20); "heavy reliance on online search is designed to reduce such
  errors"; answers cite sources. [OpenAI Deep Research System Card, §3.3.6, Table 11]

## Q2. Parametric-memory anchoring / confirmation-seeking search

- With entity-substituted (incoherent) counter-evidence as sole context, LLMs stay stubborn —
  larger models more so. With *coherent* generated counter-evidence as sole context, LLMs are
  highly receptive and override memory. Coherence of evidence is the switch.
  [Xie et al., arXiv:2305.13300, §4.1, Fig. 2]
- With mixed memory-consistent + conflicting evidence, LLMs show strong confirmation bias:
  they prefer whichever evidence agrees with parametric memory. GPT-4 hits ~80% memorization
  ratio on the most popular questions; memorization ratio rises with the share of
  memory-consistent evidence (ChatGPT 3.7→99.8% on PopQA as PM share goes 0→100% — a herd
  effect). [arXiv:2305.13300, §4.2, Fig. 3, Table 6]
- Asymmetric thin-evidence rule: a bare answer that *matches* memory is adopted as-is, but a
  bare answer that *contradicts* memory is mostly ignored (counter-answer adoption drops
  56.7→18.8% when evidence is shortened; memory-answer stays ~43%). A snippet that confirms
  the prior is "sufficient"; a snippet that contradicts is easy to dismiss.
  [arXiv:2305.13300, App. A.2, Table A.1]
- Position bias: ChatGPT/GPT-4 favor first-presented evidence; PaLM2/Llama2 favor last.
  [arXiv:2305.13300, Table 5]
- ClashEval: models adopt *incorrect* retrieved content over a correct prior >60% of the
  time, BUT context preference falls as the model's prior token-probability rises (slopes
  −0.1 to −0.45 across domains) — a confident parametric candidate is exactly what suppresses
  evidence uptake. Claude Opus arbitrates best (74.3% acc, 15.7% context bias, 2.1% prior
  bias). [arXiv:2404.10198, §4.1, §4.4, Fig. 4, Table 4]
- ClashEval inference-time fixes: comparing token probabilities of the no-context vs
  context-given response improves accuracy; a calibrated percentile version adds ~14% acc and
  cuts context bias ~20% (needs logprob access). Prompt wording alone ("strict" vs "loose"
  instruction) significantly shifts context preference — a pure prompt lever.
  [arXiv:2404.10198, §4.4.1, Table 3; App. Fig. 6]
- Longpre et al.: original entity-substitution result — models over-rely on memorized answers
  under knowledge conflict; their mitigation is training-time (conflict-augmented
  fine-tuning, +4–7% OOD), so it does not fit our constraint. [arXiv:2109.05052, abstract]
- Mallen et al.: LMs fail on long-tail facts while being competitive on popular entities;
  Adaptive Retrieval (retrieve only when the model can't answer confidently) matches
  always-retrieve at lower cost — evidence that confidence/popularity gating of retrieval is
  workable at inference time. [arXiv:2212.10511, abstract]
- Astute RAG: inference-time recipe — explicitly elicit the model's internal answer,
  iteratively consolidate internal + retrieved knowledge with source-awareness, then answer
  by reliability; the only tested RAG method that doesn't degrade below no-RAG under
  worst-case retrieval. [arXiv:2410.07176, abstract]

Implication for our failure: answer-shaped queries select memory-consistent evidence, and
under confirmation bias that evidence is then treated as sufficient — the search step
manufactures its own confirmation. The counter-evidence that would falsify the prior needs
substance (full doc), not a snippet.

## Q3. Harness-level mechanisms that increase read/verify behavior

- **ReAct** (arXiv:2210.03629): interleave free-form Thought / Action / Observation; on
  HotpotQA+Fever it "overcomes issues of hallucination and error propagation prevalent in
  CoT"; its Wikipedia action set is search[entity] + lookup[string-in-page] — the direct
  ancestor of our probe/verify ops. +34% ALFWorld, +10% WebShop abs. over imitation/RL.
  Order: fully free. Fit: yes (it is our current loop's template).
- **IRCoT** (arXiv:2212.10509): alternate one CoT sentence with one retrieval step; each
  query is generated from the reasoning state so far, and each retrieval conditions the next
  step. Up to +21 pts retrieval and +15 pts QA vs one-shot retrieve-and-read across
  HotpotQA/2Wiki/MuSiQue/IIRC, incl. OOD and no-training Flan-T5-large; produces more factual
  CoT. Order: alternation is scaffolded but content is free. Fit: partial — it dictates
  retrieve-per-step rhythm, not op order within a step.
- **Self-Ask** (arXiv:2210.03350): prompt the model to emit "Follow up:" sub-questions and
  answer each before the final answer; a search engine is plugged in behind the sub-questions
  and improves accuracy further. Compositionality gap does not shrink with model scale —
  explicit decomposition is required. Fit: yes, mild structure (answer-last only).
- **Search-o1** (arXiv:2501.05366): two parts. (i) Agentic RAG — the model emits
  search-query tags mid-chain whenever it hits an uncertain knowledge point (their Fig. 1
  counts >30 "perhaps"-type uncertainty markers per hard reasoning trace); retrieval is
  triggered on demand, order-free. (ii) Reason-in-Documents — a separate generation pass
  condenses raw retrieved docs into focused knowledge before injecting, because raw docs are
  verbose/redundant and reasoning models are weak at long-doc reading. Search-o1 beats the
  agentic-RAG-only baseline by 4.7% avg on reasoning tasks and by 5.3% avg EM on multi-hop
  QA; agentic RAG alone beats standard RAG by 23.2% EM on multi-hop; one retrieved doc under
  this framework beats direct reasoning / standard RAG with 10 docs.
  [arXiv:2501.05366, §3.4, §4.4–4.5]. Fit: yes — RiD is a harness-side postprocess.
- **s1 budget forcing** (arXiv:2501.19393): when the model tries to terminate thinking,
  append "Wait" to force continuation — it re-reads its reasoning, often double-checks and
  fixes wrong steps; extrapolates AIME24 50→57%. Purely harness-side token injection; does not
  constrain op order, only delays termination. Fit: yes — the natural hook for "wrote
  'let me verify' then answered without reading": inject "Wait" (+ optionally a pointer at
  the unverified constraint) instead of accepting the final answer.
- **Anthropic multi-agent research blog** (anthropic.com/engineering,
  2025-06-13): on their BrowseComp analysis three factors explain 95% of performance
  variance — token usage alone 80%, number of tool calls and model choice the rest. Multi-
  agent (Opus 4 lead + Sonnet 4 subagents) beats single-agent Opus 4 by 90.2% on their
  internal research eval. Steering is heuristic, not phased: effort-scaling rules in prompts
  (simple=3–10 calls, comparisons=10–15/subagent, complex=>10 subagents), explicit
  tool-selection heuristics, "start wide then narrow" (agents default to overly long,
  specific queries that return few results), interleaved thinking after each tool result to
  evaluate quality/identify gaps/refine the next query, and a separate CitationAgent that
  grounds claims in the gathered documents. Fit: yes — explicitly "heuristics rather than
  rigid rules"; the effort-scaling guidance is a soft budget prior, not a gate.
- **OpenAI Deep Research system card**: the model itself is trained for browsing (not
  available to us); usable evidence is eval-side: citing sources + heavy online search cut
  hallucination to 0.13 on PersonQA. [§3.3.6]

## Q4. Constraint-driven vs answer-driven query formulation

- IRCoT's core finding is a formulation claim: "what to retrieve depends on what has already
  been derived" — queries should be generated from intermediate reasoning (the constraints
  established so far), not from the raw question and not from a guessed answer. Up to +21
  retrieval pts over question-as-query. [arXiv:2212.10509, abstract]
- Monolithic question-as-query fails on this benchmark family: even the best dense retriever
  reaches only ~48% evidence Recall@100, BM25 ~5%. [arXiv:2508.06600, Table 2]
- Decomposition family: Self-Ask "Follow up:" sub-questions [arXiv:2210.03350]; DecomP
  delegates sub-tasks to dedicated prompts and inserts symbolic retrieval inside the
  decomposition, improving open-domain multi-hop QA [arXiv:2210.02406]; Least-to-Most solves
  subproblems sequentially feeding prior answers forward (SCAN 99% vs CoT 16%)
  [arXiv:2205.10625]. All are prompt-level, no training.
- Anthropic empirical heuristic: agents "default to overly long, specific queries that
  return few results"; fix = start with short broad queries, then narrow. An answer-shaped
  query is the extreme case of over-specific. [Anthropic blog, §Prompt engineering, pt. 6]
- Counter-evidence for answer-driven queries *as a retrieval trick*: HyDE embeds a generated
  hypothetical answer document as the query and beats Contriever zero-shot
  [arXiv:2212.10496]; FLARE uses the model's own predicted next sentence as the retrieval
  query — but only when that sentence contains low-confidence tokens, i.e., as a falsification
  probe, and regenerates [arXiv:2305.06983]. Answer-shaped queries are fine for *locating*
  candidate docs; the failure is when the returned snippet is then read as confirmation
  instead of triggering verify/read.
- Interaction with Q2: under confirmation bias, an answer-shaped query biases the result set
  toward memory-consistent text, and Xie et al.'s herd effect means more such evidence
  further entrenches the prior. Constraint-shaped queries (the evidence pattern, not the
  candidate answer) are the direct antidote and are already what verify(doc, constraint)
  encodes — the gap is that the model never calls it.

## Q5. Snippets treated as sufficient evidence → skipped reads

- The benchmark itself shows previews often suffice: first-512-token previews contain the
  answer for 86.5% of queries [arXiv:2508.06600, Fig. 4b] — which conditions agents to never
  open docs, yet adding a read tool still gains +8.2 pts for a strong model
  [arXiv:2508.06600, Table 5].
- Xie et al.'s asymmetric thin-evidence result (App. A.2) is the mechanism-level version:
  short evidence matching memory is adopted; short counter-evidence is discounted. A snippet
  is exactly "short evidence" — so snippet-level confirmation is expected behavior, and
  "noisy" dismissal of contradictory snippets is too.
- Weak agents under-open: Qwen3-32B calls get-doc 0.27×/query even when the tool exists
  [arXiv:2508.06600, Table 5] — matching our 0-reads-on-decisive-constraint observation at
  flash tier.
- Even when docs are opened, mid-document evidence is missed: models use information at the
  start/end of context best and degrade on middle content [Liu et al., arXiv:2307.03172].
  Argues for our probe/verify (rg hit localization) over whole-doc read as the verification
  substrate.
- Fluent text + citations ≠ verified: audit of production generative search engines found
  only 51.5% of sentences fully supported by their citations and 74.5% of citations actually
  supporting their sentence [Liu et al., arXiv:2304.09848].
- What systems do about it: webGPT required the model to collect references *while browsing*
  so answers cite pages actually opened [arXiv:2112.09332]; Anthropic runs a dedicated
  CitationAgent pass that locates each claim inside the gathered documents [blog]; Search-o1
  inserts a Reason-in-Documents condensation pass between retrieval and reasoning so evidence
  enters as distilled facts, not snippets [arXiv:2501.05366, §3.4]; Deep Research enforces
  citations and attributes its low hallucination partly to search reliance
  [DR system card, §3.3.6]. Harness-level equivalent for us: gate final-answer acceptance on
  the verify ledger — the answer must cite doc_ids the model actually read/verified, not
  just located.

## Mechanisms ranked by evidence strength × fit to our constraints

Fit = no training, harness-level, preserves freedom of op order.

| # | Mechanism | Evidence for effect | Fits constraint? |
|---|-----------|---------------------|------------------|
| 1 | Soft-gate final answer on verify ledger (answer must cite read/verified doc_ids; else inject "Wait"-style continuation + point at unverified constraint) | s1 "Wait"-forcing 50→57% AIME24 [2501.19393]; webGPT cite-while-browsing [2112.09332]; Anthropic CitationAgent [blog]; DR system card §3.3.6 | Yes — gates the *answer*, not the op order |
| 2 | Prompt heuristics: effort budget prior + "start wide then narrow" + tool-selection heuristics (constraint-shaped queries, snippets ≠ verification) | Anthropic: tokens=80% of BrowseComp variance, heuristics-not-rules [blog]; ClashEval prompt-wording lever [2404.10198, Fig. 6] | Yes — pure prompt |
| 3 | Make read/verify attractive: return probe/verify hits as localized evidence (rg context lines), keep locate previews thin; Reason-in-Documents-style condensation of verify results | Search-o1 RiD +4.7%/+5.3% over agentic-RAG-only [2501.05366]; BC+ 512-token preview sufficiency is the trap [2508.06600, §4.3]; lost-in-middle favors targeted hits [2307.03172] | Yes — tool-result shaping only |
| 4 | Interleaved-thinking reflection after each tool result ("evaluate quality, identify gaps, refine next query") | Anthropic pt.7 [blog]; ReAct/self-ask family results [2210.03629; 2210.03350] | Yes — prompt-level |
| 5 | Decomposition into sub-questions / constraint queries (self-ask follow-ups; query = evidence pattern, not candidate answer) | IRCoT up to +21 retrieval/+15 QA [2212.10509]; Self-Ask [2210.03350]; DecomP [2210.02406]; BC+ Table 2 shows monolithic query fails | Yes, mild structure |
| 6 | Best-of-N / confidence-vote over multiple runs | +15–25% at N=64 [2504.12516, §4.4] | Yes — sampling-level, expensive |
| 7 | Explicit prior-vs-evidence arbitration step (state internal answer, then consolidate against retrieved evidence with source awareness) | Astute RAG [2410.07176]; ClashEval token-prob correction +14% [2404.10198] | Yes; logprob variant likely unavailable for flash API |
| 8 | Parallel subagents per constraint/sub-question | +90.2% internal eval [Anthropic blog]; effort-scaling data | Yes but heavy; architecture change, not a nudge |
| — | IRCoT-style forced retrieve-per-step rhythm | up to +21/+15 [2212.10509] | Partial — scaffolds rhythm, conflicts with "no phase machine" if applied rigidly |
| — | Longpre conflict-augmentation, Search-R1-style RL | +4–7% OOD [2109.05052]; BC+ Table 1 weak open models | No — requires training |
