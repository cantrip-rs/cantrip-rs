"""How much each format needs each card, and whether Cantrip has it: a local database of every Magic card.

    python tools/maintenance/format-coverage.py cards [--cached]
    python tools/maintenance/format-coverage.py fetch [<format> ...] [--source S] [--days 45] [--cached]
    python tools/maintenance/format-coverage.py score [--half-life 30]
    python tools/maintenance/format-coverage.py export
    python tools/maintenance/format-coverage.py missing <format> [-n 40]
    python tools/maintenance/format-coverage.py why "Card Name"
    python tools/maintenance/format-coverage.py categories [<format> ...] [--examples 4]
    python tools/maintenance/format-coverage.py check

The database is docs/formats/coverage/cards.sqlite, local and never committed, in three layers:

    cards       every card of Scryfall's oracle-cards file, with its legality in each format, and `implemented`: whether
                content/mtg/cards on origin/main has a file of that name (read with git, never entered). `cards`
                refreshes both.
    sightings   the evidence. `lists` has a row for each deck, or for each aggregate a site publishes (an archetype's
                page, EDHREC's top cards), and `sightings` a row for each card of it. `fetch` adds what is new; a list
                read twice is stored once. The sources are in format-coverage-sources.py.
    scores      a 0-100 value for each card and format, with what it was made from, computed from the sightings alone by
                `score`, so the metric can change without reading a site again.

The metric is in `score_format` below and in docs/formats/coverage/README.md. The view `status` says why a card has no
value in a format: not legal, legal and never seen, or nothing read for the format. `export` writes coverage.csv,
coverage-detail.csv and, where openpyxl is installed, coverage.xlsx. Formats: standard, pioneer, modern, legacy,
vintage, pauper, oldschool, commander.
"""

import argparse
import collections
import csv
import datetime
import gzip
import importlib.util
import json
import math
import os
import re
import sqlite3
import subprocess
import sys
import unicodedata
import urllib.parse
import urllib.request

sys.stdout.reconfigure(encoding="utf-8")
sys.stderr.reconfigure(encoding="utf-8")
sys.dont_write_bytecode = True  # no __pycache__ left in tools/maintenance

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
OUT = os.path.join(ROOT, "docs", "formats", "coverage")
DATABASE = os.path.join(OUT, "cards.sqlite")
FORMATS = {"standard": "Standard", "pioneer": "Pioneer", "modern": "Modern", "legacy": "Legacy", "vintage": "Vintage",
           "pauper": "Pauper", "oldschool": "Old School", "commander": "Commander"}

DRAW = 8            # breadth asks whether this many decks of one event include the card: a top 8
HALF_LIFE = 30.0    # days in which an event's weight halves (tournament formats)
LEAGUE_WEIGHT = 0.25    # of breadth, for the league lists; the rest is tournaments
CORE_WEIGHT = 0.6   # what being in every deck of a large archetype is worth on its own
HALF_SIZE = 0.005   # the metagame share at which an archetype counts for half
NEAR = 0.5          # how alike (0-1) a deck and an archetype's page have to be for the deck to count as one of it
Z = 1.28            # the confidence of the lower bound on "in x% of the archetype's decks" (90%, one-sided)

SCHEMA = """
CREATE TABLE IF NOT EXISTS cards(
    oracle_id TEXT PRIMARY KEY, name TEXT NOT NULL, front TEXT NOT NULL, faces TEXT NOT NULL, layout TEXT NOT NULL,
    type_line TEXT NOT NULL, released TEXT, flag TEXT NOT NULL, implemented INTEGER NOT NULL DEFAULT 0,
    card_file TEXT) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS legalities(
    oracle_id TEXT NOT NULL, format TEXT NOT NULL, legality TEXT NOT NULL,
    PRIMARY KEY(oracle_id, format)) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS aliases(name TEXT PRIMARY KEY, oracle_id TEXT, how TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS lists(
    id INTEGER PRIMARY KEY, key TEXT NOT NULL UNIQUE, url TEXT, source TEXT NOT NULL, kind TEXT NOT NULL,
    format TEXT NOT NULL, event TEXT, event_url TEXT, date TEXT, archetype TEXT, placing INTEGER, players INTEGER,
    rules TEXT, decks INTEGER, of INTEGER);
CREATE INDEX IF NOT EXISTS lists_format ON lists(format, kind);
CREATE TABLE IF NOT EXISTS sightings(
    list INTEGER NOT NULL REFERENCES lists(id), oracle_id TEXT NOT NULL, main REAL NOT NULL, side REAL NOT NULL,
    decks INTEGER, percent REAL, of INTEGER, PRIMARY KEY(list, oracle_id)) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS sightings_card ON sightings(oracle_id);
CREATE TABLE IF NOT EXISTS unknown_names(
    list INTEGER NOT NULL, name TEXT NOT NULL, PRIMARY KEY(list, name)) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS scores(
    oracle_id TEXT NOT NULL, format TEXT NOT NULL, score REAL NOT NULL, breadth REAL NOT NULL, core REAL NOT NULL,
    event_share REAL, deck_share REAL, league_share REAL, archetypes INTEGER NOT NULL, best_archetype TEXT,
    best_archetype_percent REAL, best_archetype_decks INTEGER, best_archetype_meta REAL, lists INTEGER NOT NULL,
    kinds TEXT NOT NULL, first_seen TEXT, last_seen TEXT, PRIMARY KEY(oracle_id, format)) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS meta(key TEXT PRIMARY KEY, value TEXT) WITHOUT ROWID;
DROP VIEW IF EXISTS evidence;
CREATE VIEW evidence AS
    SELECT c.name AS card, l.format, l.source, l.kind, l.event, l.date, l.archetype, l.placing, s.main, s.side,
           s.decks, s.percent, l.url, s.oracle_id
    FROM sightings s JOIN lists l ON l.id = s.list JOIN cards c ON c.oracle_id = s.oracle_id;
DROP VIEW IF EXISTS status;
CREATE VIEW status AS
    SELECT c.oracle_id, c.name, g.format, x.score,
           CASE WHEN x.score IS NOT NULL THEN 'scored'
                WHEN g.legality NOT IN ('legal', 'restricted') THEN 'not legal: ' || g.legality
                WHEN c.type_line LIKE 'Basic %' THEN 'basic land: not scored'
                WHEN NOT EXISTS (SELECT 1 FROM lists l WHERE l.format = g.format) THEN 'not covered: nothing read'
                ELSE 'legal, never seen' END AS status
    FROM cards c JOIN legalities g ON g.oracle_id = c.oracle_id
    LEFT JOIN scores x ON x.oracle_id = c.oracle_id AND x.format = g.format;
"""


