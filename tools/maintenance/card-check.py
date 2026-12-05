"""A card's checklist: what has been checked, on which files, and what an edit since has made stale.

    python tools/maintenance/card-check.py status "Card Name"
    python tools/maintenance/card-check.py run "Card Name" scenarios lint citations dupes coverage mutate   (or: all)
    python tools/maintenance/card-check.py break "Card Name" --in <file> --old "<text>" --new "<text>" --what "<the decision broken>"
    python tools/maintenance/card-check.py note "Card Name" "<what was checked by reading, and the answer>"
    python tools/maintenance/card-check.py settle "Card Name" --mutant "<words of a survivor>" --why "<why it means the same>" --by reviewer

The ledger is `.git/cantrip-card-checks/<card>.json` - local, shared by every worktree, never committed - so it outlives
the agent that wrote it: the author fills it, the reviewer starts from it, the coordinator reads it at landing. Nothing
in it is a claim: `run` runs the tool and records its result, `break` makes the edit itself, runs the card's scenarios,
records which went red (or that the break SURVIVED) and restores the file.

Every entry is tied to the files it was made on - the card's implementation (its content JSON and card file), its
scenarios, and for results that play the game the engine's crates - by hash. Edit the implementation and every entry
goes DIRTY; edit a scenario and the ones that read scenarios do (lint and dupes stay clean). `status` shows each entry
as CLEAN, DIRTY (and what changed) or MISSING. A CLEAN entry is not done again by anyone; a DIRTY one is run again.

A mutant card-mutate made that SURVIVED and means the same as the code (an `end_sentence` left out between two events,
a token's base size the card always overwrites) is settled by name with the reason: `mutate` is CLEAN when a reviewer
has settled every survivor of the recorded run. A settlement is tied to the card's files and scenarios as a SURVIVED
break is - any change, and the mutant may be observable now - and to the survivor's whole text (file, line, mutation,
the line before and after), so a re-run on the same files keeps it and another survivor never inherits it. An author's
settlement (`--by author`) is a proposal: shown, not counted.
"""
import argparse
import datetime
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import time

sys.stdout.reconfigure(encoding="utf-8")
sys.dont_write_bytecode = True

HERE = os.path.dirname(os.path.abspath(__file__))


def git(*args, cwd=None):
    return subprocess.run(["git", *args], cwd=cwd or HERE, capture_output=True, text=True, encoding="utf-8",
                          errors="replace").stdout.strip()


ROOT = os.path.normpath(git("rev-parse", "--show-toplevel"))
COMMON = os.path.normpath(os.path.join(ROOT, git("rev-parse", "--git-common-dir", cwd=ROOT)))
ENGINE = ["crates/cantrip-state", "crates/cantrip-rules", "crates/cantrip-api", "crates/cantrip-mechanics",
          "crates/cantrip-script"]
# What each check reads. `impl` is the card's content JSON and card file, `scen` its scenarios, `engine` the crates.
DEPS = {
    "lint": ("impl",),
    "dupes": ("impl",),
    "citations": ("impl", "scen"),
    "scenarios": ("impl", "scen", "engine"),
    "coverage": ("impl", "scen", "engine"),
    "mutate": ("impl", "scen"),
}
BREAK_DEPS = ("impl", "scen")
ORDER = ["scenarios", "lint", "citations", "dupes", "coverage", "mutate"]


def stem(name):
    return re.sub(r"[^a-z0-9]+", "_", name.replace("'", "").lower()).strip("_")


def impl_files(name):
    files = []
    rs = os.path.join(ROOT, "crates", "cantrip-cards", "src", "cards", stem(name) + ".rs")
    if os.path.exists(rs):
        files.append(rs)
    content = os.path.join(ROOT, "content")
    slug = stem(name).replace("_", "-") + ".json"
    for dataset in sorted(os.listdir(content)) if os.path.isdir(content) else []:
        path = os.path.join(content, dataset, "cards", slug)
        if os.path.exists(path):
            files.append(path)
    return files


_FILES, _ENGINE = {}, []  # found once a call: on a busy machine each lookup is seconds, and a batch asks it per break


def scenario_files(name):
    """The scenario files that use the card, as `corpus --card` selects them. Which files they are is settled once a call; what is in them
    is read each time it is hashed."""
    if name not in _FILES:
        _FILES[name] = find_scenario_files(name)
    return [f for f in _FILES[name] if os.path.exists(f)]


