#!/usr/bin/env python3
"""Run Manabrew's paired-seat decision fixtures against cantrip-manabrew."""

import argparse
import json
import subprocess
import sys
from pathlib import Path


def decks(setup, spread):
    """Deal the specified card pool in order, interleaving runs for advanced setups."""
    counts = []
    for entry in setup:
        name, sep, count = entry.rpartition(" x")
        counts.append((name if sep else entry, int(count) if sep else 1))
    if spread:
        return [name for copy in range(max(count for _, count in counts))
                for name, count in counts if copy < count]
    return [name for name, count in counts for _ in range(count)]


def run(args):
    profile = args.manabrew / "protocol-compliance"
    sys.path[:0] = [str(profile), str(profile / "probes")]
    from check import check
    from forge import Capture, SEATS, drive, player_id
    from forge_choices import drive_choices

    class CantripCapture(Capture):
        def receive(self):
            line = self.server.stdout.readline()
            if not line:
                raise RuntimeError("Cantrip closed its recipient stream")
            frame = json.loads(line)
            seat, message = SEATS[frame["seat"]], frame["message"]
            self.wire[seat].append(message)
            if message["kind"] == "state":
                self.views[seat] = message["state"]["gameView"]
            elif message["kind"] == "prompt":
                self.prompt = message["prompt"]
            return seat, message

        def observe(self, seat):
            observation = super().observe(seat)
            decision = observation["decision"] or {}
            if decision.get("kind") == "boolean" and "damage" in decision:
                decision["effect"] = self.prompt["sourceCard"]["identity"]["name"]
            return observation

        def checkpoint(self, name, expect_prompt=True):
            if name == "targetOffer":
                prompt = self.prompt
                self.answer({"type": "boardTargets", "chosen": [{"kind": "player", "id": "player-999"}]})
                seat, error = self.receive()
                assert seat == "A" and error["kind"] == "error", error
                assert error["error"]["code"] == "invalidShape" and error["error"]["promptId"] == prompt["promptId"]
                self.send("B", {"kind": "reconnect"})
                seat, state = self.receive()
                assert seat == "B" and state["kind"] == "state", state
                self.send("A", {"kind": "reconnect"})
                seat, state = self.receive()
                assert seat == "A" and state["kind"] == "state", state
                seat, replay = self.receive()
                assert seat == "A" and replay["prompt"] == prompt, replay
            if name == "conceded":
                # The stdio host issues both terminal views before it reads the
                # queued stale response. Capture its rejection in the same batch.
                seat, message = self.receive()
                assert seat == "B" and message["kind"] == "error", message
            super().checkpoint(name, expect_prompt)

    failed = False
    for filename in ("basic", "choices"):
        suite = json.loads((profile / "cases" / f"{filename}.json").read_text())
        cases = {}
        for case in suite["cases"]:
            name = case["id"]
            choices = case.get("choiceTest")
            setup = {"gameId": "decision-compliance", "seed": 0, "shuffle": False, "minimumDeckSize": 0, "chooser": 0,
                     "players": [{"name": seat, "deck": decks(case["setup"]["orderedDecks"][seat], choices)}
                                 for seat in SEATS]}
            with subprocess.Popen([str(args.binary.resolve())], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  text=True, bufsize=1) as process:
                capture = CantripCapture(process)
                process.stdin.write(json.dumps(setup) + "\n")
                process.stdin.flush()
                try:
                    if choices:
                        drive_choices(capture, case)
                    else:
                        drive(capture, name)
                except (RuntimeError, KeyError, StopIteration, AssertionError) as error:
                    print(f"{name}: {error}", file=sys.stderr)
                    failed = True
                finally:
                    process.stdin.close()
                    process.stdout.read()
                    failed |= process.wait() != 0
                cases[name] = capture.points
        result = {"format": 1, "surface": "manabrew", "profile": suite["profile"],
                  "seatIds": {seat: player_id(seat) for seat in SEATS}, "cases": cases}
        if args.capture_dir:
            args.capture_dir.mkdir(parents=True, exist_ok=True)
            (args.capture_dir / f"{filename}.json").write_text(json.dumps(result))
        for name, errors in check(suite, result).items():
            print(f"{'FAIL' if errors else 'PASS'} {name}")
            for error in errors:
                print(f"  {error}")
            failed |= bool(errors)
    return int(failed)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manabrew", type=Path, help="Manabrew checkout containing protocol-compliance")
    parser.add_argument("binary", type=Path, help="path to cantrip-manabrew")
    parser.add_argument("--capture-dir", type=Path, help="retain the two sets of recipient captures")
    sys.exit(run(parser.parse_args()))
