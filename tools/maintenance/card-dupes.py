"""Find the code a card's file shares with other cards' files: SKILL.md "Share what is the same".

    python tools/maintenance/card-dupes.py "Card Name" ["Other Card" ...]

For each function in the card's file, lists every other card file with a function whose body is the same once
comments and whitespace are dropped and the names that only pick a kind (`CounterKind::PlusOne`, `Subtype::Angel`,
`Color::Red`, numbers) are masked. A match is a candidate for one shared function in `cantrip-mechanics`, moved in the
same change - or two bodies that only look alike (one that reads "you" and one that reads "each opponent" are not the
same): read both before sharing. A body of one or two statements that only calls the engine is not reported.
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CARDS = os.path.join(ROOT, "crates", "cantrip-cards", "src", "cards")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import importlib.util  # noqa: E402

_spec = importlib.util.spec_from_file_location("new_card", os.path.join(os.path.dirname(__file__), "new-card.py"))
new_card = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(new_card)

KINDS = r"\b(?:CounterKind|Subtype|Color|CardType|Supertype|Keyword|Mana|ZoneKind|Step|Phase)::\w+"
MIN_STATEMENTS = 2
BRACE = re.compile(r"[{}]")


def functions(path):
    """(name, normalized body, statements) for each `fn` in a file, found by brace matching."""
    text = open(path, encoding="utf-8").read()
    text = re.sub(r"//[^\n]*", "", text)
    out = []
    for m in re.finditer(r"\bfn\s+(\w+)[^{;]*\{", text):
        depth, i = 1, len(text) + 1
        for brace in BRACE.finditer(text, m.end()):  # brace to brace, not character by character: 8,000 files
            depth += 1 if brace.group() == "{" else -1
            if not depth:
                i = brace.end()
                break
        body = text[m.end():i - 1]
        norm = re.sub(r"\s+", " ", re.sub(r"\b\d+\b", "N", re.sub(KINDS, "KIND", body))).strip()
        statements = norm.count(";") + norm.count("=>") + 1
        out.append((m.group(1), norm, statements))
    return out


def main():
    names = [a for a in sys.argv[1:] if not a.startswith("--")]
    if not names:
        sys.exit(__doc__)
    index = {}
    asked = [os.path.join(CARDS, new_card.file_stem(n) + ".rs") for n in names]
    if not any(s >= MIN_STATEMENTS for p in asked if os.path.exists(p) for _, _, s in functions(p)):
        print("no function body is shared with another card file")  # declarations alone: nothing to compare
        return 0
    for file in sorted(os.listdir(CARDS)):
        if file.endswith(".rs") and file != "mod.rs":
            for fname, norm, statements in functions(os.path.join(CARDS, file)):
                index.setdefault(norm, []).append((file, fname, statements))
    found = False
    for name in names:
        path = os.path.join(CARDS, new_card.file_stem(name) + ".rs")
        if not os.path.exists(path):
            print(f"{name}: no card file")
            continue
        mine = os.path.basename(path)
        for fname, norm, statements in functions(path):
            if statements < MIN_STATEMENTS:
                continue
            others = [(f, n) for f, n, _ in index.get(norm, []) if f != mine]
            if others:
                found = True
                print(f"{mine} fn {fname}: the same body as")
                for f, n in others:
                    print(f"    {f} fn {n}")
    if not found:
        print("no function body is shared with another card file")
    like_shared(names)
    return 0


NOT_CALLS = {"if", "match", "for", "while", "return", "let", "fn", "as", "usize", "into", "clone", "iter", "collect",
             "map", "filter", "any", "all", "unwrap_or", "contains", "is_some", "is_none", "and_then", "copied", "from",
             "new", "get", "len", "is_empty"}


def calls(norm):
    return frozenset(re.findall(r"\b([a-z_]\w+)\(", norm)) - NOT_CALLS


def like_shared(names):
    """A small helper in a card's file that makes exactly the engine calls a small shared function makes is most
    often a hand copy of it (three reviews in a row blocked on one: `control_a_swamp` beside `statics::you_control_a`,
    `indestructible_counter` beside `effects::counters_on_self`, each copied from a landed card that had the copy).
    The shared ones are listed to be read: a copy is replaced by a call (CLAUDE.md)."""
    mechanics = os.path.join(ROOT, "crates", "cantrip-mechanics", "src")
    shared = {}
    for file in sorted(os.listdir(mechanics)):
        if file.endswith(".rs"):
            for fname, norm, statements in functions(os.path.join(mechanics, file)):
                if statements <= 4 and calls(norm):
                    shared.setdefault(calls(norm), []).append(f"{file[:-3]}::{fname}")
    for name in names:
        path = os.path.join(CARDS, new_card.file_stem(name) + ".rs")
        if not os.path.exists(path):
            continue
        for fname, norm, statements in functions(path):
            same = shared.get(calls(norm)) if statements <= 4 else None
            if same:
                print(f"{os.path.basename(path)} fn {fname}: makes the same calls ({', '.join(sorted(calls(norm)))}) as "
                      f"shared {', '.join(same[:10])}{' ...' if len(same) > 10 else ''}\n"
                      "    read them: if one does what this does, call it and delete this")


if __name__ == "__main__":
    sys.exit(main())