def find_scenario_files(name):
    """The scenarios `corpus --card` runs, by the runner's rule (card_scenarios.py)."""
    import importlib.util
    spec = importlib.util.spec_from_file_location("card_scenarios", os.path.join(HERE, "card_scenarios.py"))
    card_scenarios = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(card_scenarios)
    return card_scenarios.scenarios_using(name, os.path.join(ROOT, "scenarios"), os.path.join(ROOT, "content"))


def digest(parts):
    h = hashlib.sha256()
    for part in parts:
        h.update(part if isinstance(part, bytes) else part.encode("utf-8"))
        h.update(b"\0")
    return h.hexdigest()[:16]


def inputs(name):
    def of(files):
        return digest(x for f in files for x in (os.path.relpath(f, ROOT).replace("\\", "/"), open(f, "rb").read()))
    return {"impl": of(impl_files(name)), "scen": of(scenario_files(name)), "engine": engine_trees()}


def engine_trees():
    """The engine's hash, worked out once a call (see `engine_trees_now`): a break made in a shared file while the
    call runs is put back before anything else reads it."""
    if not _ENGINE:
        _ENGINE.append(engine_trees_now())
    return _ENGINE[0]


def engine_trees_now():
    """The engine crates as they are on disk, committed or not: their tree ids from a throwaway index holding the
    working files. Committing an edit therefore changes nothing here - only the files' contents do."""
    index = os.path.join(COMMON, f"cantrip-card-check-index-{os.getpid()}")
    env = dict(os.environ, GIT_INDEX_FILE=index)
    def run(*args):
        return subprocess.run(["git", *args], cwd=ROOT, env=env, capture_output=True, text=True, encoding="utf-8",
                              errors="replace").stdout.strip()
    try:
        shutil.copyfile(os.path.join(ROOT, git("rev-parse", "--git-path", "index", cwd=ROOT)), index)
        run("add", "-A", "--", *ENGINE)
        tree = run("write-tree")
        return digest([git("rev-parse", *[f"{tree}:{p}" for p in ENGINE], cwd=ROOT)])
    finally:
        if os.path.exists(index):
            os.remove(index)


def ledger_path(name):
    return os.path.join(COMMON, "cantrip-card-checks", stem(name) + ".json")


def load(name):
    try:
        with open(ledger_path(name), encoding="utf-8") as f:
            return json.load(f)
    except FileNotFoundError:
        return {"card": name, "checks": {}, "breaks": [], "notes": []}


def save(name, ledger):
    os.makedirs(os.path.dirname(ledger_path(name)), exist_ok=True)
    tmp = ledger_path(name) + ".tmp"
    with open(tmp, "w", encoding="utf-8", newline="\n") as f:
        json.dump(ledger, f, indent=1)
    os.replace(tmp, ledger_path(name))


def now():
    return datetime.datetime.now().isoformat(timespec="seconds")


def stale(entry, current, deps):
    """The names of the inputs an entry was made on that have changed since."""
    return [d for d in deps if entry["inputs"].get(d) != current[d]]


def scenario_digest(name, raw=False):
    """The hash of what one scenario plays, by its name, or None when it is gone: its lines without the blank ones and
    the comments, so a citation corrected in a comment after the breaks were made leaves every break it caught clean
    (thirteen were replayed for one such fix). The comments that change how it is run - `# Browser`, `# Known bug` -
    count. `raw` is the hash of the whole file, which older ledgers hold."""
    path = os.path.join(ROOT, "scenarios", name + ".cantrip")
    if not os.path.exists(path):
        return None
    data = open(path, "rb").read()
    if raw:
        return digest([data])
    kept = []
    for line in data.decode("utf-8", "replace").splitlines():
        text = line.strip()
        if not text or (text.startswith("#") and not text.startswith(("# Browser", "# Known bug"))):
            continue
        kept.append(text)
    return digest([chr(10).join(kept).encode("utf-8")])


def file_digest(rel):
    """The hash of one file of the tree by its path from the top, or None when it is gone."""
    path = os.path.join(ROOT, rel)
    return digest([open(path, "rb").read()]) if os.path.exists(path) else None


def break_stale(entry, current):
    """What changed under a recorded break. A break a scenario caught stays caught while the card's files and that
    scenario are as they were: a scenario added or edited elsewhere cannot un-catch it, so it does not make the break
    DIRTY (a reviewer who adds one scenario no longer replays every break). A break that SURVIVED is stale as soon as
    any scenario changes - the new one may be what catches it - and so is an entry made before this was recorded."""
    if entry["inputs"].get("impl") != current["impl"]:
        return ["impl"]
    # A break made in a shared file (a mechanic the card leaves a decision to) is about that file as it was: once
    # the file changes, the text broken may be gone or mean something else, whatever the card's own files say.
    if entry.get("target") and file_digest(entry["file"]) != entry["target"]:
        return ["impl"]
    caught = entry.get("caught")
    if entry.get("result") == "caught" and caught:
        return [] if any(h in (scenario_digest(n), scenario_digest(n, raw=True)) for n, h in caught.items()) else ["scen"]
    return stale(entry, current, ("scen",))


