---
name: context-claude
description: Reports context usage for the current session, equivalent to /context, which is not displayed in VS Code's Agent window. Prepares a manual handoff on request. Use when the user says "ou j'en suis niveau contexte", "combien de contexte reste", or "/context ne marche pas", or asks to compact the conversation.
---

# Context report

## 1. Measure

Run the command as written:

```bash
python3 .claude/skills/context-claude/ctx.py --cwd "$PWD"
```

The script reads the session's JSONL transcript (`~/.claude/projects/<cwd slug>/`)
and uses the `usage` field returned by the API for the last assistant response.
Context usage = `input_tokens + cache_read_input_tokens + cache_creation_input_tokens`.

Use `--transcript FILE` to target another session or `--json` for raw output.

Return the output as-is, then add one line interpreting it. Label the figures:

- **MESURÉ** for total usage, percentage, baseline overhead, context window, and turn count.
- **ESTIMATED** for the breakdown by category. It uses character counts at about 3.7 characters
  per token. Never present it as exact.
- Say that the 92% auto-compaction threshold comes from observation and is undocumented.

Say explicitly when the report covers a session other than the current one.

## 2. Compact

⛔ A skill cannot trigger harness compaction. The context belongs to the harness process.
Never imply that the script can compact it.

Use these options in order:

1. **Native `/compact`.** This is the only way to trigger compaction directly. It needs no TUI
   rendering and may work in the Agent window even when `/context` fails. Suggest it first and
   let the user try it.
2. **Auto-compaction.** It runs at the threshold. The report shows the remaining margin.
   No action is needed.
3. **Manual handoff**, if the user wants to stop now and choose what carries over. Write a
   handoff note to `~/.claude/context-handoff-<session>.md` with:
   - the current goal and progress
   - decisions and their reasons
   - files touched, with `path:line` references
   - remaining work in order
   - pitfalls encountered

   Then tell the user to start a new session and point it to the file. A fresh session starts
   with only the baseline overhead (about 24k here), which saves more context than compaction.

Skip the handoff note if the user asks only for the report.
