---
name: plain
description: Makes French documentation, rules, tickets, messages, and recaps shorter and plainer by cutting filler and AI writing habits while keeping the meaning. Use when the user says "/plain", "rends ça concis", "enlève le blabla", "ça sent l'IA", or "dégraisse ce texte", and on your own before committing documentation or a ticket.
---

# Edit French prose for brevity

Look for the patterns below and rewrite only the affected passages. Keep the meaning and tone.
The result must be **no longer than the original**.

## Keep intact

- The markers 🔴 ⚠️ ⛔ ⚡ and the labels **MESURÉ**, **DÉDUIT**, **NON MESURÉ**.
- Bold template labels such as `**État** :` and `**Règle** :`. They are part of the structure.
- Code, diagrams, paths, ticket names, and exact error quotes.
- Safety warnings and destructive actions.

## What to cut

**Substance**
- Unsupported claims of importance (« joue un rôle clé », « marque un tournant »). Give the fact or cut the claim.
- Vague attribution (« les experts », « on dit que »). Name the source or cut the claim.
- Conclusions that repeat the text and generic closing phrases (« En somme… », « Au final… »).

**Vocabulary**
- AI stock words (« crucial », « essentiel », « véritable », « incontournable », « robuste », « fluide », « holistique », « synergie », « levier », « écosystème », « plonger dans », « naviguer », « mettre en lumière », « tirer parti »). Use a plain word.
- Replace « sert de », « se positionne comme », and « s'impose comme » with « est ». Replace « dispose de » and « bénéficie de » with « a ».
- Keep one term for each thing and reuse it.
- Replace metaphorical jargon (« socle », « pierre angulaire », « boussole », « colonne vertébrale ») with a concrete word.

**Phrasing**
- « Non seulement X, mais aussi Y », « Ce n'est pas X, c'est Y ». Say Y.
- Forced groups of three adjectives or examples. Use as many as needed.
- « De X à Y » without actual bounds. List the items.
- Use active voice when the actor is known.
- Replace weak adverbs (« vraiment », « clairement », « simplement », « efficacement ») with a precise verb or a number.
- Replace impressions (« l'expérience est plus agréable ») with a mechanism or a number. Cut the sentence if neither is available.

**Formatting**
- Replace repeated em dashes with commas, colons, or periods.
- Reserve bold for what the reader should see first.
- Remove decorative emojis and use sentence case for headings like « Majuscule À Chaque Mot ».
- Use the section title in place of a section symbol or number.

**Chatbot habits**
- Cut openings (« Excellente question », « Bien sûr ! », « Voici… ») and closings (« N'hésitez pas… », « J'espère que… »).
- Cut flattery and answer directly.
- Replace stacked hedging (« il semblerait que cela pourrait ») with one qualification or a proof label.
- Cut announcements and descriptions of the method. Give the result.

**Filler**
- Cut « Il est important de noter que », « Il convient de souligner », « dans le cadre de », « au niveau de », and « afin de », or use « pour » where it fits.
- Cut preambles that restate the request.

## Documentation pages and tickets

- Follow the `docs/README.md` template. Keep fields in order, diagrams to at most 15 lines, and lists to at most 5 bullets.
- Keep the central statement (« Règle », « Solution », « Objectif ») to one to three sentences.
- Address the reader as a customer. Describe what the player or Author sees instead of naming functions.
- If the project has `bun run check:docs`, run it after rewriting.

## Output

Return the rewritten text. If asked, add a short list of the patterns you cut.
