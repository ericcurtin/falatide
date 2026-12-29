# The rules

How each exercise works, what it is worth, and when things come back. `crates/core/src/play.rs` holds
these rules, and `crates/core/tests/rules.rs` checks them.

## The exercises

| Exercise | What you do | If it is not right |
| --- | --- | --- |
| Bottle catch | Hear a word and choose its meaning, later its spelling | You see the right one and what your choice means |
| Lookout | Find the thing you hear | You see what the thing you touched is called |
| Nipper's swap | Find the one that does not belong | You are told what the other three have in common, also when you are right |
| Causeway | Lay a sentence. Every correct order counts | The first wrong piece is named, the right start stays, and you try once more |
| At the counter | Put what you hear on the tray | The customer repeats the order and says whether a thing is wrong, the number is wrong or something is missing. You try once more |
| A chat | Choose what to say. Every line is correct, but each leads somewhere else | Nothing is wrong. The endings you have seen are kept, and there is always a way to one |
| Echo | Hear a line, say it, and judge yourself | It never counts against you, and you can skip it when you cannot speak |
| Message in a bottle | Read and answer, then write words and fill gaps | One letter off: you see how far it was right and try once more |
| Harbour test, on land Test | A bit of everything from one unit | The words you missed come back soon |
| High tide, on land Old friends | Words you have met before and are about to forget | As in the exercise it is asked in |
| Exam | 48 tasks and five to say, in five parts, one try each, no help | You see what went well and what to look at again, for each can-do |

New words come in the order of the course, each right before the first task that needs it. A task with
several new words waits until all of them have been shown. A grammar card comes in
the stage of the words it is about, once these have been shown and tried. Between the two kinds of
Portuguese a card can be about none of the new words. It then comes right before a sentence that shows it.

Whatever a stage is called, its own game comes as one of the first three tasks and is at least half of them. Nobody
does the same more than five times in a row; beside the water, words on bottles and words on boards count as two
things. The exam is an exception, because it goes from skill to skill. The very first round is short: ten tasks,
of which the fifth asks for the four words that were just learned, and the last one is a whole sentence of new words.
`crates/core/src/mix.rs` puts the tasks in their order.

What there is to do stands beside the task in one line, the first time an exercise comes, and goes when
an answer was right. Until then no time runs out. Afterwards the line is behind the question mark.

## Without a recording

Not every word and line has a voice in every language. Nobody is asked to hear or repeat what has none:

- A word is read instead, or its meaning is given and the word is chosen.
- Orders and announcements are read. That does not count as understood by ear.
- Echo takes the lines that have a voice. Where these run out, you lay the line or write one of its words.
- The exam opens only with recordings for all of its parts, and with voices on. It asks for nothing that has none.
- A harbour test can do without, and then says that listening was not tested.
- A round that was cut off is fitted again to the recordings that are there when it goes on.

The same holds when voices are switched off.

## Writing

- Capitals, punctuation and spaces do not matter. A name without its capital is right, with a note.
- A missing accent or hyphen is right, with a note, unless that makes another word of the course:
  `pais` (parents) is not `país` (country).
- Any answer a careful teacher would accept is right, and yours is the one shown: `obrigada` stays
  `obrigada`. A noun may go without its article, but not with a wrong one.
- One letter off gets a second try. In a word of three letters that is only a letter left out.
- Another real word is never right, even if only one letter differs.

## Time

Choosing takes 11 to 20 seconds. Sentences and orders get more time the longer they are. Tests give
twice as much. Reading, writing and speaking have no limit, and "No time limits" in the settings
removes them all. When time runs out, what you have laid or put on the tray still counts if it is
right. After two run-outs in a row the clock waits for you.

A touch goes on as soon as the answer has been shown, and after a new word as soon as it has been heard.
Without one everything takes its time.

## Points

| For | Points |
| --- | --- |
| A right answer | 10 |
| Right with help, at the second try, or when a missed task comes back | 5 |
| Each step of the longest run of right answers | 2 |
| A round of five or more right answers without mistakes or help | 20 |
| A new stage | 30 |

A half answer keeps a run going but does not make it longer. A mistake ends it. Leaving a round early
gives no points, but what you learned is kept.

## What comes back when

- A task you miss comes back once, at the end of the same round. Tests are the exception.
- Each word has two memories: understanding it, and using it yourself. Grammar points have one too.
  A word that comes again is asked for the one that is due, or for the weaker one. Whoever uses a
  word right understands it too.
- After each answer the game works out when you would begin to forget, and asks again about then: after
  minutes for a missed word, after days for a new one, after months for one you know well.
- An answer with help, at a second try or without its accents counts as "hard", and comes back sooner.
- Of the four sentences to lay in a harbour test two were practised that day and two were not.
- Sentences and notices that did not come yet today are taken first. No sentence of a unit comes more
  than three times in one evening, unless it is missed. An exam that is tried again asks first for what did not come in the last ones.
- In one round a word can move up only once. A later mistake still counts.
- On the day a word was learned it may come again within the rounds. It counts as an old word from the day after.
- The next stage comes first. Only once a day, when 14 old words are due, these come before it. After
  two more stages they are offered beside the next one, as long as 14 are due, never twice in a row and never with a
  number.
- Whoever forgets a lot, less than 80% right among at least 20 old words in the last days, gets that offer after every
  stage.
- Old words are played where the player is. In the harbour that is called high tide, on land old friends.
  Afterwards the lamps of the town burn for the rest of the day.
- A sentence to lay says whom it is for where the language learned has another word for each and the prompt does not tell.
- No sentence to lay in a stage comes before the cards of its words.