WORDS = {"impl": "the card's file or JSON changed", "scen": "its scenarios changed", "engine": "the engine changed"}


def run_tool(command):
    done = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, encoding="utf-8", errors="replace",
                          env={**os.environ, "CANTRIP_VERIFY": "1"})
    return done.returncode, (done.stdout or "") + (done.stderr or "")


def play(name):
    """The card's own scenarios: (passes, fails, the failing names, the summary line), or None when it did not build."""
    code, out = run_tool(["cargo", "run", "--profile", "cards", "-q", "-p", "cantrip-script", "--bin", "corpus", "--",
                          "--card", name, "--brief"])
    summary = re.search(r"(\d+) pass, (\d+) fail[^\n]*", out)
    if not summary:
        return None, out
    red = sorted({r.rstrip(":") for r in re.findall(r"^\s*FAIL\s+(\S+)", out, re.M)})
    return (int(summary.group(1)), int(summary.group(2)), red, summary.group(0)), out


def play_few(name):
    """The card's own scenarios on a build of only the cards they play - card-mutate's fast build (its `mutate`
    profile and CANTRIP_CARDS_ONLY): a break rebuilds a handful of cards, not the whole card crate, so it is seconds
    where the full build is most of a minute. Falls back to the full build when the few-card build lacks a card."""
    import importlib.util
    spec = importlib.util.spec_from_file_location("card_mutate", os.path.join(HERE, "card-mutate.py"))
    mutate = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mutate)
    mutate.name_few_cards(name)
    verdict, out = mutate.run_scenarios(name, few=True)
    if verdict in ("cards missing", "no scenarios"):
        return play(name)
    summary = re.search(r"(\d+) pass, (\d+) fail[^\n]*", out)
    if verdict == "caught" and "(did-not-finish)" in out:  # the broken card loops: that is the break caught
        return (0, 1, ["(did-not-finish)"], f"the scenarios did not finish in {mutate.RUN_LIMIT} s: the card loops"), out
    if verdict == "no build" or not summary:
        return None, out
    red = sorted({r.rstrip(":") for r in re.findall(r"^\s*FAIL\s+(\S+)", out, re.M)})
    return (int(summary.group(1)), int(summary.group(2)), red, summary.group(0)), out


def has_code(name):
    """Whether the card's file has any function body: a file of declarations alone (a land of a cycle, a Signet) has no
    line for coverage to measure and nothing card-mutate can change, and each costs minutes to find that out."""
    return any(re.search(r"^\s*(?:pub\s+)?fn\s", open(f, encoding="utf-8").read(), re.M)
               for f in impl_files(name) if f.endswith(".rs"))


def run_check(name, check):
    if check in ("coverage", "mutate") and not has_code(name):
        return True, ("not run: the card's file is declarations alone - no line to measure and nothing to mutate; "
                      "every decision it makes is a break made with `break`")
    if check == "scenarios":
        result, out = play(name)
        if result is None:
            return False, "did not build:\n" + out[-1500:]
        passed, failed, red, line = result
        if failed:  # the runner's own report of why, so nobody runs the scenarios a second time to read it
            print(out[-6000:], flush=True)
        return failed == 0 and passed > 0, line + ("".join(f"\n  FAIL {r}" for r in red))
    if check == "lint":
        code, out = run_tool([sys.executable, os.path.join(HERE, "card-lint.py"), name])
        return code == 0, out.strip()[-1500:]
    if check == "dupes":
        code, out = run_tool([sys.executable, os.path.join(HERE, "card-dupes.py"), name])
        return code == 0, out.strip()[-1500:]
    if check == "citations":
        files = [f for f in impl_files(name) if f.endswith(".rs")] + scenario_files(name)
        code, out = run_tool([sys.executable, os.path.join(HERE, "cr.py"), "check", *files])
        return code == 0, out.strip()[-1500:] or "every cited rule exists"
    if check == "coverage":
        code, out = run_tool([sys.executable, os.path.join(HERE, "card-coverage.py"), name])
        return code == 0, "\n".join(out.strip().splitlines()[-4:])
    if check == "mutate":
        code, out = run_tool([sys.executable, os.path.join(HERE, "card-mutate.py"), name])
        tally = re.search(r"(\d+) caught, (\d+) survived[^\n]*", out)
        survivors = "\n".join(l for l in out.splitlines() if l.startswith("SURVIVED") or l.startswith("    "))
        if not tally:
            return code == 0, "\n".join(out.strip().splitlines()[-3:])
        # Each mutant it made is listed, so nobody makes the same break again by hand.
        made = "\n".join(l for l in out.splitlines() if re.match(r"\[\d+/\d+\] ", l))
        return int(tally.group(2)) == 0, "\n".join(x for x in (tally.group(0), made, survivors) if x)
    raise SystemExit(f"no check named {check}: {', '.join(ORDER)}")


