# Manabrew decision profile

`cantrip-manabrew` exposes a single two-player Cantrip game using Manabrew's
[paired-seat decision profile](https://github.com/witchesofthehill/manabrew/pull/1319).
It uses the same host that plays Cantrip's normal games. The adapter sits at the
agent transport boundary, before relay framing and state compression. It is a
stdio process for a trusted caller that controls the deal and authenticates
each seat.

Build it with `cargo build -p cantrip-host --bin cantrip-manabrew`. Send a single
setup line to stdin, then one JSON object per line.

```json
{"gameId":"match-1","seed":42,"minimumDeckSize":0,"players":[{"name":"A","deck":["Mountain","Lightning Bolt","Mountain","Mountain","Mountain","Mountain","Mountain","Mountain"]},{"name":"B","deck":["Forest","Forest","Forest","Forest","Forest","Forest","Forest","Forest"]}]}
```

Each deck lists every card by name. The default is to shuffle and require 60
cards. A deterministic harness can set `shuffle` to false and choose a
`minimumDeckSize`. Set `chooser` to a zero-based seat to override who chooses
the starting player. The server emits an initial pair of state messages followed
by the opening prompt. Each stdout line wraps a Manabrew message in
`{"seat":0,"message":...}`. Route each line only to its named seat. Use the same
zero-based routing wrapper to submit a response or a concession. Send
`{"seat":0,"message":{"kind":"reconnect"}}` to request the current view and
the same outstanding prompt for that seat.

The adapter currently covers the decisions used by the profile fixtures.
Cantrip remains the authority on legal answers. The adapter buffers additional
private target and reorder prompts when one native answer represents both
choices. Public IDs come from the host's public handle map. Private handles and
drafts stay in their seat's stream. A rejected response keeps the current
prompt open. Each accepted transition issues a fresh prompt ID, including
transitions that have yet to submit anything to the rules engine.

## Compliance

With the Manabrew source at the profile revision
`f2c6708b3252557d4e940ad798c1d777eeb97d7b`, run:

```sh
cargo build -p cantrip-host --bin cantrip-manabrew
python3 tools/manabrew-compliance.py /path/to/manabrew target/debug/cantrip-manabrew
```

The runner uses Manabrew's scenario drivers and checker with deterministic
Cantrip deals. Use `--capture-dir` to retain the actual two-seat wire batches.
