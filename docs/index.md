# Documentation map

[Project vision](vision.md) describes the product on one page. The documentation
chain connects each guarantee with its implementation and open work.

```text
Rule  -- Resolved by --> Sheet -- Tickets -----> Ticket
Rule  <------ Resolves -- Sheet <----- Implements -- Ticket
```

## House rules

- Group rules by the object the product manages and sheets by the piece that runs.
- Keep one fact in one page. Cite it by page title or heading name.
- Turn a decision made in conversation into a page in the same commit.
- Rewrite a changed page in place and let Git keep its history.
- Edit states in page fields, then regenerate the index tables.

A rule with no linked sheet exposes an implementation gap. Record a technical
constraint that would change a guarantee as a rule to define.

## Rule domains

| Domain | What the product manages |
|---|---|
| [Games](rules/games/index.md) | The platform as a whole |
| [Accounts](rules/accounts/index.md) | Who a player is across games |
| [Sessions](rules/sessions/index.md) | A running game players create and join |
| [Devices](rules/devices/index.md) | The screens players use |
| [Evenings](rules/evenings/index.md) | A planned evening of several games |
| [Look](rules/look/index.md) | What the games look like |

## Platform pieces

| Piece | What runs |
|---|---|
| [Server](platform/server/index.md) | Backend: accounts, sessions, game state |
| [Client](platform/client/index.md) | The app players open |
| [Art](platform/art/index.md) | Asset production with PixelLab |
| [Tooling](platform/tooling/index.md) | Build and development environment |

Open work: [Tickets](tickets/index.md).

## Templates

Start with `# Title`. Leave a blank line before each field, written
`**Name** : value`. Keep pages to 45 lines, fences to 15 content lines,
and bullet lists to five consecutive items.

### Rule in `rules/<domain>/`

A rule describes what the system guarantees. **Details** and **Example** are
optional. Use **Question**, **Options**, **Recommendation** in place of
**Rule** to record an open decision.

````markdown
# Exports preserve column order

**State** : settled · 2026-01-15

**Rule** : A CSV export lists columns in the order selected by the user.

**Diagram** :

```text
Selected columns [Name, Date] -> CSV header Name,Date
```

**Example** : Selecting Date before Name gives the header Date,Name.

**Why** : Users can reuse the same column mapping in their import tools.

**Impacts** : The export worker must preserve the order supplied by the request.

**Resolved by** : [CSV column mapping](../../platform/export-worker/csv-column-mapping.md)
````

### Sheet in `platform/<piece>/`

A sheet describes how a running piece makes the rule true. **How**, **Limits**
and **Why** are optional. A sheet can use the same open-decision fields in
place of **Solution**.

````markdown
# CSV column mapping

**State** : provisional · 2026-01-15

**Resolves** : [Exports preserve column order](../../rules/exports/exports-preserve-column-order.md)

**Solution** : The export worker writes the CSV header and rows from the same ordered list of columns.

**Diagram** :

```text
Request columns -> ordered column list -> header and rows
```

**How** : Read each row's values in the order of the list.

**Tickets** : [`EXPORT1`](../../tickets/exports/EXPORT1-keep-selected-column-order.md)
````

### Ticket in `tickets/<block>/<ID>-<slug>.md`

A ticket describes verifiable work. Use `# ID · Goal` as its title and start its
filename with the same ID. **Diagram** is optional.

````markdown
# EXPORT1 · Keep selected column order in CSV exports

**State** : to do · First release

**Implements** : [CSV column mapping](../../platform/export-worker/csv-column-mapping.md)

**Goal** : A user can select any column order and see it in the downloaded CSV.

**Scope** :

- Pass the ordered column list to the export worker.
- Use that list to write the header and each row.

**Done when** : Exporting Date before Name yields the header Date,Name and values in that order in every row.

**Start** : Use the existing CSV writer and the column list from the export request.
````

## States

```text
Rule and sheet: to define -> provisional · date -> settled · date
Ticket:         to specify -> to do -> in progress -> archive/tickets/
                                          |
                                          +-> blocked · reason
```

Append a milestone to any ticket state with ` · <milestone>`. Move a finished
ticket to [the archive](archive/README.md) under `archive/tickets/`. Remove it
from the sheet's list of open tickets and regenerate the indexes.

## Checks

Run from the project root.

```sh
python3 scripts/doc_kit.py index --write
python3 scripts/doc_kit.py check
python3 scripts/doc_kit.py citations --check
```
