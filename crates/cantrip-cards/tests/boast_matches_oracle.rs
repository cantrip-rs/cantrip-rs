//! Boast (CR 702.142a) and power-up (CR 702.193a) are classes of abilities a card can name (CR 702.142b: "Creatures you
//! control can boast twice during each of your turns rather than once", Birgi, God of Storytelling; "Each power-up ability
//! of permanents you control can be activated an additional time", Wonder Man, Hollywood Hero), through an
//! `ActivationAllowance`. Which abilities those are is `ActivatedDef::boast` and `ActivatedDef::power_up`, set by the
//! keywords' shared mechanics (`boast::ability`, `power_up::ability`); a card that wrote one by hand would forget it, and an
//! allowance would miss it. So each flag is held here to the Oracle text, both ways: each line that is the keyword is an
//! ability with the flag, and each ability with the flag is such a line.

use cantrip_api::*;

/// Whether `line` is the keyword `keyword` itself, the words before its cost: not a line that only speaks of it.
fn is_keyword_line(line: &str, keyword: &str) -> bool {
    line.split(['{', '\u{2014}', '(']).next().unwrap_or_default().trim().to_lowercase() == keyword
}

/// Each keyword with the flag its abilities carry.
const KEYWORDS: [(&str, fn(&ActivatedDef) -> bool); 2] = [("boast", |a| a.boast), ("power-up", |a| a.power_up)];

#[test]
fn boast_and_power_up_abilities_are_declared_exactly_where_the_oracle_text_says_them() {
    let table = CardTable::new(cantrip_cards::all());
    let mut wrong = Vec::new();
    for (keyword, flag) in KEYWORDS {
        let mut said = 0;
        for card in table.cards.iter() {
            let lines = card.text.lines().filter(|l| is_keyword_line(l, keyword)).count();
            said += lines;
            let mut flagged = 0;
            for ability in card.abilities.iter().chain(card.delayed) {
                let AbilityDef::Activated(a) = ability else { continue };
                let says = is_keyword_line(a.text, keyword);
                flagged += usize::from(flag(a));
                if flag(a) != says {
                    wrong.push(format!("{}: the ability \"{}\" has {keyword} {}, its text {}", card.name, a.text, flag(a), if says { "says it" } else { "doesn't" }));
                }
            }
            if flagged != lines {
                wrong.push(format!("{}: {lines} {keyword} lines in its Oracle text, {flagged} {keyword} abilities in its file", card.name));
            }
        }
        assert!(said > 0, "no Oracle text read as a {keyword} keyword");
    }
    assert!(wrong.is_empty(), "boast or power-up declared otherwise than the Oracle text says:\n{}", wrong.join("\n"));
}

#[test]
fn each_keyword_line_is_read_as_one() {
    for (line, keyword, is) in [
        ("Boast \u{2014} {1}{R}: This creature deals 1 damage to any target. (Activate only if this creature attacked this turn and only once each turn.)", "boast", true),
        ("Creatures you control can boast twice during each of your turns rather than once.", "boast", false),
        ("Whenever you activate a boast ability, put a +1/+1 counter on this creature.", "boast", false),
        ("Power-up \u{2014} {5}{R}{R}: Put two +1/+1 counters on Wonder Man.", "power-up", true),
        ("Each power-up ability of permanents you control can be activated an additional time.", "power-up", false),
    ] {
        assert_eq!(is_keyword_line(line, keyword), is, "{line}");
    }
}
