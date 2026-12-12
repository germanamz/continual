# Tickets

Each file here is one unit of planned work: a Tusk `ticket` node. The design the work builds
lives in the [design documents](../docs/README.md), and a ticket links to it instead of
repeating it. The rules are K4 to K7, K9 and K10 in
[CONVENTIONS.md](../CONVENTIONS.md#design-documents-and-tickets-k).

## A ticket

A ticket's id is its path without `.md`. A ticket that must land first names the tickets it
holds up with `blocks`. A story's `blocks` hold up every task of the stories it names, so a
task can start when no open ticket blocks it or its story.

| Kind | What it is | File | `points` |
| --- | --- | --- | --- |
| Task | One pull request, workable on its own, with no children | `<number>-<slug>.md` in its story's folder | 1, 2 or 3 |
| Story | Work of 5 points or more, split into tasks that name it with `parent` | `<number>-<slug>.md` in a folder named for its area, the folder numbered in build order inside its epic | none; its size is the sum of its tasks |
| Epic | A milestone whose children are stories, ordered with `order` | `epic.md` in a folder named for the milestone, with no number | none |

```text
tickets/
├── README.md
├── 098-let-a-step-name-the-exit-codes-that-do-not-fail-it.md    a task outside any epic
├── parallel-work/                                               a story outside any epic
│   ├── 101-build-several-tasks-at-once.md                       the story
│   └── …                                                        its tasks
└── first-release/
    ├── epic.md                                                  the epic
    ├── 0-cores/
    ├── 1-library-crates/
    ├── 2-pipeline/
    │   ├── 012-run-a-repositorys-steps-from-continual-toml.md   the story
    │   ├── 013-validate-step-definitions.md                     its tasks
    │   └── …
    ├── 3-built-in-checks/
    └── …
```

A story outside any epic has a folder of its own at the top of `tickets/`, named for its
area, with no number.

## Numbers

Every task and story has a number that no other ticket has, and its file is
`<number>-<slug>.md`. The slug names the ticket's outcome in kebab case, and a story's is its
title. The number is three digits, from one counter for all of `tickets/` whatever the folder,
so a ticket is found by searching for its number and named without its path. An epic has no
number.

A new ticket takes the number after the highest one in use, which this prints:

```sh
ls -R tickets | grep -E '^[0-9]{3}-' | sort | tail -1
```

A ticket keeps its number when it is completed, when its slug is reworded and when it moves
to another folder. A gap that a dropped ticket leaves is not filled. When two pull requests
take the same number, the one that merges second takes the next. A number says which ticket
is meant and nothing of when it is built: `order` and `blocks` hold the build order.

The number on a story's folder is a different one: it matches the story's `order`. When the
order changes, rename the folders by moving their tickets with `tusk node move`, which rewrites
the `parent` and `blocks` edges that name them; relative links in the documents and tickets
are fixed by hand.

## Points

Estimate on the Fibonacci scale, by effort relative to other work rather than by time. As a
guide:

| Points | Typical task |
| --- | --- |
| 1 | One small change in one layer with its tests, such as a new case in a value object or one more setting an existing adapter reads. |
| 2 | One core rule or type, or one port operation added to an existing port and adapter, with its tests. |
| 3 | A new port with its contract suite, fake and first adapter, or the first slice of a core or of one of its feature modules. |
| 5 or more | More than one of these, or a change across a core and several adapters: a story. |

A task is workable on its own, as K9 defines it. A port arrives with the first task that uses
it, and an adapter with the first task that needs it, so no task leaves code waiting for the
next one.

```markdown
---
type: ticket
title: Check comments in any language
status: pending
priority: medium
points: 2
parent: tickets/first-release/3-built-in-checks/030-run-the-built-in-checks-in-continual
blocks:
  - tickets/first-release/3-built-in-checks/038-run-check-steps
---

# Check comments in any language

## Goal

What the change achieves and for whom, in a paragraph, linking to the behaviour in
VISION.md.

## Design

Links to the design-document sections that hold the design, for example
[Built-in checks: comments](../../../docs/built-in-checks.md#comments), relative to the
ticket's own folder.

## Carried over

- What an earlier task left for this one: a nuance to keep in mind, or a link to the open
  question this task settles.

## Behaviours to test

- Each behaviour the change adds, named in domain language.
- Existing behaviour that must keep working.

## Done when

- What a reviewer can check to call the work finished.
- The design documents describe the change, and its planned markers are gone.
```

`status` is required, and so is `points` on a task. `priority` (`low`, `medium` or `high`),
`parent`, `blocks` and `order` are optional.

"Carried over" is there only when an earlier task left the ticket something (K10). A task
that meets a nuance the design does not spell out, or something it leaves ambiguous, adds a
line to the open ticket that will meet it next, in its own pull request. A point the design
leaves undecided is written under "Open questions" in the area's design document, and the
line links to it. A point no open ticket will meet stays an open question, or becomes a ticket
when it is work.

## Status

| Status | Meaning |
| --- | --- |
| `pending` | Planned. Every ticket starts here. |
| `active` | Work has started. |
| `completed` | Finished, set in the pull request that finishes it. |

A ticket can move from `pending` to `active`, from `active` to `completed` or back to
`pending`, and from `completed` back to `pending` when it is reopened. Tusk checks each move
when it writes the file, so change the status through Tusk rather than by hand. Dropped work is
deleted, along with its planned markers in the design documents.

A story is completed when all its tasks are completed, and an epic when all its stories are.
The pull request that completes the last one sets its parent to `completed` too. A parent
that is still `pending` goes to `active` first, since Tusk refuses the move from `pending` to
`completed`. A planned marker that still names the parent marks what another ticket will
build, so it names that ticket instead.

## With Tusk

| To | MCP tool | CLI |
| --- | --- | --- |
| Create a ticket | `tusk_node_create` with `type: "ticket"`, a `title`, `properties: {status: "pending"}` and the body | `tusk node create tickets/<path>.md --type ticket --title "…" --prop status=pending` |
| Change its status | `tusk_node_modify` with `status` | `tusk node modify tickets/<path> --prop status=active` |
| Add a parent or a blocked ticket | `tusk_edge_add` with type `parent` or `blocks` | `tusk edge add --type parent --source tickets/<path> --target tickets/<parent>` |
| List the open tickets | `tusk_run` with alias `open-tickets` | `tusk run open-tickets` |
| List the tasks that are ready to start | `tusk_run` with alias `ready-tickets` | `tusk run ready-tickets` |
| List a ticket's children | `tusk_query` with filter `type=ticket AND parent-> id=tickets/<path>` | `tusk query 'type=ticket AND parent-> id=tickets/<path>'` |
| List everything under an epic | `tusk_query` with filter `type=ticket AND parent->+ id=tickets/<epic>` and `take: 500` | `tusk query 'type=ticket AND parent->+ id=tickets/<epic>' --take 500` |
| Find its planned markers | `tusk_query` with filter `names-path=tickets/<path>.md*` | `tusk query 'names-path=tickets/<path>.md*'` |
| Size a story or an epic | `tusk_query` with filter `type=ticket AND points=* AND parent->+ id=tickets/<story>` and `take: 500`, adding the `points` | `tusk query 'type=ticket AND points=* AND parent->+ id=tickets/<story>' --fields id,properties.points --take 500` |
| Check the rules | `tusk_doctor` | `tusk doctor` |

The trailing `*` in the marker query makes it a glob, which matches the ticket's own path. A
plain path would also match every page that names the `tickets/` folder. A query returns its
first 50 rows unless `take` asks for more, so the queries that list or size an epic set it.