SETTLE_DEPS = ("impl", "scen")


def survivors(summary):
    """The survivors of a recorded card-mutate run, from its summary: each `SURVIVED file:line: what` with its `was:` and
    `now:` lines. The whole text is the survivor's identity: the same mutation of the same line of the same text."""
    found = []
    for line in (summary or "").splitlines():
        if line.startswith("SURVIVED "):
            found.append([line[len("SURVIVED "):].strip()])
        elif found and line.startswith("    "):
            found[-1].append(line.strip())
    return ["\n".join(s) for s in found]


def unsettled(ledger, entry, current):
    """The survivors of a recorded mutate run that no reviewer has settled on these files, or None when the summary
    does not list as many survivors as its tally counts (nothing is then taken as settled)."""
    found = survivors(entry["summary"])
    tally = re.search(r"\d+ caught, (\d+) survived", entry["summary"] or "")
    if not tally or int(tally.group(1)) != len(found):
        return None
    return [m for m in found if not any(s["mutant"] == m and s["by"] == "reviewer" and not stale(s, current, SETTLE_DEPS)
                                        for s in ledger.get("settled", []))]


def passed(ledger, check, entry, current):
    """Whether a check's result is a pass: the tool said so, or it is a mutate run every survivor of which is settled."""
    return entry["ok"] or (check == "mutate" and unsettled(ledger, entry, current) == [])


def one_line(mutant):
    return mutant.replace("\n", " | ")


def cmd_run(args):
    checks = ORDER if args.checks == ["all"] else args.checks
    ledger, failed = load(args.card), False
    for check in checks:
        if check not in DEPS:
            raise SystemExit(f"no check named {check}: {', '.join(ORDER)}")
        current = inputs(args.card)
        entry = ledger["checks"].get(check)
        if entry and passed(ledger, check, entry, current) and not stale(entry, current, DEPS[check]) and not args.again:
            print(f"{check}: CLEAN since {entry['at']} - not run again ({entry['summary'].splitlines()[0]})", flush=True)
            continue
        ok, summary = run_check(args.card, check)
        # Hashed before the run: an edit made while it ran leaves the entry DIRTY, as it should be.
        ledger["checks"][check] = entry = {"ok": ok, "summary": summary, "at": now(), "inputs": current}
        save(args.card, ledger)
        settled = not ok and passed(ledger, check, entry, current)
        failed |= not (ok or settled)
        verdict = "ok" if ok else f"ok - every survivor settled" if settled else "NOT OK"
        print(f"{check}: {verdict}\n" + "\n".join("  " + l for l in summary.splitlines()), flush=True)
    return 1 if failed else 0


def cmd_break(args):
    path = os.path.normpath(os.path.join(os.getcwd(), args.file))
    if os.path.commonpath([path, ROOT]) != ROOT:
        raise SystemExit(f"{path} is not in {ROOT}")
    original = open(path, "rb").read()
    text = original.decode("utf-8")
    for which in ("old", "new"):  # text with quotes in it comes from a file: a shell mangles it on the command line
        from_file = getattr(args, which + "_file")
        if from_file:
            setattr(args, which, open(from_file, encoding="utf-8").read().rstrip("\r\n"))
        if getattr(args, which) is None:
            raise SystemExit(f"give --{which} or --{which}-file")
    if text.count(args.old) != 1:
        raise SystemExit(f"--old must be in {args.file} exactly once; it is there {text.count(args.old)} times")
    return make_break(args.card, path, args.old, args.new, args.what)


