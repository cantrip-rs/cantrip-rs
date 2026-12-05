"""Which scenarios use a card: the runner's rule (`crates/cantrip-script/src/select.rs`, scenarios/README.md "One card's
scenarios"), for the tools that list, hash or build for a card's scenarios without running them (new-card.py,
card-check.py, card-mutate.py). What `corpus --card` runs, they name.

A scenario uses a card when a line of a section that gives a player cards - `[BotN Deck]`, `[BotN Sideboard]`,
`[BotN Companion]`, `[BotN Commander]`, `[Basic Lands Outside]` - deals it: by its whole name or, for a double-faced
card, either face's, ignoring ASCII case. A comment, a line of the actions or expectations, or another card's name that
holds this one's is no use of it.

One difference, on purpose: a file whose text names the card but does not parse. `corpus --card` selects it and reports
it failing, so a broken scenario is seen; these tools have no parser to say it is broken, and read its sections as
they stand - it is named here only if a section deals the card. A file that does not parse fails the corpus run that
these tools' results stand on (card-check's scenarios check, card-mutate's runs), so no tool passes over it unseen.

Nothing here runs on import: it is loaded by tools that print and by their tests alike.
"""

import json
import os
import re
import subprocess
import unicodedata

_HEADER = re.compile(r"\[(?:ACTIONS|EXPECT|OPENING|DICE|SHUFFLES|LIFE|VARIANT|EVENT LIMIT|MINIMUM DECK SIZE|FORMAT"
                     r"|(BASIC LANDS OUTSIDE)|BOT(\d+) (DECK|SIDEBOARD|COMPANION|COMMANDER))\]")


def fold(name):
    """A name with its ASCII letters lowered, as the engine compares names (`eq_ignore_ascii_case`)."""
    return name.encode("utf-8").lower().decode("utf-8")


def deck_entry(line):
    """The card a section's line names, as the parser's `parse_deck_entry` reads it: `4 Island`, `Island x4`, `Island`."""
    first = re.match(r"([0-9]+)\s(.*)$", line)
    if first and first.group(2).strip():
        return first.group(2).strip()
    last = re.match(r"(.*)\s[xX]([0-9]+)$", line)
    if last and last.group(1).strip():
        return last.group(1).strip()
    return line


def scenario_cards(text):
    """The card names a scenario's sections that give a player cards hold, one entry a line, as the parser reads them."""
    names, dealing = [], False
    for raw in text.split("\n"):
        line = raw.strip()
        if not line or line.startswith("#") or line.startswith("//"):
            continue
        header = _HEADER.fullmatch(line.upper())
        if header and (header.group(2) is None or 1 <= int(header.group(2)) <= 4):
            dealing = bool(header.group(1) or header.group(2))
        elif dealing:
            names.append(deck_entry(line))
    return names


def _faces(path):
    """The names a card's content file deals it by - its own, then its back face's (CR 711.1) - or none."""
    try:
        with open(path, encoding="utf-8-sig") as f:
            text = f.read()
        card = json.loads("\n".join(line for line in text.split("\n") if not line.strip().startswith("//")))
    except (OSError, ValueError):
        return []
    if not isinstance(card, dict) or not card.get("name"):
        return []
    back = (card.get("backFace") or {}).get("name")
    return [card["name"]] + ([back] if back else [])


_BY_NAME = {}  # content folder -> {folded name of either face: the card's names}, read once a process


def _every_face(content):
    """Every card of `content` by either face's name: read only for a name whose own file there is none of (a back face,
    a name whose file is called otherwise), and then once."""
    if content not in _BY_NAME:
        by_name = {}
        for dataset in sorted(os.listdir(content)) if os.path.isdir(content) else []:
            folder = os.path.join(content, dataset, "cards")
            for file in sorted(os.listdir(folder)) if os.path.isdir(folder) else []:
                if file.endswith(".json"):
                    names = _faces(os.path.join(folder, file))
                    for face in names:
                        by_name.setdefault(fold(face), names)
        _BY_NAME[content] = by_name
    return _BY_NAME[content]


def names_reaching(name, content):
    """Every name a decklist may give the card by, as the runner's `names_reaching` does: the card's own and its back
    face's (CR 711.1), asked by either face's name, from its file in `content` (the repository's content/ folder). A card
    content/ does not hold is its name alone."""
    slug = re.sub(r"-+", "-", re.sub(r"[^a-z0-9]+", "-", unicodedata.normalize("NFKD", name)
                                     .encode("ascii", "ignore").decode().lower().replace("'", ""))).strip("-")
    for dataset in sorted(os.listdir(content)) if os.path.isdir(content) else []:
        names = _faces(os.path.join(content, dataset, "cards", slug + ".json"))
        if names and fold(names[0]) == fold(name):
            return names
    return _every_face(content).get(fold(name), [name])


def scenarios_using(name, scripts, content):
    """The scenario files of `scripts` that use the card, sorted. One `git grep` names the few files whose text holds one
    of its names (`-z`: a file name that is not ASCII comes back as it is, never quoted as `core.quotepath` writes it on
    a line); with no git to ask, every file is read for them."""
    names = names_reaching(name, content)

    def read(file):
        with open(os.path.join(scripts, file), encoding="utf-8-sig") as f:
            return f.read()

    grep = ["git", "grep", "-l", "-z", "-i", "-F", "--untracked"] + [x for n in names for x in ("-e", n)] + ["--", "*.cantrip"]
    try:
        found = subprocess.run(grep, cwd=scripts, capture_output=True, text=True, encoding="utf-8", errors="replace")
    except OSError:  # no git on the PATH
        found = None
    if found and (found.returncode == 0 or (found.returncode == 1 and not found.stderr)):
        files = [f for f in found.stdout.split("\0") if f]
    else:
        folded = [fold(n) for n in names]
        files = [f for f in os.listdir(scripts) if f.endswith(".cantrip") and any(n in fold(read(f)) for n in folded)]
    wanted = {fold(n) for n in names}
    return sorted(os.path.normpath(os.path.join(scripts, f)) for f in files
                  if any(fold(card) in wanted for card in scenario_cards(read(f))))
