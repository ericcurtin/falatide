# Writing course content

The course is plain text in `content/`. Every entry is keyed by meaning and holds the same thing in
English (`en`), European Portuguese (`pt`), Brazilian Portuguese (`br`) and Spanish (`es`), so all
twelve directions come from one source. `cargo test -p falatide-core` names every broken rule.

| File | Holds |
| --- | --- |
| `a1/units/uNN.toml` | One unit: words, lines, orders, notices, a talk and a letter |
| `a1/tips/LANG.toml` | Grammar tips about LANG, written separately for speakers of each other language |
| `a1/can-do.toml` | What a learner can do at A1 |
| `a1/pieces.toml` | What each of the 24 stages of a place wins back: a name, and one line for the page with the result |

## Rules for every text

- `|` separates the model text, which is shown and spoken, from other correct answers. List every
  answer a careful teacher would accept: contractions, a dropped or added pronoun, the feminine form.
- Write what a person in Lisbon, São Paulo or Madrid would say. Never translate word for word. The
  four texts must mean the same and suit the same situation.
- English is neutral, with British spelling. Spanish is from Spain and uses `vosotros` for a group.
- European Portuguese: `tu` with friends and children. With strangers use the third person without a
  pronoun, rarely `você`. `estar a` + infinitive, pronouns after the verb unless something pulls them
  forward (`Chamo-me`, `Não me chamo`), article before names and possessives (`o meu`, `a Lia`),
  current spelling (`facto`, `receção`, `ação`).
- Brazilian Portuguese: `você`, `estar` + gerund, pronoun before the verb (`Me chamo`), Brazilian
  words, `a gente` where natural.
- One idea in each line, two to nine words. Only words taught by then, plus names, articles, basic
  prepositions and forms of known verbs.
- Set `hint` when the prompt leaves open who is meant: `friend`, `polite`, `group`, `woman`, `man`.
- `story` and the lines of `pieces.toml` promise only what the place shows. Its models carry no writing, so no words,
  names or numbers can come back there.

## Fields

- `words`: about 29 in a unit. `kind` is `noun`, `verb`, `adjective`, `phrase`, `number` or `little`.
  Nouns carry their article in pt, br and es, and none in en. `group` joins words that belong
  together; the odd-one-out game needs at least four in a group and a name for it, `group.NAME`, in
  `interface.toml`. Groups that overlap, such as food and fruit, are listed in `round.rs`,
  also those that share a word with two meanings. Leave out a word that does not fit the name of its group.
  `drawn = true` marks a concrete thing that can stand in the 3D world, be picked up and be told from
  every other one at a glance.
- `lines`: 26 to 32 in a unit. `uses` names the words practised. Every word of the unit appears in at
  least one line, most in two. The card of a word shows the shortest line that holds it in any form, or none. `point` names the grammar point shown, with at least five lines each.
- `about`: the words of the unit that each grammar card is about. The card comes in the stage that
  brings the last of them, so choose the words that its examples need. Name words that differ between
  pt and br too where the card explains them: only these are new from one to the other.
- `orders`: something a customer asks for; `items` are drawn words with a count.
- `notices`: a short sign, message, menu or announcement with one question and two wrong answers.
  `heard = true` plays it without showing it. `who` names the person who signs or says it. The question is asked in the player's own language.
- `talk`: a conversation of six to nine steps. Every choice is correct language and plausible to
  pick; choices differ in what happens next, and at least two endings differ, one of them `great`.
  Something mildly funny should happen on the way.
- `letter`: four or five lines of a card, note or form, each with one `[blank]` to type.
