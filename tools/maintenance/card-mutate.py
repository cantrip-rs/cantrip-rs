"""Breaks a card's code one small change at a time and runs its scenarios against each: every change no scenario
catches is a decision of the card's own code that no expectation would catch being wrong (the add-cards skill's
"break the card", step 5, done by the machine).

    python tools/maintenance/card-mutate.py "Card Name"            # every change, one build and run each
    python tools/maintenance/card-mutate.py "Card Name" --list     # the changes it would try, nothing built
    python tools/maintenance/card-mutate.py "Card Name" --lines 12-30 --max 20
    python tools/maintenance/card-mutate.py "Card Name" --file crates/cantrip-mechanics/src/tokens.rs --lines 40-60
    python tools/maintenance/card-mutate.py "Card Name" --whole    # with every card in the build, not only those played

The changes: a number one more and one less; `<` and `<=`, `>` and `>=` swapped, `==` and `!=`; `&&` and `||`;
`true` and `false`; a `!` dropped; `+` and `-`; a statement that calls the game left out. Each is built and the card's
scenarios run (`corpus -- --card`, under `CANTRIP_VERIFY` as the test suite runs them): one that fails is CAUGHT, one
that passes SURVIVED (a missing expectation - or an equivalent change, which the report names as such when you have read
it), one that does not compile is skipped. Each change is made as card-check.py makes a break: the file's text held in
the ledger folder first, the change written and read back, the file put back - verified, and only while it still holds
the change - before the next, with the worktree held from first run to last (card-check's hold, which a `run mutate`
already has). A run killed with a change in the file leaves it for the next card-check call to put back; one that
cannot put it back, or finds the file changed by another hand, stops (exit 4) and says what to do.

A build holds only the cards the card's scenarios play (the `mutate` profile, with `CANTRIP_CARDS_ONLY` naming them, which
crates/cantrip-cards/build.rs reads): seconds a change, where a build of every card takes most of a minute. The profile keeps
its own place under `target/`, so it costs the `cards` build nothing; the first run in a tree builds the engine for it. A card
reached some way the scan cannot see (a definition made inside another definition, say) may not fail the unchanged run: then
a change that only reaches it is counted caught where the whole build would say survived; `--whole` builds every card.
"""

import argparse
import importlib.util
import os
import re
import subprocess
import sys
import time

sys.stdout.reconfigure(encoding="utf-8")

_spec = importlib.util.spec_from_file_location("new_card", os.path.join(os.path.dirname(__file__), "new-card.py"))
new_card = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(new_card)

ROOT = new_card.ROOT
PROFILE = "mutate"
FEW_CARDS = os.path.join(ROOT, "target", "card-mutate-cards.txt")

# (name, pattern, replacement): each match on a code line is one change.
SWAPS = [
    # A comparison has a space on each side; a generic (`Vec<ObjectId>`, `Result<(), Suspend> {`) does not.
    ("<= to <", r"(?<=\s)<=(?=\s)", "<"),
    ("< to <=", r"(?<=\s)<(?=\s)", "<="),
    (">= to >", r"(?<=\s)>=(?=\s)", ">"),
    ("> to >=", r"(?<=\s)>(?=\s)", ">="),
    ("== to !=", r"==", "!="),
    ("!= to ==", r"!=", "=="),
    ("&& to ||", r"&&", "||"),
    ("|| to &&", r"(?<=\s)\|\|(?=\s)", "&&"),
    ("true to false", r"\btrue\b", "false"),
    ("false to true", r"\bfalse\b", "true"),
    ("! dropped", r"(?<![\w!=)\]])!(?=[\w(])", ""),
    ("+ to -", r"(?<=\s)\+(?=\s)", "-"),
    ("- to +", r"(?<=\s)-(?=\s)", "+"),
]

NUMBER = re.compile(r"(?<![\w.#])(\d+)(?![\w.])")
# A statement that does something to the game: `g.draw(you, 1)?;`, `effects::pump(g, ...);`.
CALL_STATEMENT = re.compile(r"^(\s*)(?!let\b|return\b|Ok\(|Err\()((?:g|game)\.\w+|\w+::\w+(?:::\w+)*)\(.*\)\??;\s*$")


def code_spans(line):
    """The parts of a line outside string literals and comments: (start, end) pairs."""
    spans, start, i, quote = [], 0, 0, None
    while i < len(line):
        c = line[i]
        if quote:
            if c == "\\":
                i += 2
                continue
            if c == quote:
                quote, start = None, i + 1
        elif c == '"':
            spans.append((start, i))
            quote = c
        elif line.startswith("//", i):
            spans.append((start, i))
            return spans
        i += 1
    if not quote:
        spans.append((start, len(line)))
    return spans


