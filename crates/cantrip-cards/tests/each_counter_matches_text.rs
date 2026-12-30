//! Whether a triggered ability triggers once for each counter one event puts or removes (CR 603.2c: "it can trigger
//! repeatedly if one event contains multiple occurrences"; `TriggeredDef::each_counter`) follows from the words of its trigger
//! condition: "whenever a +1/+1 counter is put on this creature" is one trigger event for each counter (the rulings of Fathom
//! Mage and Bloodcrazed Hoplite), "whenever one or more +1/+1 counters are put on this creature" one for the placement, and
//! "when the fourth plan counter is put on this enchantment" one for the counter that is the fourth. It is held here to the
//! words: each triggered ability's flag is what its condition says, so a card whose matcher forgets `.each_counter()` - or sets
//! it on a "one or more" - fails here rather than triggering the wrong number of times. A counter wording the reader has never
//! seen fails too, naming its card, so that a person decides it rather than a guess.

use cantrip_api::*;

/// The text without its reminder text, which says what a keyword does rather than being an ability (CR 207.2): Fathom Mage's
/// "Evolve (Whenever a creature you control enters, ... put a +1/+1 counter on this creature.)" has no counter trigger.
fn without_reminders(text: &str) -> String {
    let mut out = String::new();
    let mut depth = 0usize;
    for c in text.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out.trim().to_string()
}

/// The trigger condition of a triggered ability's text: the words before its first comma, after an ability word's or a modal
/// choice's dash ("Sultai - whenever ...") and a keyword's colon ("Suspend: when the last time counter ..."). Never its effect.
fn condition(text: &str) -> String {
    let text = without_reminders(&text.to_ascii_lowercase().replace('\u{2014}', "-"));
    let condition = text.split(", ").next().unwrap_or_default();
    let condition = condition.split(" - ").last().unwrap_or_default().trim();
    match condition.find(": when") {
        Some(at) => condition[at + 2..].to_string(),
        None => condition.to_string(),
    }
}

/// Whether `words` begins with `pattern`, where `KIND` is one optional word naming the kind of counter ("+1/+1", "time", or
/// none: "a counter"), `ORDINAL` one word naming which counter it is ("last", "fourth", "tenth"), and `a|b` either word.
fn begins(words: &[&str], pattern: &str) -> bool {
    fn at(words: &[&str], pattern: &[&str]) -> bool {
        let Some((&first, rest)) = pattern.split_first() else { return true };
        let Some((&word, more)) = words.split_first() else { return false };
        match first {
            "KIND" => (word != "counter" && word != "counters" && at(more, rest)) || at(words, rest),
            "ORDINAL" => {
                let ordinal = ["last", "first", "second", "third"].contains(&word)
                    || (word.len() > 2 && ["th", "st", "nd", "rd"].iter().any(|end| word.ends_with(end)));
                ordinal && at(more, rest)
            }
            _ => first.split('|').any(|w| w == word) && at(more, rest),
        }
    }
    at(words, &pattern.split(' ').collect::<Vec<_>>())
}

/// Whether a trigger condition's trigger event is a single counter (`Some(true)`), something else (`Some(false)`), or a counter
/// wording this reader has not been taught (`None`):
///
/// - one counter put or removed, of a kind or of any: "whenever a/an/another [kind] counter is put on / removed from ...",
///   "whenever you put/remove a/an [kind] counter on/from ..." - once for each counter of an event (CR 603.2c);
/// - "one or more [kind] counters are put/removed", "you put/remove one or more [kind] counters", "an opponent puts one or more
///   [kind] counters" - once for the event;
/// - "the last/fourth/... [kind] counter is put/removed", "you remove the last [kind] counter" - once, for that one counter;
/// - a counter that only describes an object or a state ("a creature with a +1/+1 counter on it dies", "there are four or
///   more tide counters on this creature", "Garruk has two or fewer loyalty counters on him", "the number of charge counters") with no counter put or removed - no counter
///   event at all;
/// - "counters" the verb ("a spell or ability you control counters a spell", CR 701.6a): no counter is put or removed - none;
/// - "is countered", what happens to a spell ("whenever a spell you've cast is countered", CR 701.6a), is read as no counter at all,
///   and the rest of the condition is read as ever, so a counter put or removed in the same condition is still seen;
/// - no counter in the condition, or no "when"/"whenever" (an "at" condition, a chapter, a keyword's cost) - none either.
fn single_counter(condition: &str) -> Option<bool> {
    let condition = &condition.replace(" is countered", "");
    let words: Vec<&str> = condition.split(' ').collect();
    if !begins(&words, "when|whenever") || !condition.contains("counter") || condition.contains(" counters a spell") {
        return Some(false);
    }
    if begins(&words, "when|whenever a|an|another KIND counter is put|removed")
        || begins(&words, "when|whenever you put|remove a|an KIND counter on|from")
    {
        return Some(true);
    }
    if begins(&words, "when|whenever one or more KIND counters are put|removed")
        || begins(&words, "when|whenever you put|remove one or more KIND counters on|from")
        || begins(&words, "when|whenever an opponent puts one or more KIND counters on")
        || begins(&words, "when|whenever the ORDINAL KIND counter is put|removed")
        || begins(&words, "when|whenever you remove the ORDINAL KIND counter from")
    {
        return Some(false);
    }
    let counter_event = ["counter is", "counters are", "counter put", "counters put", "put a", "put an", "put one", "put the", "remove a", "remove one", "remove the", "placed"]
        .iter()
        .any(|w| condition.contains(w));
    let describes = [" counter on it", " counters on it", " counter on them", " counters on them", " doesn't have a ", "there are ", " has no ", " or fewer ", "number of "]
        .iter()
        .any(|w| condition.contains(w));
    (describes && !counter_event).then_some(false)
}

