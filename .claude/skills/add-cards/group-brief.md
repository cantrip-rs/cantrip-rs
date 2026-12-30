# Group brief (one agent, a group of related cards)

A group is 10 to 20 cards that share mechanics, on one issue (N) whose checklist names them, built by one author in one
worktree and read by one reviewer. Everything in `author-brief.md` (or `reviewer-brief.md`) holds for each card of it - exact to
the rules, every line of its file run by a scenario, each decision and ruling shown - except what this file changes.
Working in a group saves the reading, the builds and the search for prior art; it never lowers what a card owes.

## Author

1. The coordinator has claimed the list (`card-issues.py claim --list N`): claim no card of it. Confirm that no card of the group is on origin/main already.
2. Read all the cards first (`scryfall.py`, rulings included) and sort them by what they share. Find the prior art and the shared
   function for each piece once. Start with the plainest card, and the others follow it.
3. **A card that would hold up the rest is left out:** it needs a core change, or two honest attempts didn't make it exact. Commit
   nothing of it, note what is missing (the rule, what `cantrip-api` lacks), and go on with the next card.
4. Write several cards before a build, then build once and run each card's scenarios. No `breaks`, `rebreak` or `mutate`: judge by
   reading that each line would fail if its decision were wrong. Few scenarios: one to three per card; a plain card
   (declarations of shared pieces) needs one.
5. A ruling or decision that the group's cards have in common through one shared function is shown once, on one card, not on each.
6. One commit per card, `Card: CARD`, made as soon as its checks pass (`card-check.py run "CARD" scenarios lint citations dupes
   coverage layers`), its message ending `Part of #N`. A change to shared code is a `Mechanics:` commit of its own before the first card that uses it.
7. At the end, once: `cargo test --profile cards -p cantrip-cards`; `cargo test --profile cards -p cantrip-engine --lib text::tests` if a card's text has a spaced
   dash (an ability word, a named mode, a tier's cost: a label that names a type or color, or a cost, is added to that test's list);
   the scenarios of older cards whose shared code changed; and
   `cargo check --profile checked --workspace --tests` if any shared code changed. Then `card-issues.py log N committed --commit <sha>`.

**Report**, short: the commit range; one line per card (its scenarios, anything not shown); cards left out and exactly
why; shared changes; bugs filed; questions the judge found unclear.

## Reviewer

1. Read every card of the group against its Oracle text, its rulings and the rules. Spend the time where the decisions are: a card
   that only declares shared pieces needs a minute, one with code of its own needs a real read.
2. Read shared changes first, against the bar in `CLAUDE.md`, with every older caller.
3. Fix what you find yourself, folded into that card's commit. A card that can't be made exact here is taken out of the range
   and reported; the others go on.
4. Run the scenarios of the cards you changed, and the author's step 7 once on the final commit.
5. Log one verdict on the issue. Report per card only what you changed, plus the cards taken out.
