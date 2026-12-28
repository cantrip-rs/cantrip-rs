//! "X can't be 0" (CR 107.3a) is declared by a card, not read from its words: `CardDef::x_cant_be_zero` for the X of a
//! spell's mana cost or of its kicker, `ActivatedDef::x_cant_be_zero` (`ability(..).x_cant_be_zero()`) for the X of an
//! activation cost. A flag a card can forget is a rules deviation waiting to happen, so this test holds the flags to the
//! card's Oracle text (`CardDef::text`, generated from its JSON), line by line, reminder text left out:
//!
//! - a spell's line ("X can't be 0.", Mind Grind's "... revealed this way into their graveyard. X can't be 0.") governs
//!   the X of its mana cost, where the mana cost has an {X}: the card's own flag;
//! - "Kicker {X}. X can't be 0." governs the kicker's X: the card's own flag, and its kicker has an {X};
//! - an activated ability's line ("{X}{G}: ... X can't be 0.") governs that ability's X: the ability whose text says it
//!   has the flag, and its activation cost has an {X} in mana, or takes X objects as one part of it ("Sacrifice X artifacts: ...
//!   X can't be 0.", Ruthless Technomancer: `measured`); a suspend cost's X ("Suspend X-{X}{W}{W}. X can't be 0.") is
//!   read the same way, suspend being a special action the card lists among its abilities - and the card has its own flag
//!   too, for the X of that cost where the card is cast for it (The Face of Boe, CR 118.9);
//! - a modal activated ability ("{X}, Remove X +1/+1 counters from Marath: Choose one -" and its modes) announces one X for the
//!   ability as it is activated (CR 602.2b, 601.2b), so its header and its modes are read as one line where every mode says
//!   the sentence: the ability has the flag, once. Where a mode doesn't say it, that X may be 0 and no flag covers the rest;
//! - "If you cast this spell this way, X can't be 0." of a way whose cost takes X of something that is not mana (Light Up the
//!   Night's "Flashback-{3}{R}, Remove X loyalty counters from among planeswalkers you control") governs the X of that way only:
//!   the way whose text says it has a part of its cost whose X is one at least (`PayRule::least`), and the card has no flag,
//!   since X may be 0 where it is cast for its mana cost;
//! - any other X the sentence governs has no flag yet, and a card that prints one fails here until one is built for it:
//!   the X of a mode of a spell or of a triggered ability ("• Put X +1/+1 counters ... X can't be 0."), the {X}
//!   in the mana of one way of casting it only ("If you cast this spell this way, X can't be 0."),
//!   an activation cost's X that is neither mana nor a number of permanents sacrificed ("Pay X life: ... X can't be 0.").
//!
//! The other way round, no card and no ability declares the flag without saying the words.

use cantrip_api::*;

/// What X a line saying "X can't be 0" governs.
#[derive(Debug, PartialEq)]
enum Governs {
    /// The X of the spell's mana cost.
    ManaCost,
    /// The X of its kicker.
    Kicker,
    /// The X of an activated ability's cost: in its mana, or the number of permanents it sacrifices.
    Ability,
    /// The X of one way of casting it, which is no mana of its cost.
    Way,
    /// An X no flag covers yet.
    Uncovered,
}

const WORDS: &str = "x can't be 0";

/// Each line of an Oracle text, reminder text left out, lowercased, with straight apostrophes.
fn lines(text: &str) -> Vec<String> {
    text.lines()
        .map(|line| {
            let mut out = String::new();
            let mut depth = 0;
            for ch in line.chars() {
                match ch {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    _ if depth == 0 => out.push(ch),
                    _ => {}
                }
            }
            out.trim().to_lowercase().replace('\u{2019}', "'").replace('\u{2014}', "-")
        })
        .collect()
}

/// The lines of an Oracle text (`lines`), a modal activated ability's header and modes joined into one line where every mode
/// says "X can't be 0" and the header's cost has the {X} they are about. All other modes stay lines of their own.
fn rules_lines(text: &str) -> Vec<String> {
    let lines = lines(text);
    let mut out = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let header = &lines[at];
        let modes = lines[at + 1..].iter().take_while(|l| l.starts_with('\u{2022}')).count();
        let ability = &lines[at..=at + modes];
        let modal = header.contains(": choose ") && header.ends_with(" -") && governs(header, false) == Governs::Ability;
        if modal && modes > 0 && ability[1..].iter().all(|l| l.contains(WORDS)) {
            out.push(ability.join(" "));
        } else {
            out.extend_from_slice(ability);
        }
        at += modes + 1;
    }
    out
}