def cmd_breaks(args):
    """Several breaks in one call, from a JSON file: a list of {"in": file, "old": text, "new": text, "what": text}
    (`in` relative to the repository's top). Each is one build and one run, a quarter of a minute; made one call
    apiece they cost an agent a turn each. Those already recorded as made on these files are passed over, so the
    same file can be run again. The call makes them all: on a busy machine one break alone can pass the three minutes
    at which the harness moves a command to the background, so the batch does not try to stay under it - it holds a
    marker from first break to last, and `wait "Card" breaks` waits on that, in the foreground, until it is done."""
    todo = json.load(open(args.file, encoding="utf-8"))
    marker = ledger_path(args.card) + ".breaking"
    os.makedirs(os.path.dirname(marker), exist_ok=True)
    try:
        return breaks_of(args, todo, marker)
    finally:
        if os.path.exists(marker):
            os.remove(marker)


def breaks_of(args, todo, marker):
    started, worst, left = time.time(), 0, 0
    for i, b in enumerate(todo, 1):
        open(marker, "w").close()  # held between breaks too, and its time renewed: `wait` reads a stale one as dead
        for key in ("in", "old", "new", "what"):
            if not isinstance(b.get(key), str):
                raise SystemExit(f"break {i} has no \"{key}\": each is {{\"in\", \"old\", \"new\", \"what\"}}")
        path = os.path.normpath(os.path.join(ROOT, b["in"]))
        if os.path.commonpath([path, ROOT]) != ROOT or not os.path.exists(path):
            raise SystemExit(f"break {i}: no file {b['in']} in {ROOT}")
        rel = os.path.relpath(path, ROOT).replace("\\", "/")
        ledger, current = load(args.card), inputs(args.card)
        if any((x["file"], x["old"], x["new"]) == (rel, b["old"], b["new"]) and not break_stale(x, current)
               for x in ledger["breaks"]):
            continue
        if args.seconds and time.time() - started > args.seconds:
            left += 1
            continue
        count = open(path, encoding="utf-8").read().count(b["old"])
        if count != 1:
            print(f"NOT MADE: {b['what']} - \"old\" must be in {rel} exactly once; it is there {count} times",
                  flush=True)
            worst = max(worst, 1)
            continue
        worst = max(worst, make_break(args.card, path, b["old"], b["new"], b["what"], batch=True))
    print(f"{left} more to make: run the same command again" if left else "every break in the file is made", flush=True)
    return 3 if left else worst


def make_break(card, path, old, new, what, batch=False):
    """Makes one break, runs the card's scenarios on it, records the outcome and restores the file."""
    original = open(path, "rb").read()
    text = original.decode("utf-8")
    recorded = (old, new)  # the ledger keeps the text as given, so a checkout with other line endings makes it again
    # A working copy checked out with CRLF (core.autocrlf) holds "\r\n" where the break's text, read and written
    # through text mode, holds "\n": a multi-line break would then change nothing and be recorded as SURVIVED.
    if "\r\n" in text and "\r\n" not in old:
        old, new = old.replace("\n", "\r\n"), new.replace("\n", "\r\n")
    if text.count(old) != 1:
        print(f"NOT MADE: {what} - its text must be in {os.path.relpath(path, ROOT)} exactly once; it is there "
              f"{text.count(old)} times (not recorded)", flush=True)
        return 1
    before = inputs(card)
    marker = ledger_path(card) + ".breaking"  # what `wait "Card" break` watches
    os.makedirs(os.path.dirname(marker), exist_ok=True)
    try:
        open(marker, "w").close()
        with open(path, "wb") as f:
            f.write(text.replace(old, new).encode("utf-8"))
        result, out = play_few(card)
    finally:
        with open(path, "wb") as f:
            f.write(original)
        if not batch and os.path.exists(marker):
            os.remove(marker)
    if result is None:
        print("the break did not build - not recorded (a break has to be a card that compiles and is wrong):\n"
              + out[-1500:], flush=True)
        return 1
    passed, failed, red, line = result
    verdict = "caught" if failed else "SURVIVED"
    entry = {"what": what, "file": os.path.relpath(path, ROOT).replace("\\", "/"), "old": recorded[0],
             "new": recorded[1], "result": verdict, "red": red, "line": line, "at": now(), "inputs": before,
             "caught": {n: h for n in red for h in [scenario_digest(n)] if h},
             "target": digest([original])}
    ledger = load(card)
    ledger["breaks"] = [b for b in ledger["breaks"] if (b["file"], b["old"], b["new"]) !=
                        (entry["file"], entry["old"], entry["new"])] + [entry]
    save(card, ledger)
    # Each failing scenario with the runner's reason (the line that did not hold), so the break need not be made
    # again by hand to see where it was caught.
    why = [l.strip()[:300] for l in out.splitlines() if re.match(r"\s*FAIL\s+\S", l)]
    print(f"{verdict}: {what}\n  the broken card built; {line}" + "".join(f"\n  {w}" for w in why), flush=True)
    return 0 if failed else 2