def load(name):
    """A sibling script (their names have hyphens) as a module."""
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


sources = load("format-coverage-sources")


def database():
    os.makedirs(OUT, exist_ok=True)
    db = sqlite3.connect(DATABASE, timeout=120)  # a fetch may be storing
    db.executescript(SCHEMA)
    return db


# ---- Cards ---------------------------------------------------------------------------------------------------------

NOT_CARD_LAYOUTS = set(load("card-list").NOT_CARDS)
NOT_CARD_SETS = {"token", "memorabilia", "minigame"}


def is_card(card):
    """Tokens, art cards, planes, schemes, dungeons and the like are in Scryfall's file and are not cards of a deck."""
    types = card.get("type_line") or " // ".join(face.get("type_line", "") for face in card.get("card_faces", []))
    return not (card["layout"] in NOT_CARD_LAYOUTS or card.get("set_type") in NOT_CARD_SETS
                or re.match(r"(Card|Token|Emblem|Dungeon|Stickers|Plane|Phenomenon|Scheme|Vanguard|"
                            r"Ongoing Scheme|Hero|Boss)\b", types))


def flag_of(card):
    if card.get("type_line", "").startswith("Conspiracy"):
        return "conspiracy"
    if card["name"].startswith("A-") or card.get("set_type") == "alchemy" or (
            "paper" not in card.get("games", []) and card["legalities"]["vintage"] == "not_legal"):
        return "digital"
    if card["legalities"]["vintage"] == "not_legal" and (
            card.get("set_type") == "funny" or card.get("border_color") == "silver"
            or card.get("security_stamp") == "acorn"):
        return "funny"
    if card.get("released_at", "") > datetime.date.today().isoformat():
        return "unreleased"
    return ""


def plain_name(name):
    """A name as sites differ on it: case, accents, apostrophes and the slashes of a split card."""
    name = unicodedata.normalize("NFKD", name.replace("\u2019", "'").replace("\u00c6", "Ae").replace("\u00e6", "ae"))
    name = "".join(c for c in name if not unicodedata.combining(c))
    return re.sub(r"\s*/+\s*", " // ", name).strip().lower()


def scryfall_file():
    """The oracle-cards bulk file, one JSON object a line, kept in the cache by its date."""
    listing = json.loads(sources.fetch("https://api.scryfall.com/bulk-data", listing=True))
    entry = next(d for d in listing["data"] if d["type"] == "oracle_cards")
    url = entry["jsonl_download_uri"]
    path = os.path.join(sources.CACHE, url.split("/")[-1])
    if not os.path.isfile(path):
        request = urllib.request.Request(url, headers={"User-Agent": sources.AGENT, "Accept": "*/*"})
        with urllib.request.urlopen(request, timeout=600) as response:
            raw = response.read()
        os.makedirs(sources.CACHE, exist_ok=True)
        with open(path, "wb") as f:
            f.write(raw)
    with open(path, "rb") as f:
        raw = f.read()
    raw = gzip.decompress(raw) if raw[:2] == b"\x1f\x8b" else raw
    return entry["updated_at"], [json.loads(line) for line in raw.decode("utf-8").split("\n") if line.strip()]


def renamed_cards():
    """{printed name: oracle id} of the sets that reprint cards under new names (Through the Omenpaths), as Magic
    Online and Arena show them."""
    names = {}
    for code in sorted(load("cubecobra-sync").RENAMED_SETS):
        url = f"https://api.scryfall.com/cards/search?q=e%3A{code}"
        while url:
            page = json.loads(sources.fetch(url))
            for card in page["data"]:
                if card.get("printed_name"):
                    names[card["printed_name"]] = card["oracle_id"]
                for face in card.get("card_faces", []):
                    if face.get("printed_name"):
                        names[face["printed_name"]] = card["oracle_id"]
            url = page.get("next_page") if page.get("has_more") else None
    return names


