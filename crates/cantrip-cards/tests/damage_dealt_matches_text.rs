//! A triggered ability whose trigger condition is a source's dealing damage to nothing in particular ("whenever this creature
//! deals damage", "whenever a creature you control deals combat damage") triggers once for all the damage one source deals at one
//! time, and so does one that says "one or more" (CR 120.2, 510.2, 603.2c), where "deals damage to a creature" and "to a
//! player" trigger for each. Held here to the words, both ways: an ability that says so is made with `Trigger::all_it_deals`, or is
//! `sums_per_subject` or `once_per_batch`, and one that names a recipient doesn't add its damage up. A condition the reader can't
//! read fails too, so that none is passed over in silence.

use cantrip_api::*;

/// What the words of a trigger condition make of the damage one source deals at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reading {
    /// "Deals [N or more, exactly N] [combat, noncombat] damage" with no recipient named, or a "one or more" among its dealers or recipients: one event.
    OneEvent,
    /// "Deals damage to a creature", "to a player", "to an opponent": one event for each.
    EachRecipient,
    /// "Is dealt damage", which is about the recipient and is read by `when_dealt_damage`'s own checks.
    Dealt,
}

/// The reading of a triggered ability's text, whose trigger condition is a source's dealing damage: its first "deals" is the
/// condition's, whatever commas and periods are in the names before it. None for a form it doesn't know.
fn reading(text: &str) -> Option<Reading> {
    let text = text.to_ascii_lowercase();
    let from = text.find("whenever ").or_else(|| text.find("when "))?;
    let words: Vec<&str> = text[from..].split_whitespace().collect();
    let deals = words.iter().position(|w| matches!(*w, "deals" | "deal" | "dealt"))?;
    if words[deals] == "dealt" {
        return Some(Reading::Dealt);
    }
    let damage = match words[deals + 1..] {
        ["damage" | "damage,", ..] => deals + 1,
        ["combat" | "noncombat", "damage" | "damage,", ..] => deals + 2,
        ["exactly", _, "damage" | "damage,", ..] => deals + 3,
        [_, "or", "more", "damage" | "damage,", ..] => deals + 4,
        _ => return None,
    };
    // What the condition still says after "damage", up to the comma its effect follows.
    let after = if words[damage].ends_with(',') {
        &[]
    } else {
        let rest = &words[damage + 1..];
        &rest[..=rest.iter().position(|w| w.ends_with(','))?]
    };
    let one_or_more = |words: &[&str]| words.windows(3).any(|w| w == ["one", "or", "more"]);
    match after.first() {
        _ if one_or_more(&words[..deals]) || one_or_more(after) => Some(Reading::OneEvent),
        Some(&"to") => Some(Reading::EachRecipient),
        _ if after.contains(&"to") => None,
        _ => Some(Reading::OneEvent),
    }
}

#[test]
fn the_reader_reads_the_printed_forms() {
    use Reading::*;
    for (text, read) in [
        ("Whenever this creature deals damage, you gain that much life.", Some(OneEvent)),
        ("When this creature deals combat damage, sacrifice it.", Some(OneEvent)),
        ("Whenever a creature you control deals combat damage, put a blaze counter on this enchantment.", Some(OneEvent)),
        ("Whenever that creature deals combat damage this turn, you may exile it.", Some(OneEvent)),
        ("Whenever Spinneret and Spiderling deals 4 or more damage, exile the top card of your library.", Some(OneEvent)),
        ("Whenever this creature deals damage to one or more creatures, investigate.", Some(OneEvent)),
        ("Whenever one or more creatures you control deal combat damage to a player, draw a card.", Some(OneEvent)),
        ("Whenever one or more Scouts, Pirates, and/or Rogues you control deal combat damage to a player, draw a card.", Some(OneEvent)),
        ("Whenever this creature deals damage to a creature, destroy that creature.", Some(EachRecipient)),
        ("Whenever this creature deals combat damage to a player, draw a card.", Some(EachRecipient)),
        ("Whenever this creature deals 6 or more damage to an opponent, destroy target land that player controls.", Some(EachRecipient)),
        ("Whenever Gregor, Shrewd Magistrate deals combat damage to a player, draw a card.", Some(EachRecipient)),
        ("Whenever a source you control deals noncombat damage to an opponent, you draw that many cards.", Some(EachRecipient)),
        ("Whenever another source you control deals exactly 1 damage to a permanent or player, draw a card.", Some(EachRecipient)),
        ("Whenever S.S. Botany Bay deals combat damage to a player, draw a card.", Some(EachRecipient)),
        ("Whenever an opponent is dealt 3 or more damage by a single source, that player discards a card.", Some(Dealt)),
        ("Whenever this creature deals damage during your turn to a player, draw a card.", None),
        ("Whenever this creature deals first-strike damage, draw a card.", None),
    ] {
        assert_eq!(reading(text), read, "{text}");
    }
}

#[test]
fn damage_dealt_at_once_triggers_as_often_as_the_words_say() {
    let table = CardTable::new(cantrip_cards::all());
    let mut wrong = Vec::new();
    let mut found = 0;
    for card in &table.cards {
        for a in card.abilities.iter().chain(card.delayed) {
            let AbilityDef::Triggered(t) = a else { continue };
            if t.listens.0 & EventMask::DAMAGE.0 == 0 || t.dealt.is_some() {
                continue;
            }
            let why = match reading(t.text) {
                None => "its trigger condition can't be read: teach `reading` its form",
                Some(Reading::OneEvent) => {
                    found += 1;
                    if t.once_per_batch || t.sums_per_subject {
                        continue;
                    }
                    "triggers once for each recipient, and its words make one event of them"
                }
                // "Deals N or more damage to a player" and an "if" asked with the event in the history add up what one recipient is
                // dealt: their matchers make the recipient the subject.
                // "Deals damage to you" has one recipient, so adding up what one source deals merges nothing that is apart
                // (Azor's Elocutors: one trigger for each source).
                Some(Reading::EachRecipient) if t.text.contains("damage to you,") => continue,
                Some(Reading::EachRecipient) if t.sums_per_subject && t.sums_at_least == 0 && t.if_with_event.is_none() => {
                    "adds its damage up, and its words name a recipient"
                }
                Some(Reading::EachRecipient | Reading::Dealt) => continue,
            };
            wrong.push(format!("{}: {why}: \"{}\"", card.name, t.text));
        }
    }
    assert!(found > 0, "no trigger condition read as damage dealt to nothing in particular");
    assert!(wrong.is_empty(), "triggers on damage dealt that don't match their words:\n{}", wrong.join("\n"));
}
