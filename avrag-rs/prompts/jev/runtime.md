# Jev runtime observations

Model-facing strings for the Jev Wiki runtime surface (`rerank` defaults and
the evidence-ledger gates `note`/`answer`). All wording is third-person
environment observation — the runtime reports state; the model decides the
next action. `{eid}` / `{eids}` / `{min}` are substituted by code.

## Rerank defaults

Query-time candidate rerank (2026-09-26 ruling — hybrid elasticity): when a
recall channel returns matches without a clear score winner, the host asks
System One one noul question per candidate, keyed `c0..cN` against
`state.candidates` / `state.question`.

```rerank-defaults
instructions: For the candidate passage carrying this question's id in state.candidates: judge whether it is relevant to state.question — i.e. it plausibly contains the answer or directly bears on it.
true: relevant — plausibly contains the answer or key evidence for the question
false: tangential or unrelated to the question
```

## Ledger observations

Returned by `note`/`answer` when a reference or quote fails the verbatim
gate.

```note-no-entry
error: no ledger entry {eid} — entry ids appear in the `eid` field of each evidence output and in `ledger` rows
```

```note-ambiguous
error: ambiguous reference — matching entries: {eids}
```

```note-short-quote
error: quote <{min} chars — a note quotes the entry text verbatim
```

```note-not-verbatim
error: quote not verbatim in {eid} — quotes match the entry text exactly, whitespace-folded
```
