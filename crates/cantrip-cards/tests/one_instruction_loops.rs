//! A loop that changes the game with no event for each object - "each creature you control gets +1/+1", "those creatures
//! gain trample" - is one instruction of the card's text (CR 608.2c, 611.2c): the state triggers judge it once it is done,
//! never with some objects changed and others not (CR 603.8). The engine can't tell such a loop from a run of separate
//! instructions, so the card says it (`cantrip_api::instruction`, `Game::one_instruction`), or says that each pass ends one
//! (`Game::end_sentence`). Under `CANTRIP_VERIFY` the engine refuses a resolution that changes the game with no event twice
//! and says neither, but a scenario that runs such a loop over one object never makes the second change; this test finds
//! the loop itself, in every card file and every shared mechanic.

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The calls that change the game with no event: a continuous effect beginning (`add_effect`, `add_player_effect` and the
/// shared mechanics that make one), a copy effect, a change of control.
fn is_change(name: &str) -> bool {
    matches!(
        name,
        "add_effect" | "add_player_effect" | "become_copy" | "gain_control" | "set_copy" | "pump" | "haste_until_end_of_turn" | "trample_until_end_of_turn"
    ) || (name.starts_with("gain_") && name.ends_with("_until_end_of_turn"))
}

/// `source` with comments and the insides of string and character literals blanked, so braces and words in them are not
/// read as code. Offsets are kept.
fn code_only(source: &str) -> Vec<u8> {
    let s = source.as_bytes();
    let mut out = s.to_vec();
    let mut i = 0;
    while i < s.len() {
        if s[i..].starts_with(b"//") {
            while i < s.len() && s[i] != b'\n' {
                out[i] = b' ';
                i += 1;
            }
        } else if s[i..].starts_with(b"/*") {
            while i < s.len() && !s[i..].starts_with(b"*/") {
                if s[i] != b'\n' {
                    out[i] = b' ';
                }
                i += 1;
            }
            for k in i..(i + 2).min(s.len()) {
                out[k] = b' ';
            }
            i += 2;
        } else if s[i] == b'"' {
            out[i] = b' ';
            i += 1;
            while i < s.len() && s[i] != b'"' {
                let step = if s[i] == b'\\' { 2 } else { 1 };
                for k in i..(i + step).min(s.len()) {
                    if s[k] != b'\n' {
                        out[k] = b' ';
                    }
                }
                i += step;
            }
            if i < s.len() {
                out[i] = b' ';
            }
            i += 1;
        } else if s[i] == b'\'' {
            // A character literal ('x', '\n', '{'); a lifetime ('a) has no closing quote two or three bytes on.
            let end = if s.get(i + 1) == Some(&b'\\') { s[i + 2..].iter().position(|&c| c == b'\'').map(|p| i + 2 + p) } else if s.get(i + 2) == Some(&b'\'') { Some(i + 2) } else { None };
            match end {
                Some(end) => {
                    for k in i..=end {
                        out[k] = b' ';
                    }
                    i = end + 1;
                }
                None => i += 1,
            }
        } else {
            i += 1;
        }
    }
    out
}

/// The offset of the `}` that closes the `{` at `open`.
fn block_end(code: &[u8], open: usize) -> usize {
    let mut depth = 0usize;
    for (k, &c) in code.iter().enumerate().skip(open) {
        if c == b'{' {
            depth += 1;
        } else if c == b'}' {
            depth -= 1;
            if depth == 0 {
                return k;
            }
        }
    }
    code.len()
}

fn is_ident(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// Every word of `code` in `[from, to)` with where it starts.
fn words(code: &[u8], from: usize, to: usize) -> Vec<(usize, &str)> {
    let mut found = Vec::new();
    let mut i = from;
    while i < to {
        if is_ident(code[i]) && (i == 0 || !is_ident(code[i - 1])) {
            let start = i;
            while i < to && is_ident(code[i]) {
                i += 1;
            }
            found.push((start, std::str::from_utf8(&code[start..i]).unwrap_or("")));
        } else {
            i += 1;
        }
    }
    found
}

/// The word at `at` is called: an open parenthesis follows it.
fn called(code: &[u8], after: usize) -> bool {
    code[after..].iter().find(|c| !c.is_ascii_whitespace()) == Some(&b'(')
}

/// The `for` loops of `source` that make a change with no event and are neither inside an instruction the code says is one
/// nor end one each pass: their line numbers.
fn unsaid_loops(source: &str) -> Vec<usize> {
    let code = code_only(source);
    let all = words(&code, 0, code.len());
    // The spans said to be one instruction: the closure passed to `instruction`, `one_instruction` or `settle_once`.
    let grouped: Vec<(usize, usize)> = all
        .iter()
        .filter(|(at, w)| matches!(*w, "instruction" | "one_instruction" | "settle_once") && called(&code, at + w.len()))
        .filter_map(|(at, _)| code[*at..].iter().position(|&c| c == b'{').map(|p| (*at, block_end(&code, at + p))))
        .collect();
    let mut lines = Vec::new();
    for &(at, w) in &all {
        if w != "for" {
            continue;
        }
        // `for x in xs {`: the header runs to the first `{`, with no `;` in it (a `for<'a>` bound has none of this).
        let Some(open) = code[at..].iter().position(|&c| c == b'{' || c == b';').map(|p| at + p) else { continue };
        if code[open] != b'{' || !words(&code, at, open).iter().any(|(_, w)| *w == "in") {
            continue;
        }
        let end = block_end(&code, open);
        let body = words(&code, open, end);
        let changes = body.iter().any(|(b, w)| is_change(w) && called(&code, b + w.len()));
        let ends_each = body.iter().any(|(_, w)| *w == "end_sentence");
        let inside = grouped.iter().any(|&(from, to)| from <= at && end <= to);
        if changes && !ends_each && !inside {
            lines.push(source[..at].matches('\n').count() + 1);
        }
    }
    lines
}

/// The word `w` at `at` changes control of one permanent: a call of `gain_control` or of a shared mechanic named for it
/// (`gain_control_untap_haste`), or an `EffectKind::Control` effect - not `gain_control_of_all`, which changes its
/// permanents at once.
fn changes_control(code: &[u8], at: usize, w: &str) -> bool {
    ((w.starts_with("gain_control") && w != "gain_control_of_all") || w == "Control") && called(code, at + w.len())
}

/// The places in `source` that change control of one permanent after another with neither an instruction ending between
/// them nor settling held around them (`settle_once`): their line numbers. A `for` loop changing control each pass, or an
/// instruction (`instruction`, `one_instruction`) changing it more than once outside such a loop, is one action on a set
/// ("gain control of all ...", "of target creature and target artifact"), whose permanents change hands at once (CR 603.2c,
/// 603.10d): `Game::gain_control_of_all`, or `settle_once` around them where each goes to its own player.
fn unsettled_control_loops(source: &str) -> Vec<usize> {
    let code = code_only(source);
    let all = words(&code, 0, code.len());
    // The closure's block (`instruction(g, |g| { .. })`); a closure with no block ends at a `;` before any `{`.
    let block = |names: &[&str]| -> Vec<(usize, usize)> {
        all.iter()
            .filter(|(at, w)| names.contains(w) && called(&code, at + w.len()))
            .filter_map(|(at, _)| code[*at..].iter().position(|&c| c == b'{' || c == b';').map(|p| at + p))
            .filter(|&open| code[open] == b'{')
            .map(|open| (open, block_end(&code, open)))
            .collect()
    };
    let settled = block(&["settle_once"]);
    let settled_at = |from: usize, end: usize| settled.iter().any(|&(f, t)| f <= from && end <= t);
    let mut loops: Vec<(usize, usize)> = Vec::new();
    let mut lines = Vec::new();
    for &(at, w) in &all {
        if w != "for" {
            continue;
        }
        let Some(open) = code[at..].iter().position(|&c| c == b'{' || c == b';').map(|p| at + p) else { continue };
        if code[open] != b'{' || !words(&code, at, open).iter().any(|(_, w)| *w == "in") {
            continue;
        }
        let end = block_end(&code, open);
        loops.push((at, end));
        let body = words(&code, open, end);
        let control = body.iter().any(|&(b, w)| changes_control(&code, b, w));
        let ends_each = body.iter().any(|(_, w)| *w == "end_sentence");
        if control && !ends_each && !settled_at(at, end) {
            lines.push(source[..at].matches('\n').count() + 1);
        }
    }
    for (at, end) in block(&["instruction", "one_instruction"]) {
        let body = words(&code, at, end);
        let changes = body
            .iter()
            .filter(|&&(b, w)| changes_control(&code, b, w) && !settled_at(b, b) && !loops.iter().any(|&(f, t)| f <= b && b <= t))
            .count();
        let ends = body.iter().any(|(_, w)| *w == "end_sentence");
        if changes > 1 && !ends && !settled_at(at, end) {
            lines.push(source[..at].matches('\n').count() + 1);
        }
    }
    lines
}

fn rust_files(dir: &Path, into: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())).flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, into);
        } else if path.extension().is_some_and(|e| e == "rs") {
            into.push(path);
        }
    }
}