def old_school_cards():
    """{oracle id: legality} of Old School 93/94. Scryfall judges the format by the printing, and its bulk file has one
    printing a card, so legality is taken from the sets: Alpha, Beta, Unlimited, Arabian Nights, Antiquities, Legends
    and The Dark, which every rule set plays, and Fallen Empires, which Eternal Central's and the Atlantic rules add.
    The cards that ask to play for ante are banned; restricted cards are legal."""
    query = " or ".join(f"e:{code}" for code in ("lea", "leb", "2ed", "arn", "atq", "leg", "drk", "fem"))
    url = "https://api.scryfall.com/cards/search?" + urllib.parse.urlencode({"q": query, "unique": "cards"})
    cards = {}
    while url:
        page = json.loads(sources.fetch(url))
        for card in page["data"]:
            cards[card["oracle_id"]] = "banned" if "playing for ante" in card.get("oracle_text", "") else "legal"
        url = page.get("next_page") if page.get("has_more") else None
    return cards


def card_files():
    """{the name inside each card file on origin/main: the file}, and the commit, read from git and not the checkout."""
    def git(*args, data=None):
        return subprocess.run(["git", "-C", ROOT, *args], input=data, capture_output=True, check=True).stdout

    commit = git("rev-parse", "origin/main").decode().strip()
    entries = [line.split("\t") for line in git("ls-tree", commit, "content/mtg/cards/").decode("utf-8").splitlines()]
    blobs = git("cat-file", "--batch", data="".join(e[0].split()[2] + "\n" for e in entries).encode())
    files, at = {}, 0
    for _, path in entries:
        end = blobs.index(b"\n", at)
        size = int(blobs[at:end].split()[2])
        name = json.loads(blobs[end + 1:end + 1 + size].decode("utf-8-sig"))["name"]
        at = end + 1 + size + 1
        if name in files:
            sys.exit(f"two card files are named {name!r}")
        files[name] = path.split("/")[-1]
    return files, commit


def refresh_cards(db, args):
    updated, objects = scryfall_file()
    old_school, renamed = old_school_cards(), renamed_cards()
    rows, legal, left_out = {}, [], collections.Counter()
    for card in objects:
        if not is_card(card):
            left_out[card["layout"] if card["layout"] in NOT_CARD_LAYOUTS else card.get("set_type")] += 1
            continue
        oracle = card.get("oracle_id") or card["card_faces"][0]["oracle_id"]
        faces = [face["name"] for face in card.get("card_faces", [])] or [card["name"]]
        name = faces[0] if card["layout"] == "reversible_card" else card["name"]
        if oracle in rows:
            left_out["a second object of one card"] += 1
            continue
        types = card.get("type_line") or card["card_faces"][0].get("type_line", "")
        rows[oracle] = (oracle, name, faces[0], json.dumps(faces, ensure_ascii=False), card["layout"], types,
                        card.get("released_at"), flag_of(card))
        for format_ in FORMATS:
            legality = card["legalities"][format_] if format_ != "oldschool" else old_school.get(oracle, "not_legal")
            legal.append((oracle, format_, legality))

    files, commit = card_files()
    by_name = collections.defaultdict(list)
    for oracle, name, front, _, layout, _, _, flag in rows.values():
        by_name[name].append(oracle)
        if front != name and layout != "split":
            by_name["front:" + front].append(oracle)
    have, unmatched = {}, []
    for name, path in files.items():
        found = by_name.get(name) or by_name.get("front:" + name) or []
        if len(found) > 1:  # one name, two cards: the one that is a real card of the game
            found = [o for o in found if not rows[o][7]] or found
        if len(found) != 1:
            unmatched.append(f"{path} ({name}): " + (f"{len(found)} cards" if found else "no such card on Scryfall"))
        elif found[0] in have:
            unmatched.append(f"{path} ({name}): the same card as {have[found[0]]}")
        else:
            have[found[0]] = path

    with db:
        db.execute("DELETE FROM cards")
        db.execute("DELETE FROM legalities")
        db.executemany("INSERT INTO cards VALUES (?,?,?,?,?,?,?,?,?,?)",
                       [row + (int(oracle in have), have.get(oracle)) for oracle, row in rows.items()])
        db.executemany("INSERT INTO legalities VALUES (?,?,?)", legal)
        db.executemany("INSERT OR REPLACE INTO aliases VALUES (?,?,'printed name')",
                       [(plain_name(name), oracle) for name, oracle in renamed.items()])
        for key, value in (("scryfall", updated), ("scryfall objects", len(objects)), ("commit", commit),
                           ("card files", len(files)), ("left out", json.dumps(left_out)),
                           ("unmatched files", json.dumps(sorted(unmatched), ensure_ascii=False))):
            db.execute("INSERT OR REPLACE INTO meta VALUES (?,?)", (key, str(value)))
    print(f"{len(objects)} objects on Scryfall ({updated[:10]}), {sum(left_out.values())} left out {dict(left_out)}: "
          f"{len(rows)} cards")
    print(f"{len(files)} card files at {commit[:10]}, {len(have)} matched")
    for line in sorted(unmatched):
        print("  unmatched:", line)


