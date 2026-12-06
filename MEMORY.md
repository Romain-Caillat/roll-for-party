# Decision log

Keep decisions in chronological order, oldest first. Leave an earlier entry
as written if a later decision contradicts it. Append the reversing entry,
link back to the original, and add the pair to the Reversals table.

Keep this log out of automatic agent context. Use the documentation pages for
current decisions and read this log when you need their history.

## Reversals

| Original decision | Reversing decision |
|---|---|

## Entries

Use a dated heading with a short decision name so entries can link to one
another. Record each entry in this format.

`date · decision · why · cost · where it lives`

Use an ISO date and link to the page, ticket or code where the decision lives.

### 2026-12-06 · Start Roll for Party

2026-12-06 · Merge party-games and DnD-promptus into one platform on the Devotion stack, and redo the party-games look with PixelLab · one account, one app, one deployment instead of two stacks · both games rebuilt rather than moved · [Project vision](docs/vision.md)

### 2026-12-06 · Adopt doc-kit

2026-12-06 · Project docs follow doc-kit (rules, sheets, tickets, decision log), English everywhere in the repo, discussion in French · continuity across sessions and accounts without a status file · every page fits one screen, checks run before commit · [Documentation map](docs/index.md), `CLAUDE.md`

### 2026-12-06 · Source projects stay read-only

2026-12-06 · Never edit party-games or DnD-promptus from here; read and rebuild · party-games is live and auto-deploys `main` · nothing reused without a ticket · `CLAUDE.md`, *Source projects are read-only*
