//! "Spend only black mana on X" (CR 107.3, 601.2h) is declared by a card as its printed text says it: `CardDef::x_mana` for
//! the X of a spell's mana cost or of its kicker (Drain Life, Emblazoned Golem), `ActivatedDef::x_mana`
//! (`ability(..).x_mana(..)`) for the X of an activation cost (Crypt Rats, Crimson Hellkite, Atalya, Samite Master, whose
//! modes each say it). Its color words are words of the text: the core reads the declaration through the words of the spell
//! or ability whose cost it is wherever the cost is judged or paid (`XMana::through`, CR 612.1), so a text-changing effect
//! changes which mana pays X. A restriction a card can forget is a rules deviation waiting to happen, so this test holds the
//! declarations to the card's Oracle text (`CardDef::text`), reminder text left out: an activated ability whose text says
//! it has it, a card whose other lines say it has it, and the restriction is the one the words name - color words as such
//! (`XMana::color_words`), "colored" and "colorless" not. The other way round, no card and no ability declares one without
//! saying the words.

use cantrip_api::*;

const WORDS: &str = "mana on x";

/// A text, reminder text left out, lowercased.
fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut depth = 0;
    for ch in text.chars() {
        match ch {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out.to_lowercase()
}

/// The restriction a text that says the words names, or `None` for words this test doesn't know.
fn named(text: &str) -> Option<XMana> {
    if text.contains("spend only colored mana on x. no more than one mana of each color may be spent this way") {
        return Some(XMana::COLORED_ONE_EACH);
    }
    let types = [("white", Mana::W), ("blue", Mana::U), ("black", Mana::B), ("red", Mana::R), ("green", Mana::G), ("colorless", Mana::C)];
    for (a, ma) in types {
        for (b, mb) in types {
            // Soul Burn's "Spend only black and/or red mana on X."
            if text.contains(&format!("spend only {a} and/or {b} mana on x")) {
                return Some(XMana::either(ma, mb));
            }
        }
        if text.contains(&format!("spend only {a} mana on x")) {
            return Some(XMana::only(ma));
        }
    }
    None
}

#[test]
fn x_mana_is_declared_exactly_where_the_oracle_text_says_it() {
    let table = CardTable::new(cantrip_cards::all());
    let mut wrong = Vec::new();
    for card in table.cards.iter() {
        let mut ability_lines = 0;
        for ability in card.abilities {
            let AbilityDef::Activated(a) = ability else { continue };
            let text = plain(a.text);
            let says = text.contains(WORDS);
            ability_lines += text.lines().filter(|l| l.contains(WORDS)).count();
            let expected = if says { named(&text) } else { Some(XMana::ANY) };
            match expected {
                None => wrong.push(format!("{}: the ability \"{}\" restricts X in words this test doesn't know", card.name, a.text)),
                Some(x) if x != a.x_mana => wrong.push(format!("{}: the ability \"{}\" has x_mana {:?}, its text says {x:?}", card.name, a.text, a.x_mana)),
                Some(_) => {}
            }
            // The same of a whole cost, in the words the one card that prints it has (`ActivatedDef::spend_only`).
            if text.contains("spend only mana") != a.spend_only.is_some() || a.spend_only.is_some() && !text.contains("spend only mana of the chosen color to activate this ability") {
                wrong.push(format!("{}: the ability \"{}\" and its spend_only don't say the same", card.name, a.text));
            }
            if says && a.cost.mana.x == 0 {
                wrong.push(format!("{}: the ability \"{}\" restricts an X its cost has no {{X}} for", card.name, a.text));
            }
        }
        let text = plain(card.text);
        let card_lines: Vec<&str> = text.lines().filter(|l| l.contains(WORDS)).collect();
        // The lines an activated ability's text has are its own; the rest are the spell's.
        let spell_says = card_lines.len() > ability_lines;
        let expected = if spell_says { named(&text) } else { Some(XMana::ANY) };
        match expected {
            None => wrong.push(format!("{}: its text restricts X in words this test doesn't know", card.name)),
            Some(x) if x != card.x_mana => wrong.push(format!("{}: CardDef::x_mana is {:?}, its Oracle text says {x:?}", card.name, card.x_mana)),
            Some(_) => {}
        }
        if spell_says && card.cost.x == 0 && !card.kicker.is_some_and(|k| k.cost.x > 0) {
            wrong.push(format!("{}: restricts an X its mana cost and kicker have no {{X}} for", card.name));
        }
    }
    assert!(wrong.is_empty(), "\"Spend only ... mana on X\" declared otherwise than the Oracle text says:\n{}", wrong.join("\n"));
}

/// "Spend only mana produced by creatures to cast this spell" (CR 106.3, 601.2h) is `CardDef::mana_only_from`, and nothing else is.
#[test]
fn mana_only_from_is_declared_exactly_where_the_oracle_text_says_it() {
    let table = CardTable::new(cantrip_cards::all());
    let wrong: Vec<_> = table
        .cards
        .iter()
        .filter(|card| {
            let text = plain(card.text);
            let says = if text.contains("spend only mana produced by creatures to cast this spell") { SourceKinds::of(SourceKind::Creature) } else { SourceKinds::NONE };
            card.mana_only_from != says || says.is_empty() && text.contains("spend only mana produced by")
        })
        .map(|card| card.name)
        .collect();
    assert!(wrong.is_empty(), "mana_only_from declared otherwise than the Oracle text says: {wrong:?}");
}

#[test]
fn each_restriction_is_read_as_the_mana_it_names() {
    assert_eq!(named(&plain("Spend only black mana on X.")), Some(XMana::only(Mana::B)));
    assert_eq!(named(&plain("{X}, {T}: This creature deals X damage to target creature. Spend only red mana on X.")), Some(XMana::only(Mana::R)));
    assert_eq!(named(&plain("Spend only black and/or red mana on X.")), Some(XMana::either(Mana::B, Mana::R)));
    assert_eq!(
        named(&plain("Spend only colored mana on X. No more than one mana of each color may be spent this way.")),
        Some(XMana::COLORED_ONE_EACH)
    );
    assert_eq!(named(&plain("Spend only mana produced by creatures on X.")), None);
}