# ---- Sightings -----------------------------------------------------------------------------------------------------

class Names:
    """What card a site means by a name: the full name, then a front face, then any other face, then what Scryfall
    knows the name as (a reprint under a new name), which is kept in `aliases`. Never by a prefix or a near match."""

    def __init__(self, db):
        self.db, self.known, self.asked = db, {}, {}
        rows = db.execute("SELECT oracle_id, name, front, faces, flag FROM cards").fetchall()
        if not rows:
            sys.exit("the database has no cards yet: run `cards` first")
        rows.sort(key=lambda row: (row[4] != "", row[1], row[0]))
        for part in (lambda row: [row[1]], lambda row: [row[2]], lambda row: json.loads(row[3])):
            for row in rows:
                for name in part(row):
                    self.known.setdefault(plain_name(name), row[0])
        self.asked = dict(db.execute("SELECT name, oracle_id FROM aliases"))

    def find(self, name):
        key = plain_name(name)
        if key in self.known:
            return self.known[key]
        if key not in self.asked:
            if sources.cached:
                return None
            try:
                card = json.loads(sources.fetch("https://api.scryfall.com/cards/named?"
                                                + urllib.parse.urlencode({"exact": name.replace("/", " // ")
                                                                          if "//" not in name else name})))
                self.asked[key] = card.get("oracle_id")
            except sources.Gone:
                self.asked[key] = None
            self.db.execute("INSERT OR REPLACE INTO aliases VALUES (?,?,?)",
                            (key, self.asked[key], "Scryfall, exact name" if self.asked[key] else "not a card"))
        return self.asked[key]


def store(db, names, entry):
    """One list and its cards, in place of what an earlier read of the same list stored. False for a list that is
    none: a post's standings read like a decklist, but their names are not cards."""
    if sum(names.find(card["name"]) is not None for card in entry["cards"]) < len(entry["cards"]) / 2:
        db.execute("DELETE FROM sightings WHERE list IN (SELECT id FROM lists WHERE key = ?)", (entry["key"],))
        db.execute("DELETE FROM unknown_names WHERE list IN (SELECT id FROM lists WHERE key = ?)", (entry["key"],))
        db.execute("DELETE FROM lists WHERE key = ?", (entry["key"],))
        return False
    fields = ("key", "url", "source", "kind", "format", "event", "event_url", "date", "archetype", "placing", "players",
              "rules", "decks", "of")
    values = [entry[field] for field in fields]
    db.execute(f"INSERT INTO lists({','.join(fields)}) VALUES ({','.join('?' * len(fields))}) "
               "ON CONFLICT(key) DO UPDATE SET "
               + ", ".join(f"{field} = excluded.{field}" for field in fields[1:]), values)
    number = db.execute("SELECT id FROM lists WHERE key = ?", (entry["key"],)).fetchone()[0]
    db.execute("DELETE FROM sightings WHERE list = ?", (number,))
    db.execute("DELETE FROM unknown_names WHERE list = ?", (number,))
    rows = {}
    for card in entry["cards"]:
        oracle = names.find(card["name"])
        if oracle is None:
            db.execute("INSERT OR IGNORE INTO unknown_names VALUES (?,?)", (number, card["name"]))
            continue
        row = rows.setdefault(oracle, [0, 0, card.get("decks"), card.get("percent"), card.get("of")])
        row[0] += card["main"]
        row[1] += card["side"]
        if card.get("decks") and card["decks"] > row[2]:  # two printed names of one card in one aggregate
            row[2:] = [card["decks"], card["percent"], card.get("of")]
    db.executemany("INSERT INTO sightings VALUES (?,?,?,?,?,?,?)",
                   [(number, oracle, *row) for oracle, row in rows.items()])
    return True


def fetch(db, args):
    sources.cached = args.cached
    names, failed = Names(db), False
    for name, (read, formats) in sources.SOURCES.items():
        if args.source and name != args.source:
            continue
        for format_ in formats:
            if args.formats and format_ not in args.formats:
                continue
            count = 0
            try:
                for entry in read(format_, args.days):
                    if entry["cards"]:
                        with db:  # never held over a request
                            count += store(db, names, entry)
            except sources.Gone as error:
                print(f"{name} {format_}: no page {error}", file=sys.stderr)
                failed = True
            except sources.Refused as error:
                print(f"{name}: stopped: {error}", file=sys.stderr)
                failed = True
                break
            print(f"{name} {format_}: {count} lists", flush=True)
    unknown = db.execute("SELECT name, COUNT(*) FROM unknown_names GROUP BY name ORDER BY 2 DESC, 1").fetchall()
    for name, count in unknown[:40]:
        print(f"unknown card: {name} ({count} lists)", file=sys.stderr)
    return 1 if failed else 0


# ---- Scores --------------------------------------------------------------------------------------------------------

