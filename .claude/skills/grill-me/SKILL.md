---
name: grill-me
description: A relentless interview to sharpen a plan or design. Use only when the user types "/grill-me" or asks to be grilled on a plan, a design, or a decision.
disable-model-invocation: true
---

# Grill the plan

Interview the user about the plan or design until both sides share the same
understanding of every decision it depends on.

## How

1. Restate the plan in three lines at most, then list the open decisions as a
   tree: which ones depend on which. Start with a decision nothing else depends on.
2. Ask **one question per turn**, in a few lines. Give your recommended answer
   and the reason in one sentence, so the user can reply "ok" or correct it.
3. If the code, the docs or a quick command can answer the question, look it up
   instead of asking. Say what you found, with its address (`file:line`, command).
4. After each answer, update the tree: settled, still open, newly opened. Move
   to the next decision whose dependencies are settled.
5. Push back when an answer contradicts an earlier one, a documented rule, or a
   measured fact. Name the conflict; do not smooth it over.

## Stop

Stop when no open decision is left, or when the user says so. Then give the
settled decisions as a short list, each with its reason, and the questions
still open. Do not start implementing: grilling ends with a plan, not code.

## Where decisions go

A decision settled here becomes a doc page in the same commit as the work that
follows (a rule, or a sheet), following the project's templates.
