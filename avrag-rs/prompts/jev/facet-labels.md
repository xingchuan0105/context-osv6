# Jev facet labels

Six closed axes, 34 labels. Each label is judged independently as one `noul`
question; all 34 ride in a single System One request per chunk. The judging
unit is the chunk, not the document — `doc_facet` is a derived MAX aggregate,
never a separate judgment.

## Noul template

Each question substitutes `{label}` and `{description}` from the label table:

```noul-template
instructions: Is '{label}' ({description}) a PRIMARY characteristic of this passage — central to what it is about, not merely mentioned?
true: '{label}' is central to this passage
false: '{label}' is absent or only incidental
```

## State keys

Every request carries the same state shape:

| key | value |
|-----|-------|
| `title` | document title |
| `text` | chunk body text (verbatim) |
| `part` | `passage {seq} of {total} from the document` |

## Route template

Query-side judgement uses **expected-answer** wording — it asks what the
answering document looks like, not what a passage is about:

```noul-route-template
instructions: Is '{label}' ({description}) a PRIMARY characteristic of the document that would answer this question?
true: central to the answering document
false: absent or incidental to it
scheme: The labels form a closed six-axis facet scheme covering the whole corpus; judge each label independently — an axis may legitimately have no label.
```

Route requests carry a different state shape: `question` (the user's
retrieval query) and `scheme` (the fixed scheme line above).

## Labels

| axis | label | description |
|------|-------|-------------|
| subject | person | a specific individual person |
| subject | organization | a team, company, institution, or group |
| subject | place | a location or geographic entity |
| subject | work | a creative work (book, film, album, game) |
| subject | event | a specific named event or competition |
| domain | politics | government, law, policy, international affairs |
| domain | sports | sports, games, competitions, athletes |
| domain | arts | arts, entertainment, culture |
| domain | science | science, technology, nature |
| domain | history | historical events, periods, figures |
| domain | business | economy, commerce, companies, finance |
| domain | health | medicine, health, living things |
| domain | media | news media, journalism, publishing |
| domain | religion | religion, belief, mythology |
| form | narrative | a story or account of events told in prose |
| form | record | structured data: results table, roster, stats, list |
| form | commentary | opinion, analysis, or evaluation |
| form | news | a news report of a recent event |
| form | reference | an encyclopedia-style reference entry |
| form | guide | instructions, how-to, or curated overview |
| time | point | centers on a single dated event |
| time | span | covers a delimited period or era |
| time | series | one installment in a recurring series |
| time | lifespan | follows a person or entity across a lifetime |
| space | local | a city or small area |
| space | regional | a region or province within a country |
| space | national | one country |
| space | international | several countries or a defined international circuit |
| space | global | worldwide scope |
| relation | enumeration | lists members, results, or ranked entries |
| relation | comparison | contrasts two or more things |
| relation | lineage | succession, descent, or membership-in-a-line |
| relation | transaction | exchanges, deals, or interactions |
| relation | contest | competition, rivalry, or opposition |