def cmd_rebreak(args):
    """Makes every DIRTY break again, as recorded, after an edit to the card or its scenarios. A break whose text is no
    longer in its file exactly once cannot be made as recorded: it is dropped from the ledger and named, for its
    author to make afresh on the code as it is now (or to leave out, if the decision it broke is gone)."""
    ledger, current, worst = load(args.card), inputs(args.card), 0
    dirty = [b for b in ledger["breaks"] if break_stale(b, current)]
    if not dirty:
        print("no break is DIRTY")
        return 0
    marker = ledger_path(args.card) + ".breaking"  # held throughout, as `breaks` holds it: `wait "Card" breaks`
    try:
        return rebreak_of(args, dirty, marker)
    finally:
        if os.path.exists(marker):
            os.remove(marker)


def rebreak_of(args, dirty, marker):
    worst = 0
    for b in dirty[: args.max] if args.max else dirty:
        open(marker, "w").close()
        path = os.path.join(ROOT, b["file"])
        if not os.path.exists(path) or open(path, encoding="utf-8").read().count(b["old"]) != 1:
            ledger = load(args.card)
            ledger["breaks"] = [x for x in ledger["breaks"] if x is not b and
                                (x["file"], x["old"], x["new"]) != (b["file"], b["old"], b["new"])]
            save(args.card, ledger)
            print(f"DROPPED: {b['what']} - {b['old']!r} is no longer in {b['file']} exactly once; make it afresh if "
                  "the code still decides this", flush=True)
            continue
        worst = max(worst, make_break(args.card, path, b["old"], b["new"], b["what"], batch=True))
    left = len(dirty) - (args.max or len(dirty))
    if left > 0:
        print(f"{left} more DIRTY: run it again")
    return worst


def cmd_note(args):
    ledger, current = load(args.card), inputs(args.card)
    if args.replace is not None:  # `note "Card" --replace "text"` and `note "Card" "text" --replace` both
        args.text = args.text or args.replace
        # A note is about the files it was written on; once they change it is read again and either still holds
        # (written afresh here) or does not (left out). The ledger is never edited by hand to be rid of one.
        gone = [n for n in ledger["notes"] if stale(n, current, ("impl", "scen"))]
        ledger["notes"] = [n for n in ledger["notes"] if n not in gone]
        for n in gone:
            print(f"dropped (written before an edit): {n['text']}")
    if args.text:
        ledger["notes"].append({"text": args.text, "at": now(), "inputs": current})
        print("noted")
    save(args.card, ledger)
    return 0


def cmd_settle(args):
    """Settles one survivor of the recorded mutate run as a change that means the same as the code, with the reason.
    The words name exactly one survivor (its file:line, what was changed, or the text before or after). Settled again,
    a survivor keeps the newest settlement; settlements made on files since changed are void and go."""
    if args.why_file:  # text with quotes comes from a file, as `break`'s does
        args.why = open(args.why_file, encoding="utf-8").read().strip()
    if not args.why:
        raise SystemExit("give --why or --why-file: why the mutant means the same as the code")
    ledger, current = load(args.card), inputs(args.card)
    entry = ledger["checks"].get("mutate")
    if not entry or stale(entry, current, DEPS["mutate"]):
        print(f"no mutate run is recorded on these files: `run \"{args.card}\" mutate` first")
        return 2
    listed = survivors(entry["summary"])
    found = [m for m in listed if args.mutant.lower() in m.lower()]
    if len(found) != 1:
        print(f"{len(found)} survivors of the recorded mutate run match {args.mutant!r}; name exactly one:")
        for m in found or listed:
            print(f"  {one_line(m)}")
        return 2
    kept = []
    for s in ledger.get("settled", []):
        if stale(s, current, SETTLE_DEPS):
            print(f"dropped (made before an edit): {one_line(s['mutant'])}")
        elif s["mutant"] != found[0]:
            kept.append(s)
    ledger["settled"] = kept + [{"mutant": found[0], "why": args.why, "by": args.by, "at": now(), "inputs": current}]
    save(args.card, ledger)
    left = unsettled(ledger, entry, current)
    print(f"{'settled' if args.by == 'reviewer' else 'proposed'} by {args.by}: {one_line(found[0])}"
          + (f"\n{len(left)} survivor(s) not settled" if left else "\nevery survivor settled: mutate is CLEAN"
             if left == [] else ""))
    return 0