def drawn(playing, decks):
    """The chance that DRAW decks taken at random from `decks`, of which `playing` have the card, include it: the same
    question of an event that published 8 lists and of one that published 32."""
    if decks - playing < DRAW:
        return 1.0
    return 1.0 - math.comb(decks - playing, DRAW) / math.comb(decks, DRAW)


def at_least(share, decks):
    """The lower Wilson bound of a share seen in `decks` decks: one deck of one says little, forty of forty a lot."""
    if not decks:
        return 0.0
    middle = share + Z * Z / (2 * decks)
    spread = Z * math.sqrt(share * (1 - share) / decks + Z * Z / (4 * decks * decks))
    return max(0.0, (middle - spread) / (1 + Z * Z / decks))


def breadth_of(lists, seen, half_life, newest, group):
    """{card: the weighted mean over the groups of `drawn`}: groups are events, or the weeks of a league."""
    groups = collections.defaultdict(list)
    for number, row in lists.items():
        groups[group(row)].append(number)
    total, shares, decks_total, deck_shares = 0.0, collections.Counter(), 0.0, collections.Counter()
    for members in groups.values():
        if len(members) < DRAW:
            continue
        date = max(lists[number]["date"] for number in members)
        age = (datetime.date.fromisoformat(newest) - datetime.date.fromisoformat(date)).days
        weight = 0.5 ** (age / half_life) if half_life else 1.0
        playing = collections.Counter(card for number in members for card in seen.get(number, ()))
        total += weight
        decks_total += weight * len(members)
        for card, count in playing.items():
            shares[card] += weight * drawn(count, len(members))
            deck_shares[card] += weight * count
    if not total:
        return None, None
    return ({card: value / total for card, value in shares.items()},
            {card: value / decks_total for card, value in deck_shares.items()})


def nearest(archetypes, decks):
    """{archetype index: the decks that are most like it}, by the cosine between a deck's cards and the share of the
    archetype's decks that play each, rarer cards counting for more; a deck like none (below NEAR) is left out."""
    spread = collections.Counter(card for _, _, _, cards in archetypes for card in cards)
    weight = {card: math.log(1 + len(archetypes) / count) ** 2 for card, count in spread.items()}
    lengths = [math.sqrt(sum(weight[card] * share * share for card, share in cards.items())) or 1.0
               for _, _, _, cards in archetypes]
    found = collections.defaultdict(list)
    for deck in decks:
        length = math.sqrt(sum(weight.get(card, 0.0) for card in deck))
        if not length:
            continue
        value, index = max((sum(weight[card] * cards[card] for card in deck if card in cards)
                            / (length * lengths[i]), -i) for i, (_, _, _, cards) in enumerate(archetypes))
        if value >= NEAR:
            found[-index].append(deck)
    return found


