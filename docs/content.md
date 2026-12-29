# Writing course content

The course is plain text in `content/`. Every entry is keyed by meaning and holds the same thing in
English (`en`), European Portuguese (`pt`), Brazilian Portuguese (`br`) and Spanish (`es`), so all
twelve directions come from one source. `cargo test -p falatide-core` names every broken rule.

| File | Holds |
| --- | --- |
| `a1/units/uNN.toml` | One unit: words, lines, orders, notices, a talk and a letter |
| `a1/tips/LANG.toml` | Grammar tips about LANG, written separately for speakers of each other language |
| `a1/can-do.toml` | What a learner can do at A1 |
| `a1/exam.toml` | What comes only in the exam |
| `a1/pieces.toml` | What each of the 24 stages of a place wins back: a name, and one line for the page with the result |
| `interface.toml` | The texts of the game itself, by key |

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
- `story` and the lines of `pieces.toml` promise only what the place shows: what stands still does not run, ring or
  sway. Its models carry no writing, so no words, names or numbers can come back there.
- A name in `pieces.toml` has 3 to 26 letters and no full stop, a line 15 to 42. Both have one text only, without `|`,
  and no two in a place are the same.
- Men say `obrigado`. Women and the player say `obrigada`, because the player has a woman's voice in Portuguese.
- The game uses every text of `interface.toml`, and has one for every key it asks for. A test compares the two. A key
  has a dot, such as `plan.goal`, unless it is handed straight to a function that shows a text.

## Grammar cards

A card in `a1/tips/` has a title and a text. Its first sentence is the rule and is shown large, so it has to say the point.

- A card is a rule, two or three examples, and at most a few short sentences between them. It has to stay below the chin of
  the one who tells it on a screen of 360 by 640: a test counts how high it gets. If there is more to say, leave out the
  warning that only repeats the rule, or say it on a later card.
- The first three cards of every direction are one sentence and two examples, because they come after a handful of words.
- A sum is a line of its own, without a full stop: `*de* + *o* = *do*`. Inside a sentence it could be
  broken into two lines.
- Pairs save room: `fal*o*, fala*s* = I speak, you speak`.
- An example is a line of its own, `Example. = Meaning.`, or follows a colon at the end of a line. What comes after the
  meaning is told as an explanation again.
- Every example has stars around what shows the point, and that is shown bold and in colour: `*Gosto de* peixe. = I like fish.`
  The stars themselves are never shown.
- In a sentence each word and each ending of the language learned that is named has the same stars: `With Brazil, *de* joins the
  word for “the” and becomes *do*.` A word of the reader's own language, and a form that is wrong, is in quotation marks instead:
  “ ” in en and br, « » in pt and es. A test finds a named word that has neither.
- Mark what the card is about and nothing beside it: `Quero *este* bolo.` on the card about `este`, not `bolo`. An ending can stand
  alone: `fal*o*`, `médic*a*`.
- Leave spaces and signs outside, except a question mark or `'s` that is the point itself. Do not mark a whole example of several words.

## Fields

- `words`: about 29 in a unit. `kind` is `noun`, `verb`, `adjective`, `phrase`, `number` or `little`.
  Nouns carry their article in pt, br and es, and none in en. `group` joins words that belong
  together; the odd-one-out game needs at least four in a group and a name for it, `group.NAME`, in
  `interface.toml`. Groups that overlap, such as food and fruit, are listed in `round.rs`,
  also those that share a word with two meanings. A single doubtful word stands there too (`ALSO`), and a group that belongs
  to another one, but not the other way round (`WITHIN`): the crab's puzzle has one answer that nobody can dispute. In a group
  of nouns and verbs, two of one `kind` and one of the other never lie beside a third of the first. Leave out a
  word that does not fit the name of its group.
  `drawn = true` marks a concrete thing that can stand in the 3D world, be picked up and be told from
  every other one at a glance.
- `lines`: 26 to 32 in a unit. `uses` names the words practised. Every word of the unit appears in at
  least one line, most in two. The card of a word shows the shortest line that holds it as it stands there, else in
  another form, else none. `who` says it. `point` names the grammar point shown, with at least five lines each.
- `about`: the words of the unit that each grammar card is about. The card comes in the stage that
  brings the last of them, so choose the words that its examples need. No sentence with its `point` is asked before it: they
  wait for that stage, so with a word of the last stage the whole point starts late. Name words that differ between
  pt and br too where the card explains them: only these are new from one to the other.
- `orders`: something a customer asks for; `items` are drawn words with a count.
- `notices`: a short sign, message, menu or announcement with one question and two wrong answers.
  `heard = true` plays it without showing it. The question is asked in the player's own language. `who` names the person
  who says it, and it is spoken in that voice: whoever signs it, says their own name first, or is asked about, as in
  "What is Bruno out of?". Without `who` the voice of the player reads it. The picture never shows who speaks.
- `talk`: a conversation of six to nine steps. Every choice is correct language and plausible to
  pick; choices differ in what happens next, and at least two endings differ, one of them `great`.
  Something mildly funny should happen on the way.
- `letter`: four or five lines of a card, note or form, each with one `[blank]` to type.
- `can`: the can-do that a notice, an order or a letter tests, by its id in `can-do.toml`, or two; the first one counts. A line has
  it only if the exam may ask for it, and the skill says how: interaction to put in order, with four pieces or more in every
  language, writing to type as a whole, speaking to say. Give a line to writing only if it is short and you are sure that every
  good wording is listed. Not one with a number, which somebody types in figures.

## Only in the exam

About a third of what counts in the exam is never asked anywhere else, so that nobody passes from memory. It is in `a1/exam.toml`.

- `replies`: somebody says the line `hear`, and the player chooses what one answers. All four are lines of the course, by their ids,
  so they have their texts and recordings already. Exactly one answer fits. The wrong ones are wrong for their sense in all four
  languages, never for a slip of spelling or grammar. Ask yourself of each: could a friendly person answer that? Then it is not wrong.
  Another person answers than the one who asks.
- `heard`: a question in the player's own language on one line of the course that is heard and not shown.
- `notices` and `letters`: as in a unit. These notices are to be read, and have no recording.
- A test counts that there is at least three times as much for each can-do as one exam takes.