## Passing

- The test of a unit, the harbour test, needs 75%. A second try counts half, and speaking does not count.
- The test of a unit is open from the start, for those who know it already. If you pass, its words come by
  among the old words to be checked. If you do not, words you have not met yet are taught as new.
- The exam needs 36 of its 48 tasks, which is 75%, and at least 7 of 12 in each of listening, reading, sentences and
  writing. You judge your speaking yourself or skip it, so it is shown but does not count.
- After that the player has the badge of A1. It is not an official certificate. From then on old words come first when
  some are about to fade, everything else is free, and the exam can be taken again.

## The exam

`crates/core/src/exam.rs` holds its table, and `crates/core/tests/exam.rs` checks it over all directions and many draws.

- Every exam asks for every can-do of the level. `docs/can-do.md` says with how many tasks.
- It has five parts: listening, reading, sentences, writing, speaking. Before each of them is a pause. What is answered
  stays answered when somebody leaves or closes the game, and the open task comes again. Nothing can be tried twice.
- 16 of the 48 tasks are met nowhere else: three questions on lines that are heard, two written directions, six times what
  to answer to somebody, two gaps in a new form, and three whole sentences to type. Everything in them is known from the course, but not what to do with it.
- What is heard may be heard again as often as one likes, also slowly where a slow recording exists (few in Spanish, only some in
  Brazilian Portuguese): A1 is following slow, clear speech. There is no other
  help. Replies, sentences to lay and orders have twice the time of a round.
- In a whole sentence one wrong letter is forgiven, with a note, unless it makes another word. In a single word it is not.
- To speak, the meaning stands there first. You say it, then you hear the voice, and then you judge.
- The result shows each can-do as "went well" or "look at again". One to four tasks are too few to say that somebody cannot do it.
- An open exam has a place of its own in the save, one in each direction. Other rounds, another language and an update leave
  it alone. It goes when it is finished, or when the player begins again. It does not get too old: every answer was given
  without help, and the badge bears the day on which the exam was finished.
- The exam between the two kinds of Portuguese asks only for what is wrong in the other country if one writes as at home.
  It has three parts of twelve: hear a word and choose your own for it, type words, and type six gaps and six whole
  sentences. It needs 27 of 36 and at least 7 in each part. It does not test whether you sound like the other country.

Why these limits: somebody who only guesses, one in three where there are three answers, never passes in practice. If every
task went right with the same chance, 97 of 100 learners who get 85% right would pass at the first try, 55 of those with
75% and 9 of those with 65%. Real tasks are not all equally hard and not independent, so these numbers helped to choose
between limits and are no promise.

## Levels and badges

- There are six levels, A1 to C2, as in the Common European Framework. `crates/core/src/level.rs` says which of them have a
  course, and nothing else does. A level without one is shown as not there yet.
- The exam of a level gives its badge. It belongs to the language learned, whatever it was learned from, and it tells the day
  of the first passed exam, the language it was learned from then and the best result. The two courses between the kinds of
  Portuguese have a badge each, without a level.
- Nothing else gives one: no time, no points, no stage and no test of a unit. Nothing takes one away: no worse exam, no
  damaged part of a save and no older version of the game that opens it in between.
- Who passed the exam before there were badges gets one at the next start, with that day as its date.
- The plan counts with the usual hours of study from nothing to a level: 90, 190, 370, 600, 800 and 1,200. Cambridge
  English gives 90 to 100, 180 to 200, 350 to 400, 500 to 600, 700 to 800 and 1,000 to 1,200 guided hours
  (support.cambridgeenglish.org, "Guided learning hours", read on 29 December 2026). They are for English, and only a
  guide: for other languages and other learners it can be more.

## What comes back to the town

- Every place has 24 pieces, such as the crab or the bakery: one for each of the eight stages of its three units.
  Between the two kinds of Portuguese a place has a third of the stages, and each wins three.
- A right answer paints a part of the piece of its stage, and the last one completes it. In a test the answers paint
  up to 90%, and the rest comes when it is passed. Passing the test of a unit wins all of its pieces.
- What is painted stays, also when a round is left early or a word is forgotten. Playing a stage again can only add to it.
- The result shows the piece with one line about it, or its name and how much of it has its colours. Some pieces
  move from then on.
- Old words and the exam paint nothing. After old words the lamps burn.
- Whoever played before there were pieces keeps all the colour they had, and the stages that are left win the rest.

## The title page

Below the name of the game stands where the story is, in this order:

1. When to come back, for those who have just stopped for today.
2. A greeting, on the first start of another day.
3. Once every place is won, that all words are back, and after the exam that they are the player's too.
4. The line of the piece of this place that came back last.
5. In a new place, that the one before it shines again and that the words are still missing here.
6. At the very beginning, that the tide took every word, and which language one learns here.

## The end of a unit

A unit begins with one line about what you will be able to do, and passing its harbour test for the first
time ends it with the same line, the words you met and the story of what is back in the town. There it is as easy to
stop for today as to go on. The title page then says when the first words want to be seen again, which is
tomorrow at the earliest. Whoever comes back on another day is welcomed with one line, never the same twice in a row.

When the rest of the voices has to be fetched, that is offered on a card of its own after the result, or on the title
page.
If progress cannot be saved, a card says so once after each start, and the round goes on.

## For contributors

`Play` runs a round and `Maker` makes one. A scene asks `Play::now` what to show, hands over what the
player does, and gets an `Outcome`: right or not, what to show and say, how the character feels, and
the points. Neither reads a clock or rolls dice; time and seed are passed in. A `Play` can be kept in
`Save::round` at any moment and goes on later.
