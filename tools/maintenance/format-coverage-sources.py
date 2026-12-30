"""The decklist sources format-coverage.py reads, one function each. Not run by itself.

A source function yields lists: one deck, or one published aggregate (an archetype's page, EDHREC's top cards), as

    key, url, source, kind, format, event, event_url, date, archetype, placing, players, rules
    decks, of     for an aggregate, how many decks it sums up, and how many the source counted in all; None for a deck
    cards         [{name, main, side, decks, percent, of}]: copies for a deck; for an aggregate the average copies, the
                  decks that play the card, their percent, and `of` where the source counts it per card (EDHREC)

The key names the list for good, so a page read twice is stored once. Kinds: tournament, league, metagame, casual,
edhrec, commander, budget.

Every page is kept in target/format-cache, by the names format-scrape.py uses. A page that changes (a listing) is kept
once a day; with `cached` the newest copy is read and nothing is asked for. One request at a time to a site, with the
pause the site's robots.txt asks for or more, and a site that refuses ends that source's run.
"""

import datetime
import glob
import hashlib
import html
import importlib.util
import json
import os
import re
import sys
import time
import urllib.error
import urllib.request

sys.dont_write_bytecode = True  # no __pycache__ left in tools/maintenance

HERE = os.path.dirname(os.path.abspath(__file__))


def load(name):
    """A sibling script (their names have hyphens) as a module."""
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


scrape = load("format-scrape")
CACHE, TOP8 = scrape.CACHE, {name: site["top8"] for name, site in scrape.FORMATS.items()}
AGENT = "format-scrape/1.0"  # generic: a site learns nothing about who asks
# MTGTop8's robots.txt asks for 5 seconds and Cards Realm's for 2; mtgo.com stops serving events when read any faster.
PAUSES = {"www.mtgtop8.com": 5.2, "mtg.cardsrealm.com": 2.5, "www.mtgo.com": 6.0}
CONSTRUCTED = tuple(scrape.FORMATS)

cached = False  # read only what is kept
_last = {}


class Gone(Exception):
    """The page does not exist (or, with `cached`, is not kept)."""


class Refused(Exception):
    """The site does not want to be read, or cannot be; its source stops."""


