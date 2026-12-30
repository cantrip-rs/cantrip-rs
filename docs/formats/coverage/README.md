# How well Cantrip covers the cards each format plays

`cards.sqlite` is a local database of every Magic card and of what is known about how much each format plays it. Its
exports are published with the GitHub release
[format-coverage](https://github.com/cantrip-rs/cantrip-rs/releases/tag/format-coverage), not committed:

- `coverage.csv`: a row for every card, a 0-100 value for each format, whether Cantrip implements the card, and its
  category in each format; the most critical cards first.
- `coverage-detail.csv`: a row for each card and format, with what the value was made from.
- `coverage-summary.csv`: how much of each format is implemented.
- `coverage.xlsx`: the three as sheets of one workbook.

`tools/maintenance/format-coverage.py` keeps the database and answers questions of it:

    python tools/maintenance/format-coverage.py cards               refresh the cards, legality and the implemented flag
    python tools/maintenance/format-coverage.py add found.json      store lists found by hand (below)
    python tools/maintenance/format-coverage.py fetch modern        add what the sites it can read have that is new
    python tools/maintenance/format-coverage.py score               recompute the values from the evidence
    python tools/maintenance/format-coverage.py summary             how much of each format is implemented
    python tools/maintenance/format-coverage.py export              write the files above (the xlsx needs openpyxl)
    python tools/maintenance/format-coverage.py missing modern      the highest-scoring cards not implemented
    python tools/maintenance/format-coverage.py why "Mana Crypt"    a card's values, and the reason for each blank

**Implemented** is TRUE when content/mtg/cards on origin/main has a file with the card's name (a double-faced card's
file has its front face's). **A blank** is a card that is not legal in the format (banned and rotated cards included), a
legal card no list read plays, or a basic land, which is left out of the values; `why` says which.

## How much is implemented (2026-12-30)

| Format | All legal cards | Played cards | Score 50+ |
|---|---|---|---|
| Standard | 5,459 of 5,459 (100.0%) | 938 of 938 (100.0%) | 232 of 232 (100.0%) |
| Pioneer | 12,637 of 15,371 (82.2%) | 1,087 of 1,136 (95.7%) | 241 of 241 (100.0%) |
| Modern | 18,290 of 23,003 (79.5%) | 1,072 of 1,153 (93.0%) | 264 of 274 (96.4%) |
| Legacy | 25,201 of 32,427 (77.7%) | 953 of 1,025 (93.0%) | 244 of 252 (96.8%) |
| Vintage | 25,270 of 32,497 (77.8%) | 508 of 537 (94.6%) | 172 of 179 (96.1%) |
| Pauper | 8,703 of 10,986 (79.2%) | 808 of 926 (87.3%) | 195 of 217 (89.9%) |
| Old School | 975 of 978 (99.7%) | 281 of 284 (98.9%) | 108 of 109 (99.1%) |
| Commander | 25,312 of 32,599 (77.6%) | 14,302 of 16,922 (84.5%) | 126 of 126 (100.0%) |

A played card is one that some list read plays. A format's legal cards include the ones nobody plays.

## Adding what you find

Decklists are scattered over many sites, articles, videos and forums, so keeping this up is mostly an agent's or a
person's work, not a scraper's: look around, read, and write down what is there. **The database only grows.** Nothing
stored is changed or deleted, the same list twice is stored once, and a list that turns out wrong is taken out of the
scores with `withdraw <key> --reason "..."`, which keeps it. `add` also writes every entry to `added.jsonl` here, which
is committed: `add docs/formats/coverage/added.jsonl` puts it all into a new database.

An entry is JSON; a file holds one, a list of them, or one a line:

    {"format": "pauper", "kind": "budget", "source": "Some Site", "url": "https://...", "date": "2026-12-20",
     "archetype": "Mono-Red Goblins",
     "cards": "4 Goblin Bushwhacker\n4 Lightning Bolt\n17 Mountain\n\nSideboard\n3 Smash to Smithereens"}

- `kind` says what it is: `tournament` or `league` (a deck that was played there), `casual` or `budget` (a deck somebody
  plays or recommends, with its `archetype`), `metagame` (a page summing up an archetype: `decks`, `of` how many the
  source counted in all, and `cards` as `{"name", "percent"}`), or `mention` (cards named for the format, no deck).
- `url` and `date` are required: where it can be read again, and when it was played or published, not when you found it.
- `cards` is a decklist as sites export it, or a list of names or of `{"name", "main", "side"}`. A name no card has
  refuses the whole file: look the card up, never guess.
- Also taken: `event`, `placing`, `players` (how many), `rules` (Old School), `note`. No people's names.
- Write only what the page says. An archetype known only from lists added by hand counts as 0.25% of its format, so one
  budget list lifts its cards a little and several of the same archetype more; none makes a card a staple.
- Read politely: public pages only, no site whose robots.txt or terms close it to you, one request at a time.

Then `score`, `check`, `export`; commit `added.jsonl`; and publish:

    gh release upload format-coverage docs/formats/coverage/coverage*.csv docs/formats/coverage/coverage.xlsx --clobber

## What was read (2026-12-30)

| Format | Events | Tournament decks | Dates | League decks | Archetype pages (decks they sum up) | Cards scored | Implemented | Implemented, score 50+ |
|---|---|---|---|---|---|---|---|---|
| Standard | 43 | 1181 | 2026-12-01 to 2026-12-29 | 45 | 76 (3,250) | 938 | 938 (100.0%) | 232 of 232 (100.0%) |
| Pioneer | 16 | 476 | 2026-12-01 to 2026-12-27 | 17 | 71 (1,420) | 1,136 | 1,087 (95.7%) | 241 of 241 (100.0%) |
| Modern | 53 | 1432 | 2026-12-01 to 2026-12-29 | 96 | 89 (4,582) | 1,153 | 1,072 (93.0%) | 264 of 274 (96.4%) |
| Legacy | 33 | 752 | 2026-12-01 to 2026-12-27 | 55 | 87 (4,047) | 1,025 | 953 (93.0%) | 244 of 252 (96.8%) |
| Vintage | 15 | 314 | 2026-11-15 to 2026-12-26 | 23 | 65 (1,463) | 537 | 508 (94.6%) | 172 of 179 (96.1%) |
| Pauper | 34 | 758 | 2026-12-01 to 2026-12-30 | 68 | 81 (3,741) | 926 | 808 (87.3%) | 195 of 217 (89.9%) |
| Old School | 2, and 16 blog posts | 75 | 2012-08-03 to 2016-11-01 | - | - | 284 | 281 (98.9%) | 108 of 109 (99.1%) |
| Commander | - | - | - | - | 200 (4,317,265) | 16,922 | 14,302 (84.5%) | 126 of 126 (100.0%) |

- [Magic Online](https://www.mtgo.com/decklists): the top 32 or so of each tournament, and the 5-0 league decks.
- [MTGTop8](https://www.mtgtop8.com/): the eight best decks of each paper or community event (up to 12 a format).
- [Cards Realm](https://mtg.cardsrealm.com/en-us/meta-decks/modern): the hundred largest archetypes of the last 60 days
  in each format, down to a handful of decks each, with the share of each one's decks that plays each card.
- [EDHREC](https://edhrec.com/top): the 15,000 most-played cards and the lands, of 11,143,626 Commander decks of the past
  two years; the pages of the 200 most-built commanders; and the budget pages of the first 100.
- Old School: [Eternal Weekend 2015](https://www.eternalcentral.com/oldschoolew2015/), 54 decks from across the whole
  field, one deck of 2016 (Eternal Central rules), and 20 decks in posts of 2012-2014 on the
  [Swedish Old School blog](https://oldschool-mtg.blogspot.com/).
- [Scryfall](https://scryfall.com/docs/api/bulk-data): the cards, their names and legality.

Not read: MTGGoldfish, MTGDecks, TappedOut and AetherHub, whose robots.txt closes them to Claude's crawlers; TCDecks,
which answered 403 (it has the current Old School events); Archidekt, which answered 429 after a dozen requests. Magic
Online stopped serving event pages partway, so its November events and most of December's leagues are still to be read.

## The value

For each card and format, main deck and sideboard counted alike:

- **Breadth**, how widely it is played: the chance that 8 decks drawn from one event's published decks include the card,
  averaged over the events. Drawing 8 makes an event with 32 published decks and one with 8 ask the same question.
  An event's weight halves every 30 days. Tournaments count for 3/4 and league decks, pooled by week, for 1/4.
- **Core**, how much a real deck needs it: over the archetypes, the highest product of (the share of its decks that play
  the card, as the lower end of a 90% confidence bound) and (its share of the format / (that share + 0.5%)). The bound
  keeps the only list of an archetype from making a staple, and the second factor lets a 0.5% deck count for half.
- **Value** = 100 x (1 - (1 - breadth) x (1 - 0.6 x core)).

So Flooded Strand, in 36% of Modern's tournament decks and in all of several archetypes', has 98; Lantern of Insight, in
0.7% of the tournament decks but in every copy of a 0.5% archetype, has 31; a card seen once has about 1. A plain share of decks would give
Flooded Strand 36. The value saturates: a card in a quarter of the decks is already near 95. To tell staples apart, sort
the detail by `Deck share`.

Commander has no events: breadth draws the 8 decks from all of EDHREC's, and the archetypes are the commanders. Its
values are comparable in meaning but lower, since no card outside the colorless staples can be in most decks. For Old
School, breadth takes Eternal Weekend and the blog's decks as its two events and no age is weighed. Legal there are the
cards of Alpha to The Dark plus Fallen Empires (Eternal Central and Atlantic allow it, the Swedish rules do not), less
the ante cards; restricted cards are legal.

## Limits

- The tournament data is one month, nearly all Magic Online. Halving weights by age changed how well earlier events
  predicted the last week's by less than 10%, for the better in some formats and the worse in others, so 30 days is a mild
  choice, not a fitted one.
- **Old School is 75 decks, ten years old.** It shows what the format is built on, not what is played now, and one deck
  in it is worth 7 points or more.
- Budget and casual play is thin outside Commander: nothing but league decks and small archetypes stands for it. Pioneer
  has the fewest events and only 17 league decks.
- Cards Realm's pages leave out some cards; for those, the share is counted in the decks read that are most like the
  archetype. Its decks overlap Magic Online's; they are used for the core only, never for breadth.
- MTGTop8's events include small online ones, which weigh as much as a large one.
- Fourteen names belong to two or more cards, at most one of each a card of the normal game. Each has its row.
- Left out of the cards: what two cards meld into (their backs), tokens, emblems, art and front cards, planes,
  schemes, vanguards, dungeons, sticker sheets and the oversized or one-off promotional objects Scryfall files as
  memorabilia. Un-cards, digital-only cards, conspiracies and cards not released yet are in, and flagged in the
  database.

## Categories

Worked out from the detail, never stored; the first that fits counts. `format-coverage.py categories` shows examples.

| Category | Rule | Examples in Modern | in Pauper | in Commander |
|---|---|---|---|---|
| Format Staple | breadth 75 or more, in at least 5 archetypes | Polluted Delta, Quantum Riddler | Bojuka Bog, Campfire | Exotic Orchard, Thought Vessel |
| Archetype Staple | in 75% or more of its best archetype's decks, of which there are 8 or more and which is 0.3% of the format or more (a commander: 0.1%) | Mind Stone, Sunken Citadel | Prismatic Strands, Myr Retriever | Fists of Flame, Hyena Umbra |
| Playable | breadth 20 or more | Fallaji Archaeologist, Shifting Woodland | Desert, Tamiyo's Safekeeping | Prairie Stream, Welcoming Vampire |
| Niche | breadth 4 or more, or core 15 or more | Mana Tithe, Untimely Malfunction | Thought Vessel, Hunter Sliver | Forge of Heroes, Shadrix Silverquill |
| Fringe | anything else that was seen | Irencrag Feat, Feed the Cycle | Heliod's Pilgrim, Incinerate | Dryad's Revival, Mistwalker |

How many cards that makes, with the implemented ones in brackets:

| Format | Format Staple | Archetype Staple | Playable | Niche | Fringe |
|---|---|---|---|---|---|
| Standard | 32 (32) | 293 (293) | 44 (44) | 147 (147) | 422 (422) |
| Pioneer | 28 (28) | 329 (328) | 42 (42) | 302 (293) | 435 (396) |
| Modern | 41 (39) | 402 (384) | 27 (23) | 222 (201) | 461 (425) |
| Legacy | 42 (41) | 312 (297) | 26 (25) | 205 (186) | 440 (404) |
| Vintage | 75 (74) | 128 (122) | 19 (19) | 111 (106) | 204 (187) |
| Pauper | 21 (18) | 315 (288) | 32 (30) | 204 (182) | 354 (290) |
| Old School | 59 (58) | 1 (1) | 122 (121) | 102 (101) | 0 (0) |
| Commander | 18 (18) | 761 (707) | 353 (353) | 2,924 (2,842) | 12,866 (10,382) |

Old School skips the five-archetype condition, and its archetypes are too few for the second rule to say much.

## Next sources, by what they would add

1. Magic Online's November events and leagues: run `fetch --source mtgo` again on another day; it goes on where it stopped.
2. Current Old School lists: ask TCDecks for permission or an export.
3. Budget and casual lists: Archidekt's public API at a much slower pace, or an export from Moxfield.