def cmd_drop(args):
    """Takes one entry out of the ledger and says why: a break of code the card no longer calls (it can neither be
    replayed nor caught), or a note that was wrong though nothing it was written on has changed. The reason is kept,
    so a reviewer sees what went and why."""
    ledger = load(args.card)
    kind, text = ("breaks", args.what) if args.what else ("notes", args.note)
    if not text:
        print("name what to drop: --break \"<words of its description>\" or --note \"<words of the note>\"")
        return 2
    key = "what" if kind == "breaks" else "text"
    found = [e for e in ledger.get(kind, []) if text.lower() in e.get(key, "").lower()]
    if len(found) != 1:
        print(f"{len(found)} {kind} match {text!r}; name exactly one:")
        for e in found:
            print(f"  {e.get(key, '')}")
        return 2
    ledger[kind] = [e for e in ledger[kind] if e is not found[0]]
    ledger.setdefault("dropped", []).append({"kind": kind, key: found[0].get(key, ""), "why": args.why, "at": now()})
    save(args.card, ledger)
    print(f"dropped: {found[0].get(key, '')}")
    return 0


def cmd_status(args):
    ledger, current = load(args.card), inputs(args.card)
    print(f"{args.card}: {len(impl_files(args.card))} implementation file(s), {len(scenario_files(args.card))} scenario(s)")
    for check in ORDER:
        entry = ledger["checks"].get(check)
        if not entry:
            print(f"  MISSING  {check}")
            continue
        changed = stale(entry, current, DEPS[check])
        state = "DIRTY  " if changed else ("CLEAN  " if passed(ledger, check, entry, current) else "NOT OK ")
        why = f" - {'; '.join(WORDS[c] for c in changed)} since {entry['at']}" if changed else f" ({entry['at']})"
        if check == "mutate" and not entry["ok"] and not changed:
            left = unsettled(ledger, entry, current)
            count = len(survivors(entry["summary"]))
            why += (" - the survivors are not all listed: run it again" if left is None else
                    f" - {count - len(left)} of {count} survivor(s) settled")
        print(f"  {state}  {check}: {entry['summary'].splitlines()[0] if entry['summary'] else ''}{why}")
        if check == "mutate":
            listed = survivors(entry["summary"])
            for s in ledger.get("settled", []):
                gone = stale(s, current, SETTLE_DEPS)
                how = (f"DIRTY - {'; '.join(WORDS[c] for c in gone)}" if gone else
                       "not a survivor of the recorded run" if s["mutant"] not in listed else
                       "settled by reviewer" if s["by"] == "reviewer" else f"proposed by {s['by']}, not settled")
                print(f"      {how}: {one_line(s['mutant'])} - {s['why']}")
            for m in (unsettled(ledger, entry, current) or []) if not changed else []:
                print(f"      SURVIVED, not settled: {one_line(m)}")
    print(f"  breaks made: {len(ledger['breaks'])}")
    for b in ledger["breaks"]:
        changed = break_stale(b, current)
        state = "DIRTY  " if changed else ("CLEAN  " if b["result"] == "caught" else "SURVIVED")
        red = f" -> {', '.join(b['red'][:3])}" if b["red"] else ""
        why = f" - {'; '.join(WORDS[c] for c in changed)}" if changed else ""
        print(f"    {state}  {b['what']}  [{b['file']}: {b['old']!r} -> {b['new']!r}]{red}{why}")
    for n in ledger["notes"]:
        changed = stale(n, current, ("impl", "scen"))
        print(f"  note{' (DIRTY)' if changed else ''}: {n['text']}")
    for d in ledger.get("dropped", []):
        print(f"  dropped {d['kind'][:-1]}: {d.get('what') or d.get('text')} - {d['why']}")
    return 0