def fetch(url, listing=False, holds=None):
    """A page's text. A listing is kept once a day, everything else for good. `holds` is what the page must have in it:
    a site can answer 200 with an empty page, which is not kept and is asked for once more, a minute later, before it
    counts as gone."""
    name = hashlib.sha1(url.encode()).hexdigest()
    path = os.path.join(CACHE, name + ".html")
    if listing:
        path = os.path.join(CACHE, f"{name}.{datetime.date.today().isoformat()}.html")
        if cached:
            path = max(glob.glob(os.path.join(CACHE, name + ".*-*.html")), default=path)
    if os.path.isfile(path):
        with open(path, encoding="utf-8", newline="") as f:
            text = f.read()
        if holds is None or holds in text:
            return text
    if cached:
        raise Gone(url)
    text = _ask(url)
    if holds is not None and holds not in text:
        time.sleep(60)
        text = _ask(url)
        if holds not in text:
            raise Gone(url)
    os.makedirs(CACHE, exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(text)
    return text


def _ask(url):
    site = url.split("/")[2]
    for attempt in (1, 2, 3):
        wait = PAUSES.get(site, 1.0) - (time.time() - _last.get(site, 0))
        if wait > 0:
            time.sleep(wait)
        request = urllib.request.Request(url, headers={"User-Agent": AGENT, "Accept": "*/*"})
        try:
            with urllib.request.urlopen(request, timeout=90) as response:
                raw = response.read()
            break
        except urllib.error.HTTPError as error:
            if error.code in (404, 410) or (site == "json.edhrec.com" and error.code == 403):
                raise Gone(url)  # EDHREC's store answers 403 for a page that does not exist
            if error.code < 500 or attempt == 3:
                raise Refused(f"{url}: {error}")
        except (urllib.error.URLError, OSError) as error:
            if attempt == 3:
                raise Refused(f"{url}: {error}")
        finally:
            _last[site] = time.time()
        time.sleep(30)
    try:
        return raw.decode("utf-8")
    except UnicodeDecodeError:  # MTGTop8 is Windows-1252
        return raw.decode("cp1252", "replace")


def plain(markup):
    return html.unescape(re.sub(r"\s+", " ", re.sub(r"<[^>]+>", " ", markup))).strip()


def deck_cards(pairs):
    """[(name, copies, in the sideboard)] summed to one entry a card."""
    cards = {}
    for name, copies, side in pairs:
        entry = cards.setdefault(name, {"name": name, "main": 0, "side": 0})
        entry["side" if side else "main"] += copies
    return list(cards.values())


def a_list(**fields):
    whole = dict.fromkeys(("url", "event", "event_url", "date", "archetype", "placing", "players", "rules",
                           "decks", "of"))
    whole.update(fields)
    return whole


# ---- Magic Online: every tournament's decks (the top 32) and each day's published 5-0 league decks ----------------

def mtgo(format_, days):
    base = "https://www.mtgo.com"
    since = datetime.date.today() - datetime.timedelta(days=days)
    month, links = datetime.date.today().replace(day=1), []
    while month >= since.replace(day=1):
        for link in re.findall(r'href="(/decklist/[^"]+)"', fetch(f"{base}/decklists/{month:%Y/%m}", listing=True,
                                                                        holds="/decklist/")):
            if link not in links:
                links.append(link)
        month = (month - datetime.timedelta(days=1)).replace(day=1)
    missing = 0
    for link in links:
        slug = link.split("/")[-1]
        held = re.search(r"-(\d{4}-\d\d-\d\d)", slug)
        if not slug.startswith(format_ + "-") or not held or held.group(1) < since.isoformat():
            continue
        marker = "window.MTGO.decklists.data = "
        try:
            page = fetch(base + link, holds=marker)
        except Gone:  # announced, not published yet; or the site serves no events for now
            missing += 1
            if missing >= 4 and not cached:
                raise Refused(f"{base}: {missing} events in a row did not open; try again later")
            continue
        missing = 0
        start = page.find(marker)
        data, _ = json.JSONDecoder().raw_decode(page[start + len(marker):])
        league = "-league-" in slug
        ranks = {row["loginid"]: int(row["rank"]) for row in data.get("final_rank") or data.get("standings") or []}
        for deck in data.get("decklists") or []:
            cards = [(card["card_attributes"]["card_name"], int(card["qty"]), part == "sideboard_deck")
                     for part in ("main_deck", "sideboard_deck") for card in deck.get(part) or []
                     if card["card_attributes"].get("card_name")]
            yield a_list(key=f"mtgo/{slug}/{deck.get('decktournamentid') or deck['loginid']}", url=base + link,
                         source="MTGO", kind="league" if league else "tournament", format=format_,
                         event=data.get("description") or data.get("name") or slug, event_url=base + link,
                         date=held.group(1), placing=None if league else ranks.get(deck["loginid"]),
                         players=(data.get("player_count") or {}).get("players"), cards=deck_cards(cards))


# ---- MTGTop8: paper events, the eight best-placed decks of each ------------------------------------------------------

def mtgtop8(format_, days, events=12, decks=8):
    base, code = "https://www.mtgtop8.com", TOP8[format_]
    since = datetime.date.today() - datetime.timedelta(days=days)
    seen, read = set(), 0
    for page in range(1, 11):
        rows = []
        listing = fetch(f"{base}/format?f={code}" + (f"&cp={page}" if page > 1 else ""), listing=True)
        for row in re.findall(r"<tr[^>]*class=hover_tr>.*?</tr>", listing, re.S):
            event, held = re.search(r"event\?e=(\d+)", row), re.search(r"(\d\d)/(\d\d)/(\d\d)", row)
            if event and held and event.group(1) not in seen:
                seen.add(event.group(1))
                rows.append((event.group(1), plain(row),
                             datetime.date(2000 + int(held.group(3)), int(held.group(2)), int(held.group(1)))))
        if not rows or max(row[2] for row in rows) < since:
            return
        for event, name, held in rows:
            # Magic Online's events are read from mtgo.com, and the small daily online ones never have eight decks.
            if held < since or re.match(r"(Daily League|Free entry|MTGO|The Decks to Beat)", name):
                continue
            if read >= events:
                return
            url = f"{base}/event?e={event}&f={code}"
            try:
                text = fetch(url)
            except Gone:
                if cached:
                    return  # past what was fetched
                continue
            listed = {}
            for deck, label in re.findall(rf"<a href=\?e={event}&d=(\d+)&f={code}[^>]*>([^<]+)</a>", text):
                listed.setdefault(deck, html.unescape(label).strip())
            if len(listed) < decks:
                continue
            read += 1
            players = re.search(r"(\d+) players", text)
            name = re.sub(r"\s*(NEW)?\s*\d\d/\d\d/\d\d.*$", "", name)
            for placing, (deck, label) in enumerate(list(listed.items())[:decks], 1):
                cards = []
                for line in fetch(f"{base}/mtgo?d={deck}").splitlines():
                    match = re.match(r"^(SB:\s*)?(\d+)x?\s+(.+?)\s*$", line.strip())
                    if match:
                        cards.append((match.group(3), int(match.group(2)), bool(match.group(1))))
                yield a_list(key=f"mtgtop8/{deck}", url=f"{base}/event?e={event}&d={deck}&f={code}", source="MTGTop8",
                             kind="tournament", format=format_, event=name, event_url=url, date=held.isoformat(),
                             archetype=label, placing=placing, players=players and int(players.group(1)),
                             cards=deck_cards(cards))


# ---- Cards Realm: the hundred most-played archetypes, and how many of each one's decks play each card ---------------

def cardsrealm(format_, days):
    base = "https://mtg.cardsrealm.com/en-us/meta-decks/" + format_
    page = fetch(base, listing=True)
    total = re.search(r"(\d+)\s*Decks &middot; last (\d+) days", page)
    updated = re.search(r'Updated <time datetime="(\d{4}-\d\d-\d\d)"', page)
    if not total or not updated:
        raise Refused(f"{base}: the page has changed")
    date = updated.group(1)
    rows = re.findall(rf'<a href="/en-us/meta-decks/{format_}/([^"/]+)" title="([^"]*)">[^<]*</a>\s*</span></p>\s*'
                      r'<p class="league_players_vldp">\s*(\d+)\s*<span', page)
    for slug, name, decks in rows:
        if re.fullmatch(r"([wubrgc]-)*[wubrgc]", slug):
            continue  # "b-r": the decks the site could not name, not an archetype
        try:
            text = fetch(f"{base}/{slug}", listing=True)
        except Gone:
            continue
        cards, side = {}, False
        text = text[max(text.find('id="main"'), 0):]
        for part in re.split(r"(<h2[^>]*>.*?</h2>)", text, flags=re.S):
            if part.startswith("<h2"):
                title = plain(part)
                if not re.match(r"(Main Deck|Sideboard) cards", title):
                    if cards:
                        break
                side = title.startswith("Sideboard")
                continue
            for card, copies, percent in re.findall(r'<span itemprop="name">([^<]*)</span></a></p>\s*<p>\s*([\d.]+) in '
                                                    r"([\d.]+)% of decks", part):
                entry = cards.setdefault(html.unescape(card), {"main": 0, "side": 0, "percent": 0.0})
                entry["side" if side else "main"] = float(copies)
                entry["percent"] = max(entry["percent"], float(percent))
        yield a_list(key=f"cardsrealm/{format_}/{slug}/{date}", url=f"{base}/{slug}", source="Cards Realm",
                     kind="metagame", format=format_, date=date, archetype=html.unescape(name), decks=int(decks),
                     of=int(total.group(1)), event=f"last {total.group(2)} days",
                     cards=[dict(entry, name=card, decks=round(int(decks) * entry["percent"] / 100))
                            for card, entry in cards.items()])


# ---- EDHREC: how many Commander decks play each card, in all and for each of the top commanders --------------------

def edhrec(format_, days, commanders=200, budgets=100):
    base, web = "https://json.edhrec.com/pages/", "https://edhrec.com/"
    today = [None]

    def page(path):
        text = fetch(base + path, listing=True)
        return json.loads(text)

    def paged(path, limit):
        data = page(path)["container"]["json_dict"]["cardlists"][0]
        views, more = list(data["cardviews"]), data.get("more")
        for _ in range(limit - 1):
            if not more:
                break
            data = page(more)
            views += data["cardviews"]
            more = data.get("more")
        return views

    name = hashlib.sha1((base + "top/year.json").encode()).hexdigest()
    tops = [("top", paged("top/year.json", 150)), ("top/lands", paged("top/lands.json", 30))]
    kept = max(glob.glob(os.path.join(CACHE, name + ".*-*.html")))
    today[0] = kept.split(".")[-2]
    total = max(view.get("potential_decks") or 0 for view in tops[0][1])
    for path, views in tops:
        cards = {}
        for view in views:
            if view.get("potential_decks"):
                cards[view["name"]] = {"name": view["name"], "main": 1, "side": 0, "decks": view["num_decks"],
                                       "percent": 100 * view["num_decks"] / view["potential_decks"],
                                       "of": view["potential_decks"]}
        yield a_list(key=f"edhrec/{path}/{today[0]}", url=web + path, source="EDHREC", kind="edhrec",
                     format=format_, date=today[0], event="past 2 years", decks=total, of=total,
                     cards=list(cards.values()))
    for index, commander in enumerate(paged("commanders/year.json", (commanders + 99) // 100)[:commanders]):
        for kind, suffix in (("commander", ""), ("budget", "/budget")):
            if kind == "budget" and index >= budgets:
                continue
            path = f"commanders/{commander['sanitized']}{suffix}"
            try:
                data = page(path + ".json")["container"]["json_dict"]
            except Gone:
                continue
            built = data["card"]["num_decks"]
            cards = {}
            for cardlist in data["cardlists"]:
                for view in cardlist["cardviews"]:
                    cards[view["name"]] = view
            if not built:
                continue
            rows = [{"name": card, "main": 1, "side": 0, "decks": view["num_decks"],
                     "percent": 100 * view["num_decks"] / (view.get("potential_decks") or built),
                     "of": view.get("potential_decks") or built} for card, view in cards.items()]
            for half in commander["name"].split(" // ") if commander["name"] not in cards else []:
                rows.append({"name": half, "main": 1, "side": 0, "decks": built, "percent": 100.0, "of": built})
            yield a_list(key=f"edhrec/{path}/{today[0]}", url=web + path, source="EDHREC", kind=kind, format=format_,
                         date=today[0], event="past 2 years", archetype=commander["name"], decks=built, of=total,
                         cards=rows)


# ---- Old School: the only lists published as text on sites that may be read ------------------------------------------

# Misspelled in the posts, and no other card's name.
SPELLED = {"Disruptive Scepter": "Disrupting Scepter", "Black Knght": "Black Knight", "Dust to to Dust": "Dust to Dust",
           "Flash Fire": "Flashfires", "Greater Relam of Preservation": "Greater Realm of Preservation",
           "Jayemade Tome": "Jayemdae Tome", "Jaymaede Tome": "Jayemdae Tome", "Lighting Bolt": "Lightning Bolt",
           "Llanowar Eles": "Llanowar Elves", "Sol Rin": "Sol Ring", "Swamps": "Swamp",
           "Tawnos's Cofin": "Tawnos's Coffin", "Telekinesis[/Sideboard][/deck]": "Telekinesis",
           "Vesuvan Doppleganger": "Vesuvan Doppelganger"}


def _post_text(markup):
    markup = re.sub(r"(?i)<br\s*/?>|</(p|div|li|tr|h\d|td)>", "\n", markup)
    text = html.unescape(re.sub(r"<[^>]+>", "", markup)).replace("\u2019", "'")
    return re.sub(r"[ \t\xa0]+", " ", text)


def _post_decks(text):
    """The decklists written out in a post: runs of "4 Lightning Bolt" lines, each with the line above it."""
    lines, joined = [line.strip() for line in text.split("\n") if line.strip()], []
    while lines:
        line = lines.pop(0)
        if re.fullmatch(r"\d{1,2}x?", line) and lines:  # the count and the name in two cells
            line += " " + lines.pop(0)
        joined.append(line)
    decks, cards, head, previous, side = [], [], "", "", False
    for line in joined + [""]:
        match = re.match(r"^(\d{1,2})x?\s+([A-Z][^\d:]{2,45})$", line)
        if match:
            if not cards:
                head, side = previous, False
            name = match.group(2).strip()
            cards.append((SPELLED.get(name, name), int(match.group(1)), side))
        elif re.match(r"(?i)side ?board", line) and cards:
            side = True
        elif re.match(r"(?i)\W?(mana sources|business|lands?|creatures?|spells?|artifacts?|main ?deck|enchantments?|"
                      r"instants?|sorcer)", line):
            continue
        else:
            if 55 <= sum(copies for _, copies, _ in cards) <= 90:
                decks.append((head, cards))
            cards, previous = [], line
    return decks


def oldschool(format_, days):
    central = ("https://www.eternalcentral.com/wp-json/wp/v2/posts?search=old+school+coverage&per_page=60"
               "&_fields=date,link,content")
    for post in json.loads(fetch(central)):
        if not re.search(r"/oldschoolew20\d\d/$", post["link"]):
            continue
        year = post["date"][:4]
        for number, (head, cards) in enumerate(_post_decks(_post_text(post["content"]["rendered"]))):
            match = re.match(r"(.+?),? (?:by|\u2013) ", head)
            archetype = match.group(1).strip(", ") if match else None
            if archetype and re.search(r" \u2013 ", head):
                archetype = head.split(" \u2013 ")[1]  # 2016 writes "Player - Deck"
            yield a_list(key=f"eternalcentral/{post['link'].rstrip('/').split('/')[-1]}/{number}", url=post["link"],
                         source="Eternal Central", kind="tournament", format=format_, date=post["date"][:10],
                         event=f"Eternal Weekend Old School {year}", event_url=post["link"], archetype=archetype,
                         rules="Eternal Central", cards=deck_cards(cards))
    for start in (1, 151, 301):
        url = "https://oldschool-mtg.blogspot.com/feeds/posts/default?alt=json&max-results=150"
        feed = json.loads(fetch(url + (f"&start-index={start}" if start > 1 else "")))["feed"]
        for post in feed.get("entry", []):
            title = post["title"]["$t"]
            if "Worlds '94" in title:
                continue  # a deck of 1994, not of the format
            link = next(l["href"] for l in post["link"] if l["rel"] == "alternate")
            for number, (_, cards) in enumerate(_post_decks(_post_text(post.get("content", {}).get("$t", "")))):
                yield a_list(key=f"oldschool-mtg/{link.split('/')[-1]}/{number}", url=link,
                             source="Old School MTG blog", kind="casual", format=format_,
                             date=post["published"]["$t"][:10], event=title, event_url=link,
                             rules="Swedish", cards=deck_cards(cards))


SOURCES = {
    "mtgo": (mtgo, CONSTRUCTED),
    "mtgtop8": (mtgtop8, CONSTRUCTED),
    "cardsrealm": (cardsrealm, CONSTRUCTED),
    "edhrec": (edhrec, ("commander",)),
    "oldschool": (oldschool, ("oldschool",)),
}
