# Jev retrieval-intent verdict

One `noul` batch per turn decides the retrieval shape before any Lead
planning. Every question is judged **independently** — scores are not a
partition; multiple dimensions may legitimately score high together. The
host resolves collisions (read-more on double-high, conservative fallback
on double-low); the judge never picks a cell.

## State keys

| key | value |
|-----|-------|
| `question` | the user's query, verbatim |
| `mounted` | count of documents mounted for this turn (host fact, echoed for context only) |

## Questions

| id | instructions | true | false |
|----|--------------|------|-------|
| scope_single | Does this question point at ONE specific document — 'this doc', 'the report', a named or implied single file? | the ask is about one document | it spans multiple documents or the library at large |
| scope_multi | Does this question ask across documents or the whole library — comparing docs, 'these files', 'all my notes'? | the ask spans more than one document | it concerns a single document or no document |
| grain_whole | Does this question want WHOLE-document understanding — summary, gist, 'what is this about', main points, walkthrough? | full-body coverage is needed | a targeted lookup would satisfy it |
| grain_partial | Does this question want a SPECIFIC fact, value, section, or localized region — 'chapter 3', 'the tensile strength', 'where is X'? | a focused region/term lookup suffices | only reading the whole body answers it |
| grain_exhaustive | Does this question demand EVERY occurrence be found and enumerated — 'every mention', 'all places where', 'list all'? | traversal completeness is required | a representative top set suffices |
| channel_web | Does answering this require CURRENT or EXTERNAL information beyond the mounted documents — news, prices, docs of public APIs? | external web information is needed | mounted documents alone can answer |
| scope_conversation | Is this question about THE CONVERSATION ITSELF — 'what did we discuss', 'summarize our chat' — rather than any document? | it refers to the conversation, not documents | it refers to document content |
| action_resume | Is this question asking to CONTINUE or RESUME interrupted prior work — 'continue', 'go on', 'keep reading', '接着查' — rather than starting a new ask? | it resumes prior work | it opens a new question |
