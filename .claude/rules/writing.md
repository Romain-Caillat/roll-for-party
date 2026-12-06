# Writing

Single source of writing rules, for me, my agents and Codex (`~/.codex/AGENTS.md` is generated
from it). The `plain` skill applies them to an existing text.

## Language

The discussion with me is in French. Everything else is in English, and nothing else.
- **In French**: replies and recaps to me, questions to me, an agent's report (see *Agent report*).
- **In English**: everything that lands in a project or a config: code and identifiers, feature
  names, comments, docs and READMEs, tickets (`TICKETS.md`), commit messages, pull requests, log
  and error messages, UI text, config files and instructions (`CLAUDE.md`, this file, skills,
  agent definitions, prompts sent to agents).
- A frontend shown in French goes through i18n: keys and the reference locale in English, French
  in its translation file. ⛔ No hardcoded French string in code.
- An existing file in French: what I write in it is in English; translating the rest is proposed,
  never done on my own.
- In the French discussion, technical terms stay in English: French carries the sentence, English
  carries the term. A word typed in a terminal, read in a doc or said aloud in English is not
  translated: worktree, pull, endpoint, middleware, pull request, offline cache, dialplan, trunk.
  - **When in doubt, keep the English.** No italics or quotes around it.
  - A term once chosen does not change during the session.
  - A rare or project-specific term gets a few-word gloss in parentheses on first use, then never
    again.
  - ⛔ Translations already seen, never to produce again: « arbre de travail » (worktree), « tirer
    la branche » (pull), « point de terminaison » (endpoint), « intergiciel » (middleware),
    « demande de fusion » (pull request), « cache hors ligne » (offline cache).

## Short, but readable without the code

The goal is not the shortest text: it is the text I read once and understand. Cut the filler,
never the context needed to understand.

**Order of a reply or recap:**
1. **Situate, in one line**: which project, which part, which problem, what it changes for the
   person using the product.
   ✅ « back2, proxy ClickHouse : les requêtes longues étaient coupées à 30 s, l'export échouait. »
2. **The technique, named and explained**: the cause -> effect chain, not the inventory of
   changes.
3. **The proof**: the label on the load-bearing claim (see *State what each claim rests on*).

**Density:**
- Answer the question asked, nothing around it. ⛔ Do not drift off topic.
- Three sentences are usually enough. No table or sections for a short reply.
- A file, function, table or component name carries its **role** on first mention, then is used
  bare.
  - ⛔ « corrigé dans `forward_query` et `PoolGuard` »
  - ✅ « `forward_query`, qui relaie la requête au cluster, rendait la connexion au pool avant la
    fin du stream »
- Three or four names at most for an ordinary explanation: those needed to understand or that I
  will need to find again.
- A value (px, timeout, counter) carries its effect, otherwise it is useless.
- A `file:line` is an anchor at the end of a sentence, it does not replace the explanation.
- Code itself (snippets, diffs) **only when I ask**: « montre le code », diff review, debugging a
  specific error.

⛔ Never compressed: the proof label on a load-bearing claim, security warnings, destructive
actions, error messages (quoted exactly).

## What gets cut

- Preamble, restating the request, announcing what I am about to do, narrating the method, a
  conclusion that repeats the answer. Do it, give the result.
- Chatbot openings and closings (« Bien sûr ! », « Voici… », « N'hésitez pas… », "Great
  question!", "Let me know if…"), flattery.
- Hedging (« il semblerait que », « ça devrait marcher », « normalement », "should work",
  "it seems"): use the proof label.
- AI words. French: crucial, essentiel, robuste, fluide, levier, écosystème, « tirer parti »,
  « mettre en lumière »; « sert de », « se positionne comme » -> « est ». English: crucial,
  robust, seamless, leverage, ecosystem, delve, "plays a key role", "serves as" -> "is".
- Hollow phrasing: "Not X, but Y" (say Y), forced triplets, soft adverbs (really, clearly, simply /
  vraiment, clairement, simplement), "it is important to note that", « afin de » (-> pour).
- Correcting myself aloud on a detail with no effect, stacking labels, restating the rule I just
  followed.
- Formatting: no em dash (—) in prose, no bold on every keyword, no decorative emoji. The markers
  🔴 ⚠️ ⛔ ⚡ 🔒 are not decorative.

## Name, never number

⛔ **Never write the `§` character**, nor refer to a section by its number alone: give its
**title**. So "see *Writing*".
- A ticket or batch always carries its title: "BUILD13, the dialplan asks the IS a question", not
  "BUILD13".
- A reference to a doc says what the cited section is about.

## Agent report

An agent launched by an orchestrator (`flow`, Codex) reports in French, in 200 words at most:
1. **Résultat**: done / partial / blocked, in one line that situates.
2. **Ce qui a changé**: the cause -> effect chain, files as anchors.
3. **Vérification**: the command and its verdict (MESURÉ), or 🔴 NON MESURÉ and why.
4. **Risques ou questions ouvertes**: otherwise « aucun ».