#[test]
fn every_loop_of_changes_with_no_event_says_whether_it_is_one_instruction() {
    let mut files = Vec::new();
    rust_files(&root().join("cantrip-cards/src/cards"), &mut files);
    rust_files(&root().join("cantrip-mechanics/src"), &mut files);
    assert!(files.len() > 100, "the card files were not found");
    let mut unsaid = Vec::new();
    for file in &files {
        let source = fs::read_to_string(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        for line in unsaid_loops(&source) {
            unsaid.push(format!("{}:{line}", file.display()));
        }
    }
    assert!(
        unsaid.is_empty(),
        "these loops change the game with no event for each object, and say neither that they are one instruction \
         (`cantrip_api::instruction`) nor that each pass ends one (`Game::end_sentence`; CR 603.8, 608.2c, 611.2c):\n{}",
        unsaid.join("\n")
    );
}

#[test]
fn every_loop_that_changes_control_of_several_permanents_changes_it_at_once() {
    let mut files = Vec::new();
    rust_files(&root().join("cantrip-cards/src/cards"), &mut files);
    rust_files(&root().join("cantrip-mechanics/src"), &mut files);
    let mut unsettled = Vec::new();
    for file in &files {
        let source = fs::read_to_string(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        for line in unsettled_control_loops(&source) {
            unsettled.push(format!("{}:{line}", file.display()));
        }
    }
    assert!(
        unsettled.is_empty(),
        "these loops and instructions change control of one permanent after another; one action on several permanents changes their \
         control at once (`Game::gain_control_of_all`, or `settle_once` around the loop; CR 603.2c, 603.10d):\n{}",
        unsettled.join("\n")
    );
}

#[test]
fn the_control_check_finds_a_loop_and_passes_one_settled_at_once() {
    let one_by_one = "fn f(g: &mut dyn Game) {\n    instruction(g, |g| {\n        for id in ids {\n            g.gain_control(s, id, p, d);\n        }\n    });\n}\n";
    assert_eq!(unsettled_control_loops(one_by_one), vec![3]);
    let effects = "fn f(g: &mut dyn Game) {\n    instruction(g, |g| {\n        for id in ids {\n            g.add_effect(s, id, EffectKind::Control(p), d);\n        }\n    });\n}\n";
    assert_eq!(unsettled_control_loops(effects), vec![3]);
    let settled = "fn f(g: &mut dyn Game) {\n    g.settle_once(&mut |g| {\n        for (id, p) in gains {\n            g.gain_control(s, id, p, d);\n        }\n    });\n}\n";
    assert!(unsettled_control_loops(settled).is_empty());
    let each = "fn f(g: &mut dyn Game) {\n    for id in ids {\n        g.gain_control(s, id, p, d);\n        g.end_sentence();\n    }\n}\n";
    assert!(unsettled_control_loops(each).is_empty());
    let helper = "fn f(g: &mut dyn Game) {\n    instruction(g, |g| {\n        for id in ids {\n            effects::gain_control_untap_haste(g, id);\n        }\n    });\n}\n";
    assert_eq!(unsettled_control_loops(helper), vec![3]);
    let two = "fn f(g: &mut dyn Game) {\n    instruction(g, |g| {\n        g.gain_control(s, a, p, d);\n        g.gain_control(s, b, p, d);\n    });\n}\n";
    assert_eq!(unsettled_control_loops(two), vec![2]);
    let one_and_more = "fn f(g: &mut dyn Game) {\n    instruction(g, |g| {\n        g.gain_control(s, a, p, d);\n        g.add_counters(a, k, 1);\n    });\n}\n";
    assert!(unsettled_control_loops(one_and_more).is_empty());
    let all = "fn f(g: &mut dyn Game) {\n    g.gain_control_of_all(s, &[a, b], p, d);\n}\n";
    assert!(unsettled_control_loops(all).is_empty());
    let held = "fn f(g: &mut dyn Game) {\n    instruction(g, |g| {\n        g.settle_once(&mut |g| {\n            g.gain_control(s, a, p, d);\n            g.gain_control(s, b, q, d);\n        });\n    });\n}\n";
    assert!(unsettled_control_loops(held).is_empty());
}

#[test]
fn the_check_finds_a_loop_and_passes_one_said_to_be_one_instruction() {
    let unsaid = "fn f(g: &mut dyn Game) {\n    for id in ids {\n        g.add_effect(a, id, k, d);\n    }\n}\n";
    assert_eq!(unsaid_loops(unsaid), vec![2]);
    let said = "fn f(g: &mut dyn Game) {\n    instruction(g, |g| {\n        for id in ids {\n            pump(g, a, id, 1, 1);\n        }\n    });\n}\n";
    assert!(unsaid_loops(said).is_empty());
    let each = "fn f(g: &mut dyn Game) {\n    for id in ids {\n        pump(g, a, id, 1, 1);\n        g.end_sentence();\n    }\n}\n";
    assert!(unsaid_loops(each).is_empty());
    let quiet = "fn f(g: &mut dyn Game) {\n    for id in ids {\n        g.draw(id, 1); // add_effect(\n    }\n}\n";
    assert!(unsaid_loops(quiet).is_empty());
}
