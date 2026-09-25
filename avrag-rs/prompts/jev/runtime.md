# Jev runtime observations

Model-facing strings for the Jev Wiki runtime surface (`judge` defaults and
the evidence-ledger gates `note`/`answer`). All wording is third-person
environment observation — the runtime reports state; the model decides the
next action. `{eid}` / `{eids}` / `{min}` are substituted by code.

## Judge defaults

`judge` questions arrive as `id → string` or `id → noul object`. A bare
string lifts into the default noul shape: instructions are the caller's
string, and the criterion wording comes from this block.

```judge-defaults
true: the statement holds for this evidence
false: it does not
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