/// The reader's own cases, each a printed form.
#[test]
fn the_reader_reads_the_printed_forms() {
    for (text, single) in [
        // Once for each counter (CR 603.2c).
        ("Whenever a +1/+1 counter is put on this creature, you may draw a card.", Some(true)),
        ("Whenever a +1/+1 counter is put on Bloodcrazed Hoplite, remove a +1/+1 counter from target creature an opponent controls.", Some(true)),
        ("Whenever a +1/+1 counter is removed from Protean Hydra, put two +1/+1 counters on it at the beginning of the next end step.", Some(true)),
        ("Whenever a time counter is removed from this card while it's exiled, you may cast it without paying its mana cost.", Some(true)),
        ("Sultai \u{2014} Whenever a counter is put on a creature you control, draw a card. This ability triggers only once each turn.", Some(true)),
        ("Whenever you put a counter on a creature you control, draw a card. This ability triggers only once each turn.", Some(true)),
        ("Whenever you put a +1/+1 counter on another creature, put a +1/+1 counter on this creature.", Some(true)),
        ("Whenever another +1/+1 counter is put on a creature you control, you gain 1 life.", Some(true)),
        // Once for the event.
        ("Whenever one or more +1/+1 counters are put on this creature, draw a card.", Some(false)),
        ("Whenever you put one or more +1/+1 counters on a creature you control, scry 1.", Some(false)),
        ("Whenever one or more counters are put on a creature you control, you gain 1 life.", Some(false)),
        ("Whenever an opponent puts one or more counters on a creature they control, draw a card.", Some(false)),
        // Once, for that counter.
        ("When the fourth plan counter is put on this enchantment, sacrifice it.", Some(false)),
        ("When the tenth +1/+1 counter is put on Shang-Chi, you win the game.", Some(false)),
        ("Suspend: When the last time counter is removed from this card, if it's exiled, you may cast it without paying its mana cost.", Some(false)),
        ("When you remove the last intervention counter from this enchantment, the player with the highest life total wins the game.", Some(false)),
        // A counter that describes, with no counter event.
        ("Whenever a creature you control with a +1/+1 counter on it dies, draw a card.", Some(false)),
        ("Whenever another creature you control enters while this creature has a -1/-1 counter on it, put a +1/+1 counter on that creature.", Some(false)),
        ("Whenever this creature deals combat damage to a player who doesn't have a contract counter, they may discard their hand.", Some(false)),
        ("When Dark Depths has no ice counters on it, sacrifice it.", Some(false)),
        ("Whenever a player casts a spell with mana value equal to the number of charge counters on this artifact, counter that spell.", Some(false)),
        ("When there are four or more page counters on this artifact, exile it.", Some(false)),
        ("When Garruk has two or fewer loyalty counters on him, transform him.", Some(false)),
        // No counter trigger at all: the effect's counters are not read.
        ("When this creature enters, put a +1/+1 counter on target creature.", Some(false)),
        ("Evolve (Whenever a creature you control enters, if that creature has greater power or toughness than this creature, put a +1/+1 counter on this creature.)", Some(false)),
        ("At the beginning of your upkeep, remove a time counter from this permanent.", Some(false)),
        // "Counters" the verb (CR 701.6a).
        ("Whenever a spell or ability you control counters a spell, you may create a 1/1 blue Merfolk creature token.", Some(false)),
        ("Whenever a spell you've cast is countered, draw a card.", Some(false)),
        ("Whenever a +1/+1 counter is put on this creature or a spell you've cast is countered, draw a card.", Some(true)),
        // A wording the reader was never taught is a person's to decide.
        ("Whenever a creature you control with a counter on it has a +1/+1 counter put on it, draw a card.", None),
        ("Whenever counters are put on this creature, draw a card.", None),
    ] {
        assert_eq!(single_counter(&condition(text)), single, "{text}");
    }
}

/// Every triggered ability's `each_counter` is what the words of its condition say, and every counter wording is one the
/// reader knows.
#[test]
fn each_counter_is_what_the_words_say() {
    let table = CardTable::new(cantrip_cards::all());
    let mut wrong = Vec::new();
    let mut single = 0;
    for card in &table.cards {
        for a in card.abilities.iter().chain(card.delayed) {
            let AbilityDef::Triggered(t) = a else { continue };
            let condition = condition(t.text);
            match single_counter(&condition) {
                None => wrong.push(format!("{}: \"{}\" - a counter wording this test cannot read; decide it and teach the reader", card.name, condition)),
                Some(said) => {
                    single += usize::from(said);
                    if said != t.each_counter {
                        wrong.push(format!("{}: \"{}\" has each_counter {}, its words say {}", card.name, condition, t.each_counter, said));
                    }
                }
            }
        }
    }
    // The reading finds them at all: Mikey & Leo, Knight of Wundagore and the like.
    assert!(single > 0, "no trigger condition read as a single counter");
    assert!(wrong.is_empty(), "triggered abilities whose once-for-each-counter flag differs from their words:\n{}", wrong.join("\n"));
}