def mutants(lines, wanted):
    """Every change to the code lines in `wanted`: (line number, what, new line)."""
    out = []
    for n, line in enumerate(lines, 1):
        if n not in wanted:
            continue
        stripped = line.strip()
        if not stripped or stripped.startswith(("//", "use ", "#[", "pub static", "static ", "const ", "pub const")) \
                or "oracle::" in line:
            continue
        spans = code_spans(line)

        def inside(m):
            return any(a <= m.start() and m.end() <= b for a, b in spans)

        for m in NUMBER.finditer(line):
            if not inside(m) or re.search(r"(?:as\s+u\d+|\{|::)\s*$", line[:m.start()]):
                continue
            value = int(m.group(1))
            for new in (value + 1, value - 1):
                if new >= 0:
                    out.append((n, f"{value} to {new}", line[:m.start()] + str(new) + line[m.end():]))
        for what, pattern, replacement in SWAPS:
            for m in re.finditer(pattern, line):
                if inside(m) and "->" not in line[max(0, m.start() - 1):m.end() + 1] and "=>" not in line[max(0, m.start() - 1):m.end() + 1]:
                    out.append((n, what, line[:m.start()] + replacement + line[m.end():]))
        m = CALL_STATEMENT.match(line)
        if m and inside(re.search(re.escape(m.group(2)), line)):
            out.append((n, "statement left out", m.group(1) + "// (left out by card-mutate)"))
    return out


def parse_lines(text, count):
    if not text:
        return set(range(1, count + 1))
    wanted = set()
    for part in text.split(","):
        a, _, b = part.partition("-")
        wanted.update(range(int(a), int(b or a) + 1))
    return wanted


def imports(text):
    """The names a file's `use` lines bring in (an alias is the name), each with the path it stands for."""
    names = {}
    for path in re.findall(r"^\s*(?:pub\s+)?use\s+([^;]*);", text, re.M):
        head, brace, rest = path.partition("{")
        for item in (rest.rstrip("} \n").split(",") if brace else [path]):
            item = " ".join(item.split())
            if item:
                full, _, alias = (head * bool(brace) + item).partition(" as ")
                names[alias.strip() or full.split("::")[-1].strip()] = full.strip()
    return names


def shared_definitions():
    """A card file for each definition the mechanics crate shares, a token or a named emblem, which comes into the card table
    only in some card's `EXTRA`: without one the game stops at it, by a route no deck names."""
    providers = {}
    for name in sorted(os.listdir(new_card.CARDS)):
        with open(os.path.join(new_card.CARDS, name), encoding="utf-8") as f:
            text = f.read()
        found = re.search(r"pub static EXTRA:[^=]*=(.*?);\s*$", text, re.S | re.M)
        if not found:
            continue
        for shared in re.findall(r"&(\w+(?:::\w+)+)", found[1]):
            providers.setdefault(shared, name[:-3])
        # A bare entry the file does not define itself comes in by a `use`, an alias (`as`) included.
        imported = imports(text)
        for bare in re.findall(r"&(\w+)\s*[,\]]", found[1]):
            if bare in imported and not re.search(rf"\b(?:static|const)\s+{bare}\b", text):
                providers.setdefault(imported[bare], name[:-3])
    return set(providers.values())


def dungeons():
    """The card files that define a dungeon (CR 309): `dungeon: &[..]`, the arrows of its rooms."""
    found = set()
    for name in os.listdir(new_card.CARDS):
        if name.endswith(".rs"):
            with open(os.path.join(new_card.CARDS, name), encoding="utf-8") as f:
                if "    dungeon: &[" in f.read():
                    found.add(name[:-3])
    return found


def played(card):
    """The card files it takes to play this card's scenarios: their decks' cards, the files those name, and the definitions
    any of them may reach."""
    stems = {new_card.file_stem(card)}
    for path in new_card.card_scenarios.scenarios_using(card, new_card.SCRIPTS, new_card.CONTENT):  # what `corpus --card` runs
        with open(path, encoding="utf-8-sig") as f:
            stems.update(new_card.file_stem(deck) for deck in new_card.card_scenarios.scenario_cards(f.read()))
    exists = lambda stem: os.path.exists(os.path.join(new_card.CARDS, stem + ".rs"))
    stems = {stem for stem in stems if exists(stem)} | shared_definitions()
    todo = list(stems)
    while todo:
        with open(os.path.join(new_card.CARDS, todo.pop() + ".rs"), encoding="utf-8") as f:
            text = f.read()
        # A venture enters a dungeon no deck names (CR 309.2a): without the dungeons' files it does nothing, and with some of them
        # it offers fewer than the game does.
        if re.search(r"take_the_initiative|venture", text):
            for stem in dungeons() - stems:
                stems.add(stem)
                todo.append(stem)
        for stem in re.findall(r"\b(?:super|crate)::(?:r#)?(\w+)::", text):
            if stem not in stems and exists(stem):
                stems.add(stem)
                todo.append(stem)
    return stems