/// What X `line` governs, for a card whose mana cost has an {X} or not (`mana_x`).
fn governs(line: &str, mana_x: bool) -> Governs {
    if line.starts_with("kicker {x}") {
        return Governs::Kicker;
    }
    if line.starts_with('\u{2022}') {
        return Governs::Uncovered;
    }
    // One way's line: its cost before the first sentence ends.
    if line.contains("if you cast this spell this way") {
        let cost = line.split(". ").next().unwrap_or(line);
        return if cost.contains(", remove x ") && !cost.contains("{x}") { Governs::Way } else { Governs::Uncovered };
    }
    // Suspend's line is the special action's (CR 702.62a, 116.2): its cost is after the dash.
    if line.starts_with("suspend") {
        return if line.starts_with("suspend x-{x}") { Governs::Ability } else { Governs::Uncovered };
    }
    // An activated ability's line: its cost before ": " (not a quoted ability another object gets).
    if let Some(colon) = line.find(": ").filter(|&colon| !line[..colon].contains('"')) {
        let cost = &line[..colon];
        return if cost.contains("{x}") || cost.split(", ").any(|part| part.starts_with("sacrifice x ")) { Governs::Ability } else { Governs::Uncovered };
    }
    if mana_x { Governs::ManaCost } else { Governs::Uncovered }
}

#[test]
fn x_cant_be_zero_is_declared_exactly_where_the_oracle_text_says_it() {
    let table = CardTable::new(cantrip_cards::all());
    let mut wrong = Vec::new();
    let mut said = 0;
    for card in table.cards.iter() {
        let says: Vec<(String, Governs)> = rules_lines(card.text).into_iter().filter(|l| l.contains(WORDS)).map(|l| {
            let g = governs(&l, card.cost.x > 0);
            (l, g)
        }).collect();
        said += says.len();
        for (line, g) in &says {
            if *g == Governs::Uncovered {
                wrong.push(format!("{}: \"{line}\" governs an X no flag covers yet: build one for it", card.name));
            }
        }
        let spell = says.iter().any(|(_, g)| *g == Governs::ManaCost);
        let kicker = says.iter().any(|(_, g)| *g == Governs::Kicker);
        let suspend = says.iter().any(|(line, g)| *g == Governs::Ability && line.starts_with("suspend"));
        let says_it = spell || kicker || suspend;
        if card.x_cant_be_zero != says_it {
            wrong.push(format!("{}: CardDef::x_cant_be_zero is {}, the Oracle text {}", card.name, card.x_cant_be_zero, if says_it { "says it" } else { "doesn't" }));
        }
        if kicker && !card.kicker.is_some_and(|k| k.cost.x > 0) {
            wrong.push(format!("{}: \"Kicker {{X}}. X can't be 0.\" with no kicker {{X}}", card.name));
        }
        let lines_for_abilities = says.iter().filter(|(_, g)| *g == Governs::Ability).count();
        let mut abilities_saying = 0;
        for ability in card.abilities {
            let AbilityDef::Activated(a) = ability else { continue };
            let text = lines(a.text).join(" ");
            let says_it = text.contains(WORDS);
            abilities_saying += usize::from(says_it);
            if a.x_cant_be_zero != says_it {
                wrong.push(format!("{}: the ability \"{}\" has x_cant_be_zero {}, its text {}", card.name, a.text, a.x_cant_be_zero, if says_it { "says it" } else { "doesn't" }));
            }
            if a.x_cant_be_zero && a.cost.mana.x == 0 && !a.cost.parts.iter().any(|part| part.x) {
                wrong.push(format!("{}: the ability \"{}\" can't have X 0 with no X in its cost", card.name, a.text));
            }
        }
        if abilities_saying != lines_for_abilities {
            wrong.push(format!("{}: {lines_for_abilities} activated abilities say \"X can't be 0\" in its Oracle text, {abilities_saying} in its file", card.name));
        }
        let lines_for_ways = says.iter().filter(|(_, g)| *g == Governs::Way).count();
        let mut ways_saying = 0;
        for way in card.ways.iter().filter(|way| lines(way.text).join(" ").contains(WORDS)) {
            ways_saying += 1;
            if !way.cost.parts.iter().any(|part| part.x && part.rule.least > 0) {
                wrong.push(format!("{}: the way \"{}\" has no part of its cost whose X is one at least", card.name, way.text));
            }
        }
        if ways_saying != lines_for_ways {
            wrong.push(format!("{}: {lines_for_ways} ways of casting it say \"X can't be 0\" in its Oracle text, {ways_saying} in its file", card.name));
        }
    }
    // Thieving Skydiver says it at least: the reading finds the words at all.
    assert!(said > 0, "no Oracle text read as saying \"X can't be 0\"");
    assert!(wrong.is_empty(), "\"X can't be 0\" declared otherwise than the Oracle text says:\n{}", wrong.join("\n"));
}