def score_format(db, format_, half_life=HALF_LIFE):
    """Every legal card seen in a format, with its score and what it is made of.

        breadth   how widely it is played: the chance that eight decks of one event include it, averaged over the
                  events, newer ones weighing more. Tournaments count for 3/4 and the league lists for 1/4.
                  Commander has no events, so eight decks are drawn from all of EDHREC's.
        core      how much a real deck needs it: over the archetypes, the highest (lower bound of the share of its decks
                  that play the card) x (archetype's share of the format / (that share + 0.5%)). A commander is
                  Commander's archetype.
        score     100 x (1 - (1 - breadth) x (1 - 0.6 x core))
    """
    lists = {row[0]: dict(zip(("kind", "date", "event", "url", "source", "archetype", "decks", "of"), row[1:]))
             for row in db.execute("SELECT id, kind, date, COALESCE(event_url, url), url, source, archetype, decks, of "
                                   "FROM lists WHERE format = ?", (format_,))}
    if not lists:
        return []
    # A site's aggregates are a picture of one day, so only its newest counts.
    latest = collections.defaultdict(str)
    for row in lists.values():
        if row["decks"]:
            latest[row["source"]] = max(latest[row["source"]], row["date"])
    lists = {number: row for number, row in lists.items() if not row["decks"] or row["date"] == latest[row["source"]]}
    legal = {row[0] for row in db.execute(
        "SELECT g.oracle_id FROM legalities g JOIN cards c USING(oracle_id) WHERE g.format = ? AND g.legality IN "
        "('legal', 'restricted') AND c.type_line NOT LIKE 'Basic %'", (format_,))}
    seen, held = collections.defaultdict(dict), collections.defaultdict(list)
    for number, card, main, side, decks, percent, of in db.execute(
            "SELECT s.list, s.oracle_id, s.main, s.side, s.decks, s.percent, s.of FROM sightings s "
            "JOIN lists l ON l.id = s.list WHERE l.format = ? ORDER BY s.list, s.oracle_id", (format_,)):
        if card in legal and number in lists:
            seen[number][card] = (main, side, decks, percent, of)
            held[card].append(number)

    kinds = collections.defaultdict(dict)
    for number, row in lists.items():
        kinds[row["kind"]][number] = row
    newest = max(row["date"] for row in lists.values())
    if format_ == "oldschool":
        half_life = None  # a handful of old lists: there is nothing newer to prefer

    events = leagues = None
    event_share, deck_share, league_share = {}, {}, {}
    if format_ == "commander":
        events = {}
        for number in kinds["edhrec"]:
            for card, (_, _, decks, _, _) in seen[number].items():
                deck_share[card] = decks / lists[number]["of"]
        partial = collections.Counter()
        for number in kinds["commander"]:
            for card, (_, _, decks, _, _) in seen[number].items():
                partial[card] += decks / lists[number]["of"]
        for card, share in partial.items():  # below EDHREC's top pages: at least the decks of the commanders read
            deck_share.setdefault(card, share)
        event_share = {card: 1 - (1 - min(share, 1.0)) ** DRAW for card, share in deck_share.items()}
    else:
        placed = {**kinds["tournament"], **(kinds["casual"] if format_ == "oldschool" else {})}
        event_share, deck_share = breadth_of(placed, seen, half_life, newest,
                                             lambda row: row["event"] if row["kind"] == "tournament"
                                             else row["source"])
        league_share = breadth_of(kinds["league"], seen, half_life, newest,
                                  lambda row: datetime.date.fromisoformat(row["date"]).isocalendar()[:2])[0]
        events, leagues = event_share, league_share
        event_share, deck_share, league_share = event_share or {}, deck_share or {}, league_share or {}

    # The archetypes: a page that sums one up, or, where there is none, the decks one source gives the same name.
    archetypes = []
    for kind in ("metagame", "commander", "budget"):
        for number, row in kinds[kind].items():
            archetypes.append((row["archetype"] + (" (budget)" if kind == "budget" else ""), row["decks"],
                               row["decks"] / row["of"],
                               {card: value[3] / 100 for card, value in seen[number].items()}))
    if format_ == "oldschool":
        named = collections.defaultdict(list)
        for number, row in kinds["tournament"].items():
            if row["archetype"]:
                named[row["archetype"]].append(number)
        for name, members in named.items():
            playing = collections.Counter(card for number in members for card in seen[number])
            archetypes.append((name, len(members), len(members) / len(kinds["tournament"]),
                               {card: count / len(members) for card, count in playing.items()}))
    archetypes.sort(key=lambda a: (a[0], a[1]))
    # Cards Realm's pages leave out a card here and there (Tolarian Academy) and the rarest of an archetype's: for
    # those, the share is counted in the decks read that are most like the archetype.
    counted = [[(card, share, decks) for card, share in cards.items()] for _, decks, _, cards in archetypes]
    if kinds["metagame"]:
        decks_read = [seen[number] for kind in ("tournament", "league") for number in sorted(kinds[kind])
                      if seen.get(number)]
        for index, members in nearest(archetypes, decks_read).items():
            playing = collections.Counter(card for deck in members for card in deck)
            counted[index] += [(card, count / len(members), len(members)) for card, count in sorted(playing.items())
                               if card not in archetypes[index][3]]
    best, playing_it = {}, collections.Counter()
    for (name, _, meta, _), cards in zip(archetypes, counted):
        for card, share, decks in cards:
            if round(share * decks) >= 2:
                playing_it[card] += 1
            value = at_least(share, decks) * meta / (meta + HALF_SIZE)
            if card not in best or value > best[card][0]:
                best[card] = (value, name, 100 * share, decks, 100 * meta)

    rows = []
    for card in sorted(held):
        parts = [(1 - LEAGUE_WEIGHT, event_share.get(card, 0.0))] if events is not None else []
        if leagues is not None:
            parts.append((LEAGUE_WEIGHT, league_share.get(card, 0.0)))
        breadth = sum(w * v for w, v in parts) / sum(w for w, _ in parts) if parts else 0.0
        core, name, percent, decks, meta = best.get(card, (0.0, None, None, None, None))
        score = 100 * (1 - (1 - breadth) * (1 - CORE_WEIGHT * core))
        dates = [lists[number]["date"] for number in held[card]]
        rows.append((card, format_, max(round(score, 1), 0.1), round(100 * breadth, 2), round(100 * core, 2),
                     round(100 * event_share.get(card, 0.0), 2) if events is not None else None,
                     round(100 * deck_share.get(card, 0.0), 3) if events is not None else None,
                     round(100 * league_share.get(card, 0.0), 2) if leagues is not None else None,
                     playing_it[card], name, percent and round(percent, 1), decks, meta and round(meta, 2),
                     len(held[card]), " ".join(sorted({lists[number]["kind"] for number in held[card]})),
                     min(dates), max(dates)))
    return rows


def score(db, args):
    with db:
        db.execute("DELETE FROM scores")
        for format_ in FORMATS:
            rows = score_format(db, format_, args.half_life)
            db.executemany(f"INSERT INTO scores VALUES ({','.join('?' * 17)})", rows)
            print(f"{format_}: {len(rows)} cards scored")
        db.execute("INSERT OR REPLACE INTO meta VALUES ('half-life', ?)", (str(args.half_life),))


# The proposed categories, first match wins (docs/formats/coverage/README.md). `categories` counts them; the exports
# leave them out.
CATEGORIES = ("Format Staple", "Archetype Staple", "Playable", "Niche", "Fringe")


