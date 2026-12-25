---
name: judge
description: Settle a Magic rules question with the Judge Agent - a Fable agent on high effort, asked as a player in a paper game would ask, with nothing about the engine. Use whenever the Comprehensive Rules and the official rulings leave a question open, seem to contradict each other or can be read two ways - while implementing, reviewing or fixing a card or a mechanic, by any agent, directly. What the judge can't settle is deferred to the owner's ruling.
---

# Asking the judge

Whoever has the question asks it: an implementing or a review agent calls the judge itself, without going through its
coordinator (owner, 2026-12-25).

## 1. Is it a question?

Read the card, its rulings and the rules first (`python tools/maintenance/scryfall.py "Card"`,
`cr.py <rule>` beside it), and `docs/rules-exceptions.md`. What
they plainly answer needs no judge. Ask when they are silent, when two of them disagree, or when you find yourself choosing
between readings or settling it by analogy.

## 2. Put it as a player would

The judge must not be able to tell that a program is behind the question, or which answer would suit it. Write the question
as if it came up in a paper game:

- The game: who controls what, what has happened, what is on the stack, by the cards' real names - then "what happens?".
- No engine, code, test, scenario, bug, pull request or agent; no file names; not what we do today.
- Neither the answer you expect nor your reasoning. Don't say which rules or rulings you found: the judge finds its own.
- Real, printed cards only, and one question to a judge. Two questions are two judges.

> Player A controls Gargantuan Slabhorn and Peter Parker. A activates Peter Parker's last ability and it resolves, so Amazing
> Spider-Man is now face up. Does Amazing Spider-Man have trample and ward {2}?

## 3. Start it

With the Agent tool: `subagent_type: "judge"`, and the question alone as the prompt. Its model (Fable), its effort (high) and
its instructions are in `.claude/agents/judge.md`. If that type isn't listed, start `general-purpose` with `model: "fable"`
and `effort: "high"`, and give it the body of that file (without its header) followed by the question. If you have no Agent tool, put
the question, written as above, in your report: whoever started you asks the judge.

It runs in the background and takes about five minutes. Go on with what doesn't depend on the answer, but don't send your report
before the answer has come: once you have stopped, nobody reads it.

**Don't end your turn to wait for it:** a stopped agent loses its worktree slot, and every command after that is refused. When
nothing else is left to do, wait with short foreground commands (`sleep 60`, one per call): the answer arrives between two of
them.

The judge joins no worktree and needs no token.

## 4. Act on the answer

- **SETTLED:** check that the rules and rulings it quotes say so (`cr.py`, `scryfall.py`; a web page through the fetch
  tool), then follow it. The card's or the function's
  comment cites those rules and rulings, never the judge. If a quote isn't there or doesn't carry the answer, it is unclear.
- **UNCLEAR:** it is the owner's to rule on. Don't pick a reading, and don't ask a second judge in the hope of another answer.
  Your report carries, under "For the owner": the question as you asked it, each reading with what happens under it, the
  judge's lean, and what waits on it. A coordinator passes these on to the owner, all together, and goes on with
  everything else; only a change that needs the answer is held back from landing.