def cmd_wait(args):
    """Waits, in the foreground, for a `run` the harness moved to the background (it moves any command at three
    minutes): returns as soon as every named check has a result made on the files as they are, or after `--max`
    seconds with exit 3 - call it again. Never end a turn to wait: ending the turn gives the worktree up."""
    checks = ORDER if args.checks in ([], ["all"]) else args.checks
    breaking = any(c in ("break", "breaks", "rebreak") for c in checks)  # a break under way, not a check's result
    checks = [c for c in checks if c not in ("break", "breaks", "rebreak")]
    for c in checks:
        if c not in DEPS:
            raise SystemExit(f"no check named {c}: {', '.join(ORDER)}, or `break` for a break under way")
    marker = ledger_path(args.card) + ".breaking"
    deadline = time.time() + args.max
    while True:
        if breaking and os.path.exists(marker) and time.time() - os.path.getmtime(marker) < 1800:
            if time.time() >= deadline:
                made = sum(1 for b in load(args.card)["breaks"] if not break_stale(b, inputs(args.card)))
                print(f"breaks are still being made after {args.max} s ({made} made so far on these files) - run "
                      "`wait` again", flush=True)
                return 3
            time.sleep(3)
            continue
        ledger, current = load(args.card), inputs(args.card)
        pending = [c for c in checks if c not in ledger["checks"] or stale(ledger["checks"][c], current, DEPS[c])]
        if not pending:
            return cmd_status(args)
        if time.time() >= deadline:
            print(f"still running after {args.max} s: {', '.join(pending)} - run `wait` again", flush=True)
            return 3
        time.sleep(5)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="command", required=True)
    p = sub.add_parser("status", help="what is clean, dirty and missing")
    p.add_argument("card")
    p = sub.add_parser("run", help="run checks that are missing or dirty, and record them")
    p.add_argument("card")
    p.add_argument("checks", nargs="+", help=f"{', '.join(ORDER)}, or all")
    p.add_argument("--again", action="store_true", help="run a clean check again anyway")
    p = sub.add_parser("break", help="make one wrong card, run its scenarios, record what went red, restore the file")
    p.add_argument("card")
    p.add_argument("--in", dest="file", required=True, help="the file to break (the card's file or its content JSON)")
    p.add_argument("--old", help="text that is in the file exactly once")
    p.add_argument("--new", help="what to put in its place")
    p.add_argument("--old-file", help="a file holding the --old text (text with quotes, which a shell mangles)")
    p.add_argument("--new-file", help="a file holding the --new text")
    p.add_argument("--what", required=True, help="the decision this breaks, e.g. \"target widened to any permanent\"")
    p = sub.add_parser("rebreak", help="make every DIRTY break again as recorded; drop those that no longer apply")
    p.add_argument("card")
    p.add_argument("--max", type=int, default=0, help="how many to make in this call (default: all of them; when "
                   "the call is moved to the background, `wait \"Card\" breaks` follows it)")
    p = sub.add_parser("breaks", help="make several breaks in one call, from a JSON file")
    p.add_argument("card")
    p.add_argument("file", help='a JSON list of {"in": file, "old": text, "new": text, "what": text}')
    p.add_argument("--seconds", type=int, default=0, help="start no new break after this long (default: make them all)")
    p = sub.add_parser("wait", help="wait in the foreground for a run that was moved to the background")
    p.add_argument("card")
    p.add_argument("checks", nargs="*", help="the checks the run was asked for (default: all)")
    p.add_argument("--max", type=int, default=120, help="seconds to wait in this call (well under the three minutes: "
                   "starting up and reading the ledger take a quarter of a minute on a busy machine)")
    p = sub.add_parser("note", help="record something checked by reading")
    p.add_argument("card")
    p.add_argument("text", nargs="?", default="")
    p.add_argument("--replace", nargs="?", const="", default=None, metavar="TEXT",
                   help="drop the DIRTY notes (written before an edit); the text, if given, is what still holds of them")
    p = sub.add_parser("drop", help="take one break or note out of the ledger, with the reason")
    p.add_argument("card")
    p.add_argument("--break", dest="what", default="", metavar="WORDS", help="words of the break's description")
    p.add_argument("--note", default="", metavar="WORDS", help="words of the note")
    p.add_argument("--why", required=True, help="why it no longer belongs (kept in the ledger)")
    p = sub.add_parser("settle", help="settle one survivor of the recorded mutate run as meaning the same, with why")
    p.add_argument("card")
    p.add_argument("--mutant", required=True, metavar="WORDS",
                   help="words of exactly one SURVIVED line or its was:/now: lines, e.g. \"lethal_scheme.rs:42:\"")
    p.add_argument("--why", help="why nothing can observe the change (kept in the ledger)")
    p.add_argument("--why-file", help="a file holding the --why text (text with quotes, which a shell mangles)")
    p.add_argument("--by", required=True, choices=["reviewer", "author"],
                   help="the reviewer settles, after reading; an author's is a proposal, shown and not counted")
    args = parser.parse_args(argv)
    return {"status": cmd_status, "run": cmd_run, "break": cmd_break, "breaks": cmd_breaks, "rebreak": cmd_rebreak,
            "wait": cmd_wait,
            "note": cmd_note, "drop": cmd_drop, "settle": cmd_settle}[args.command](args)


if __name__ == "__main__":
    sys.exit(main())