#[test]
fn each_x_cant_be_zero_line_is_read_as_the_x_it_governs() {
    for (line, mana_x, governs_x) in [
        ("X can't be 0.", true, Governs::ManaCost),
        // Mind Grind.
        ("Each opponent reveals cards from the top of their library until they reveal X land cards, then puts all cards revealed this way into their graveyard. X can't be 0.", true, Governs::ManaCost),
        ("Kicker {X}. X can't be 0. (You may pay an additional {X} as you cast this spell.)", false, Governs::Kicker),
        ("{X}{G}: Until end of turn, this land becomes an X/X green Hydra creature. It's still a land. X can't be 0.", false, Governs::Ability),
        // Helm of Obedience.
        ("{X}, {T}: Target opponent mills a card, then repeats this process until a creature card or X cards have been put into their graveyard this way, whichever comes first. If one or more creature cards were put into that graveyard this way, sacrifice this artifact and put one of them onto the battlefield under your control. X can't be 0.", false, Governs::Ability),
        ("Waterbend {X}: Creatures you control have base power and toughness X/X until end of turn. X can't be 0. Activate only during your turn.", false, Governs::Ability),
        ("\u{2022} Put X +1/+1 counters on target creature. X can't be 0.", false, Governs::Uncovered),
        ("Suspend X\u{2014}{X}{W}{W}. X can't be 0.", false, Governs::Ability),
        ("Flashback\u{2014}{3}{R}, Remove X loyalty counters from among planeswalkers you control. If you cast this spell this way, X can't be 0.", true, Governs::Way),
        ("Flashback {X}{R}. If you cast this spell this way, X can't be 0.", true, Governs::Uncovered),
        ("{2}{B}, Sacrifice X artifacts: Return target creature card with power X or less from your graveyard to the battlefield. X can't be 0.", false, Governs::Ability),
        ("Sacrifice X artifacts: Draw a card. X can't be 0.", false, Governs::Ability),
        // An X of the cost that is no number of permanents, and one only the effect has.
        ("{2}{B}, Pay X life: Draw X cards. X can't be 0.", false, Governs::Uncovered),
        ("{2}{B}, Sacrifice an artifact: Draw X cards. X can't be 0.", false, Governs::Uncovered),
        ("Draw X cards. X can't be 0.", false, Governs::Uncovered),
    ] {
        assert_eq!(governs(&lines(line)[0], mana_x), governs_x, "{line}");
    }
}

#[test]
fn a_modal_activated_abilitys_modes_are_read_as_the_abilitys_one_x() {
    let read = |text: &str| -> Vec<Governs> { rules_lines(text).iter().filter(|l| l.contains(WORDS)).map(|l| governs(l, false)).collect() };
    let marath = "Marath enters with a number of +1/+1 counters on it equal to the amount of mana spent to cast it.\n{X}, Remove X +1/+1 counters from Marath: Choose one \u{2014}\n\u{2022} Put X +1/+1 counters on target creature. X can't be 0.\n\u{2022} Marath deals X damage to any target. X can't be 0.\n\u{2022} Create an X/X green Elemental creature token. X can't be 0.";
    assert_eq!(read(marath), [Governs::Ability], "one X for the three modes");
    assert_eq!(rules_lines(marath).len(), 2, "its other line stays its own");
    // A mode that may have X 0, a cost with no {X}, a triggered ability and a spell: no flag covers these.
    for text in [
        "{X}: Choose one \u{2014}\n\u{2022} Draw X cards. X can't be 0.\n\u{2022} You gain X life.",
        "{T}: Choose one \u{2014}\n\u{2022} Draw X cards. X can't be 0.",
        "When this creature enters, choose one \u{2014}\n\u{2022} Draw X cards. X can't be 0.",
        "Choose one \u{2014}\n\u{2022} Draw X cards. X can't be 0.",
    ] {
        assert_eq!(read(text), [Governs::Uncovered], "{text}");
    }
}