def category(row):
    """The category of a scores row (a mapping by column name)."""
    essential = (row["best_archetype_percent"] or 0) >= 75 and (row["best_archetype_decks"] or 0) >= 8
    if row["breadth"] >= 75 and (row["archetypes"] >= 5 or row["format"] == "oldschool"):
        return "Format Staple"
    size = 0.1 if row["format"] == "commander" else 0.3  # percent of the format; a commander is a small archetype
    if essential and (row["best_archetype_meta"] or 0) >= size:
        return "Archetype Staple"
    if row["breadth"] >= 20:
        return "Playable"
    if row["breadth"] >= 4 or row["core"] >= 15:
        return "Niche"
    return "Fringe"


def categories(db, args):
    db.row_factory = sqlite3.Row
    for format_ in args.formats or FORMATS:
        groups = collections.defaultdict(list)
        for row in db.execute("SELECT s.*, c.name, c.implemented FROM scores s JOIN cards c USING(oracle_id) "
                              "WHERE format = ? ORDER BY score DESC, name", (format_,)):
            groups[category(row)].append(row)
        print(FORMATS[format_])
        for name in CATEGORIES:
            rows = groups[name]
            have = sum(row["implemented"] for row in rows)
            step = max(1, len(rows) // max(args.examples, 1))
            examples = ", ".join(f"{row['name']} {row['score']:g}" for row in rows[step // 2::step][:args.examples])
            print(f"  {name:17} {len(rows):5}  {have:5} implemented  {examples}")


# ---- Reading it ----------------------------------------------------------------------------------------------------

DETAIL = ("score", "breadth", "core", "event_share", "deck_share", "league_share", "archetypes", "best_archetype",
          "best_archetype_percent", "best_archetype_decks", "best_archetype_meta", "lists", "kinds", "first_seen",
          "last_seen")


def tables(db):
    """The header and rows of the two exports: every card, the most critical first, and every score with its parts."""
    values = collections.defaultdict(dict)
    for card, format_, value in db.execute("SELECT oracle_id, format, score FROM scores"):
        values[card][format_] = value
    rows = []
    for oracle, name, implemented in db.execute("SELECT oracle_id, name, implemented FROM cards"):
        mine = values.get(oracle, {})
        order = (-max(mine.values(), default=0), -sum(mine.values()), name, oracle)
        rows.append((order, [name, *(mine.get(format_) for format_ in FORMATS), bool(implemented)]))
    rows.sort(key=lambda row: row[0])
    main = (["Card", *FORMATS.values(), "Implemented"], [row for _, row in rows])
    order = "CASE s.format " + " ".join(f"WHEN '{f}' THEN {i}" for i, f in enumerate(FORMATS)) + " END"
    detail = [[row[0], FORMATS[row[1]], bool(row[2]), *row[3:]] for row in db.execute(
        f"SELECT c.name, s.format, c.implemented, {', '.join('s.' + column for column in DETAIL)} FROM scores s "
        f"JOIN cards c USING(oracle_id) ORDER BY {order}, s.score DESC, c.name, c.oracle_id")]
    return main, (["Card", "Format", "Implemented", *(c.replace("_", " ").capitalize() for c in DETAIL)], detail)


def export(db, args):
    sheets = dict(zip(("coverage", "coverage-detail"), tables(db)))
    for name, (header, rows) in sheets.items():
        with open(os.path.join(OUT, name + ".csv"), "w", encoding="utf-8", newline="") as f:
            writer = csv.writer(f, lineterminator="\n")
            writer.writerow(header)
            writer.writerows([str(v).upper() if isinstance(v, bool) else v for v in row] for row in rows)
        print(f"{len(rows)} rows to {name}.csv")
    try:
        import openpyxl
        from openpyxl.styles import Font
        from openpyxl.utils import get_column_letter
    except ImportError:
        print("coverage.xlsx not written: it needs openpyxl (python -m venv, then pip install openpyxl in it)")
        return
    book = openpyxl.Workbook(write_only=True)
    for title, (header, rows), widths in (("Coverage", sheets["coverage"], {"Card": 42}),
                                          ("Detail", sheets["coverage-detail"],
                                           {"Card": 42, "Best archetype": 32, "Kinds": 30, "Best archetype percent": 24,
                                            "Best archetype decks": 22, "Best archetype meta": 21})):
        sheet = book.create_sheet(title)
        sheet.freeze_panes = "B2"
        sheet.auto_filter.ref = f"A1:{get_column_letter(len(header))}{len(rows) + 1}"
        for index, column in enumerate(header, 1):
            sheet.column_dimensions[get_column_letter(index)].width = widths.get(column, 14)
        cells = []
        for column in header:
            cell = openpyxl.cell.WriteOnlyCell(sheet, column)
            cell.font = Font(bold=True)
            cells.append(cell)
        sheet.append(cells)
        for row in rows:
            sheet.append(["'" + v if isinstance(v, str) and v.startswith("=") else v for v in row])
    book.save(os.path.join(OUT, "coverage.xlsx"))
    print("coverage.xlsx written")


def missing(db, args):
    for name, value, breadth, best, percent in db.execute(
            "SELECT name, score, breadth, best_archetype, best_archetype_percent FROM scores "
            "JOIN cards USING(oracle_id) WHERE format = ? AND NOT implemented ORDER BY score DESC, name LIMIT ?",
            (args.format, args.n)):
        print(f"{value:5.1f}  {name}  (breadth {breadth:.0f}"
              + (f"; {percent:.0f}% of {best})" if best else ")"))


def why(db, args):
    oracle = Names(db).find(args.name)
    if not oracle:
        sys.exit(f"no card {args.name!r}")
    name, implemented, path, flag = db.execute(
        "SELECT name, implemented, card_file, flag FROM cards WHERE oracle_id = ?", (oracle,)).fetchone()
    print(f"{name}{f' [{flag}]' if flag else ''}: {'implemented, ' + path if implemented else 'not implemented'}")
    for format_, value, text in db.execute("SELECT format, score, status FROM status WHERE oracle_id = ?", (oracle,)):
        seen = db.execute("SELECT COUNT(*) FROM evidence WHERE oracle_id = ? AND format = ?",
                          (oracle, format_)).fetchone()[0]
        print(f"  {FORMATS[format_]:11} {'' if value is None else value:>5}  {text}"
              + (f", though in {seen} lists read" if seen and value is None else ""))


def check(db, args):
    """What has to hold of the database; prints what does not."""
    one = lambda sql: db.execute(sql).fetchone()[0]
    meta = dict(db.execute("SELECT key, value FROM meta"))
    cards, left_out = one("SELECT COUNT(*) FROM cards"), sum(json.loads(meta["left out"]).values())
    unmatched = json.loads(meta["unmatched files"])
    tests = {
        f"cards ({cards}) + left out ({left_out}) = Scryfall's objects ({meta['scryfall objects']})":
            cards + left_out == int(meta["scryfall objects"]),
        f"implemented ({one('SELECT SUM(implemented) FROM cards')}) + unmatched files ({len(unmatched)}) = card files "
        f"({meta['card files']})":
            one("SELECT SUM(implemented) FROM cards") + len(unmatched) == int(meta["card files"]),
        "every sighting is of a card and a list": not one(
            "SELECT COUNT(*) FROM sightings WHERE oracle_id NOT IN (SELECT oracle_id FROM cards) "
            "OR list NOT IN (SELECT id FROM lists)"),
        "every score is of a legal card, within 0-100": not one(
            "SELECT COUNT(*) FROM scores s JOIN legalities g USING(oracle_id, format) "
            "WHERE g.legality NOT IN ('legal', 'restricted') OR s.score NOT BETWEEN 0 AND 100"),
        "every card has a status in every format": one("SELECT COUNT(*) FROM status") == cards * len(FORMATS),
    }
    for text, holds in tests.items():
        print("ok  " if holds else "FAIL", text)
    for name, count in db.execute("SELECT name, COUNT(*) FROM cards GROUP BY name HAVING COUNT(*) > 1 ORDER BY name"):
        flags = [row[0] or "a card" for row in db.execute("SELECT flag FROM cards WHERE name = ?", (name,))]
        print(f"note: {count} cards are named {name} ({', '.join(flags)})")
    for name, count in db.execute("SELECT name, COUNT(*) FROM unknown_names GROUP BY name ORDER BY 2 DESC, 1"):
        print(f"note: unknown name {name!r} in {count} lists")
    for line in unmatched:
        print("note: unmatched file", line)
    return 0 if all(tests.values()) else 1


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    command = commands.add_parser("cards", help="refresh the cards, their legality and the implemented flag")
    command.add_argument("--cached", action="store_true", help="read only what is kept, ask no site")
    command = commands.add_parser("fetch", help="read decklists and store what is new")
    command.add_argument("formats", nargs="*", metavar="format", help="only these formats")
    command.add_argument("--source", choices=sorted(sources.SOURCES), help="only this source")
    command.add_argument("--days", type=int, default=45, help="how far back events are read")
    command.add_argument("--cached", action="store_true", help="read only what is kept, ask no site")
    command = commands.add_parser("score", help="recompute every score from the sightings")
    command.add_argument("--half-life", type=float, default=HALF_LIFE,
                         help="days in which an event's weight halves; 0 for none")
    commands.add_parser("export", help="write coverage.csv, coverage-detail.csv and coverage.xlsx")
    command = commands.add_parser("missing", help="the highest-scoring cards that are not implemented")
    command.add_argument("format", choices=FORMATS)
    command.add_argument("-n", type=int, default=40)
    command = commands.add_parser("why", help="a card's value, or the reason for its blank, in each format")
    command.add_argument("name")
    command = commands.add_parser("categories", help="count the proposed categories")
    command.add_argument("formats", nargs="*", metavar="format")
    command.add_argument("--examples", type=int, default=4)
    commands.add_parser("check", help="check the database against its sources")
    args = parser.parse_args()
    for format_ in getattr(args, "formats", None) or []:
        if format_ not in FORMATS:
            parser.error(f"no format {format_!r}: {', '.join(FORMATS)}")
    sources.cached = getattr(args, "cached", False)
    run = {"cards": refresh_cards, "fetch": fetch, "score": score, "export": export, "missing": missing, "why": why,
           "categories": categories, "check": check}[args.command]
    sys.exit(run(database(), args) or 0)


if __name__ == "__main__":
    main()