RUN_LIMIT = 240  # seconds a card's own scenarios may run on a broken card before it is taken to loop


def run_scenarios(card, few=False):
    """'caught', 'survived' or 'no build', with the command's output; 'cards missing' if a build of few cards lacks one.
    The runner is built first and then run on a clock: a break can make a card loop for ever (a trigger that sets
    itself off again), and a run that does not finish is that break caught, not a run to wait out."""
    profile = PROFILE if few else "cards"
    build = subprocess.run(["cargo", "build", "--profile", profile, "-q", "-p", "cantrip-script", "--bin", "corpus"],
                           cwd=ROOT, env=corpus_env(few), capture_output=True, text=True, encoding="utf-8",
                           errors="replace")
    out = build.stdout + build.stderr
    if build.returncode or "error[" in out or "could not compile" in out:
        return "no build", out
    exe = os.path.join(ROOT, "target", profile, "corpus.exe" if os.name == "nt" else "corpus")
    proc = subprocess.Popen([exe, "--card", card, "--brief"], cwd=ROOT, env=corpus_env(few), stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace")
    try:
        ran, _ = proc.communicate(timeout=RUN_LIMIT)
    except subprocess.TimeoutExpired:
        proc.kill()
        ran, _ = proc.communicate()
        return "caught", (out + (ran or "")[-2000:] +
                          f"\n  FAIL (did-not-finish): the scenarios did not finish in {RUN_LIMIT} s - the card loops")
    out += ran or ""
    if re.search(r"\b0 pass, 0 fail\b", out):
        return "no scenarios", out
    if few and not re.search(r"\b0 need cards", out):
        return "cards missing", out
    return ("survived" if proc.returncode == 0 else "caught"), out


def corpus_env(few):
    """The corpus as `tools/test.cmd` and `tools/test.sh` run it, under `CANTRIP_VERIFY`: a resolution that changes the
    game twice with no event and says neither `Game::end_sentence` nor `Game::one_instruction` between is refused, so
    leaving either out is caught, not a survivor. A build of few cards also names them (`CANTRIP_CARDS_ONLY`)."""
    env = dict(os.environ, CANTRIP_VERIFY="1")
    if few:
        env["CANTRIP_CARDS_ONLY"] = FEW_CARDS
    return env


def name_few_cards(card):
    """Writes the list a build of few cards reads, only if it changed, since a change rebuilds them."""
    text = "\n".join(sorted(played(card))) + "\n"
    os.makedirs(os.path.dirname(FEW_CARDS), exist_ok=True)
    if not os.path.exists(FEW_CARDS) or open(FEW_CARDS, encoding="utf-8").read() != text:
        with open(FEW_CARDS, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("card")
    parser.add_argument("--file", help="the file to change, when not the card's own (a shared mechanic it uses)")
    parser.add_argument("--lines", help="only these lines, as 12-30,41")
    parser.add_argument("--max", type=int, default=0, help="at most this many changes")
    parser.add_argument("--list", action="store_true", help="list the changes and build nothing")
    parser.add_argument("--whole", action="store_true", help="build every card, not only those the card's scenarios play")
    args = parser.parse_args()

    path = os.path.join(ROOT, args.file) if args.file else os.path.join(new_card.CARDS, new_card.file_stem(args.card) + ".rs")
    if not os.path.exists(path):
        sys.exit(f"no file {os.path.relpath(path, ROOT)} (a card of characteristics alone has no code to break)")
    rel = os.path.relpath(path, ROOT).replace("\\", "/")
    with open(path, "rb") as f:
        original_bytes = f.read()
    original = original_bytes.decode("utf-8")
    newline = "\r\n" if "\r\n" in original else "\n"
    lines = original.split(newline)
    found = mutants(lines, parse_lines(args.lines, len(lines)))
    if args.max:
        found = found[:args.max]
    if args.list:
        for n, what, new in found:
            print(f"{rel}:{n}: {what}\n    {new.strip()}")
        print(f"{len(found)} changes")
        return 0

    # The worktree is held from the unchanged run to the last restore (card-check's hold: a `run mutate` already holds
    # it for us), and a break or mutant a killed run left in it is put back first, or the run refuses.
    check = card_check()
    refused = check.check_held("run")
    if refused:
        return refused
    try:
        release = check.take_worktree(args.card, "mutate", ["mutate"])
    except check.Busy as busy:
        holder = busy.args[0]
        print(f"another card-check run is using this worktree: `{holder.get('command', '?')}` for "
              f"{holder.get('card', '?')} (pid {holder.get('pid', '?')}), and mutants made beside it would be played "
              f"with its changes. {check.way_out(holder)}")
        return 5
    try:
        return mutate(args, check, path, rel, original_bytes, lines, newline, found)
    finally:
        release()


def card_check():
    """card-check.py, whose held text, verified writes and worktree hold every change a tool writes into the tree goes
    through: a mutant is a break the machine makes."""
    if not _card_check:
        spec = importlib.util.spec_from_file_location("card_check", os.path.join(os.path.dirname(__file__), "card-check.py"))
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        _card_check.append(module)
    return _card_check[0]


_card_check = []


def mutate(args, check, path, rel, original_bytes, lines, newline, found):
    dirty = subprocess.run(["git", "diff", "--quiet", "--", path], cwd=ROOT).returncode != 0
    if dirty:
        print(f"note: {rel} has unstaged changes; it is restored to them after each change")
    print(f"the unchanged card first: its scenarios must pass")
    few = not args.whole
    if few:
        name_few_cards(args.card)
        verdict, out = run_scenarios(args.card, few=True)
        if verdict != "survived":
            print(f"a build of only the cards it plays gives {verdict}: building every card instead")
            few = False
    if not few:
        verdict, out = run_scenarios(args.card)
    if verdict != "survived":
        print(out[-3000:])
        sys.exit(f"{args.card}'s scenarios do not pass as the card stands ({verdict}): fix that first")

    survived, results = [], {"caught": 0, "survived": 0, "no build": 0}
    started = time.time()
    try:
        for i, (n, what, new) in enumerate(found, 1):
            # Each mutant as card-check makes a break: the file's text held in the ledger folder first (a run killed
            # with a mutant in the file leaves it for the next card-check call to put back), the mutant written and
            # read back, and the file put back - verified - only while it still holds the mutant.
            mutant = newline.join(lines[:n - 1] + [new] + lines[n:]).encode("utf-8")
            change = f"card-mutate's change {rel}:{n} {what}"
            held = check.hold_original(args.card, path, change, original_bytes, mutant)
            written = check.write_verified(path, mutant) is None
            verdict = None
            try:
                if written:
                    verdict, _ = run_scenarios(args.card, few)
            finally:
                voided = check.put_back(path, original_bytes, mutant, held, change, f"{new.strip()!r} on line {n}",
                                        written)
            if not written or voided:
                raise check.RestoreFailed(
                    f"MUTANT VOID: {change} " + ("could not be written to the file" if not written else
                                                 f"was undone while its scenarios ran ({rel} was put back by another "
                                                 "hand)") + f": {rel} is as it was, and the run stops here - nothing "
                    "after it was tried. Run it again once nothing else writes the file.")
            results[verdict if verdict in results else "no build"] += 1
            mark = {"caught": "caught", "survived": "SURVIVED", "no build": "no build"}.get(verdict, verdict)
            print(f"[{i}/{len(found)}] {rel}:{n} {what}: {mark}", flush=True)
            if verdict == "survived":
                survived.append((n, what, new))
    except check.RestoreFailed as failed:  # the file is left as `put_back` says; no tally, so nothing reads as done
        print(str(failed), flush=True)
        return 4
    finally:
        # The corpus binary was last built from a mutant: build it again from the restored file, so a scenario run
        # that uses the binary directly afterwards tests the card as it stands.
        rebuilt = subprocess.run(["cargo", "build", "--profile", PROFILE if few else "cards", "-q", "-p", "cantrip-script", "--bin", "corpus"],
                                 cwd=ROOT, env=corpus_env(few), capture_output=True)
        # The file was just written, so its time is newer than any build's: the next build of any profile rebuilds from it.
        if rebuilt.returncode != 0:
            print(f"WARNING: the build from the restored {rel} failed; the next run rebuilds the card from the file as it stands")

    minutes = (time.time() - started) / 60
    print(f"\n{results['caught']} caught, {results['survived']} survived, {results['no build']} did not build"
          f" ({minutes:.1f} min); {rel} restored")
    for n, what, new in survived:
        print(f"SURVIVED {rel}:{n}: {what}\n    was: {lines[n - 1].strip()}\n    now: {new.strip()}")
        if "end_sentence" in lines[n - 1] or "one_instruction" in lines[n - 1]:
            print("    A survivor is no reason to delete this line. Game::one_instruction's contract decides: it is owed\n"
                  "    between two changes a resolution makes with NO event (a continuous effect begun, an object becoming a\n"
                  "    copy), and it parts one sentence's continuous effect from the next's (CR 613.6). If either side of it is\n"
                  "    such a change, keep it and propose `card-check.py settle ... --by author`; the reviewer settles it.\n"
                  "    Only where every step beside it makes an event (a move, damage, life, a counter) is it not owed.")
    if survived:
        print("\nEach survivor is an expectation missing - or a change that means the same thing (say so in the report).")
    return 1 if survived else 0


if __name__ == "__main__":
    sys.exit(main())
