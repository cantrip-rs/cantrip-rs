//! Where a triggered ability functions (CR 113.6, `TriggeredDef::functions`) is the battlefield unless its trigger condition
//! can't trigger from there (CR 113.6k) - then the shared trigger says so ("when you cast this spell" is
//! `when_this_spell_is_cast`, functioning from the stack) - or its own text puts it in a zone (CR 113.6b, 113.6m), which
//! the card declares (`AbilityDef::functions_in`). Either way it is held here to the words: each triggered ability's zones
//! are what its `text` says, and the zones a card's abilities function in are what its Oracle text's trigger conditions
//! say. A card that forgets the declaration, or a matcher made with `when` for a condition that can't trigger from the
//! battlefield, fails here rather than never triggering. Where a card's static cost changes function
//! (`CardDef::cost_changes_function_in`, eminence's command zone) is held to its words the same way.

use cantrip_api::*;

/// The keyword abilities whose trigger is "when you cast this spell" (CR 702.40a storm, 702.56a replicate, 702.60a ripple,
/// 702.69a gravestorm, 702.78a conspire, 702.85a cascade, 702.144a demonstrate, 702.153a casualty), whose ability text may be the keyword alone.
const CAST_KEYWORDS: [&str; 8] = ["storm", "replicate", "ripple", "gravestorm", "conspire", "cascade", "demonstrate", "casualty"];

/// A printed keyword, with its parameter if any or the condition it has the keyword under ("This spell has cascade as long as ...",
/// Bloodbraid Marauder) or with what else the same sentence does ("... has cascade and you may
/// planeswalk", TARDIS), rather than the beginning of a card name such as Storm Seeker.
fn starts_with_cast_keyword(text: &str) -> bool {
    CAST_KEYWORDS.iter().any(|keyword| {
        let Some(rest) = text.strip_prefix(keyword) else { return false };
        let rest = rest.trim_start();
        rest.is_empty() || rest.starts_with(['.', ',']) || rest.starts_with("as long as ") || rest.starts_with("and you may ")
            || matches!(*keyword, "replicate" | "ripple" | "casualty")
                && (rest.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '{' | '\u{2014}' | '-'))
                    || rest == "x" || rest.starts_with("x.") || rest.starts_with("x,") || rest.starts_with("x "))
    })
}

/// Recover with its cost, "recover {2}{W}" or "recover-pay half your life" (the text lowercased, its em dash made "-"), rather
/// than a card name or sentence that begins "Recover".
fn starts_with_recover(text: &str) -> bool {
    text.starts_with("recover {") || text.starts_with("recover-")
}

/// Haunt as an instant or sorcery prints it (the text lowercased, its reminder text kept: the keyword alone doesn't say which
/// form it is): "haunt (when this spell card is put into a graveyard after resolving, ...)".
fn starts_with_a_spells_haunt(text: &str) -> bool {
    text.starts_with("haunt (when this spell card")
}

/// The zones the words of a triggered ability say it functions in (CR 113.6), for a card named `name`: the union over its
/// trigger conditions (CR 113.6k: "when you cast this spell and whenever this creature attacks" has two, functioning in
/// different zones), each of which functions
///
/// - on the stack, if it is the spell's own cast: "when you cast this spell", a reflexive "when you do" of an additional
///   cost paid to cast it ("... copy this spell"), or a keyword whose trigger is its cast (CR 113.6k);
/// - in every zone a discarded card can wind up in, a library included, if it is the card's own cycling or discarding (CR
///   113.6k, 702.29c), even if what it does then returns it "from your graveyard" (Sand Golem);
/// - in a graveyard, if it is the card's own move into a graveyard other than from the battlefield ("when this card is put
///   into a graveyard from anywhere", "... into your graveyard from your library": CR 113.6k);
/// - in the zone the ability names for its own card, "this card from your graveyard", "if this card is in your graveyard"
///   and the like for a hand and exile, a suspended card being an exiled one (CR 113.6b, 113.6m, 702.62b) - unless the condition itself puts the
///   card into that zone
///   ("when this creature dies, return this card from your graveyard": CR 113.6m's exception, a leaves-the-battlefield
///   ability that functions on the battlefield; the same for an Aura and the object it enchants leaving, "when enchanted
///   Forest is put into a graveyard, you may return this card from your graveyard to your hand");
/// - otherwise on the battlefield (CR 113.6).
fn said_zones(text: &str, name: &str) -> ZoneKinds {
    // Haunt on an instant or sorcery triggers on the card's own move from the stack into a graveyard (CR 702.55a, 113.6k).
    if starts_with_a_spells_haunt(&text.to_ascii_lowercase()) {
        return IN_A_GRAVEYARD;
    }
    let text = without_reminders(&without_quotes(&text.to_ascii_lowercase().replace('\u{2014}', "-")));
    let name = name.to_ascii_lowercase();
    let text = text.split(&format!(". {ABOUT_THE_CHOSEN_CREATURE}")).next().unwrap_or_default().to_string();
    if starts_with_cast_keyword(&text) {
        return ON_THE_STACK;
    }
    // Suspend's two triggered abilities, which the rules give a card with suspend, "function in the exile zone" by the
    // keyword's own rule (CR 702.62a), not by their words.
    if text.starts_with("suspend: ") {
        return ZoneKinds::of(&[ZoneKind::Exile]);
    }
    // Recover, a triggered ability that "functions only while the card with recover is in a player's graveyard" by the
    // keyword's own rule (CR 702.59a); its text is the keyword and its cost.
    if starts_with_recover(&text) {
        return IN_A_GRAVEYARD;
    }
    let condition = text.split(", ").next().unwrap_or_default();
    let condition = condition.split(" - ").last().unwrap_or_default();
    let mut conditions = vec![condition.to_string()];
    for joint in [" and whenever ", " and when ", " or whenever "] {
        conditions = conditions.iter().flat_map(|c| c.split(joint).map(str::to_string).collect::<Vec<_>>()).collect();
    }
    conditions.iter().fold(ZoneKinds::NONE, |zones, c| zones.union(condition_zones(c, &text, &name)))
}

/// Every zone a discarded card can wind up in, a replacement effect's included (CR 113.6k, 702.29c, 614.1): read here
/// apart from the engine's `cantrip_api::WHERE_A_DISCARD_ENDS`, which the abilities are held to.
const WHERE_A_DISCARD_ENDS: ZoneKinds =
    ZoneKinds::of(&[ZoneKind::Graveyard, ZoneKind::Exile, ZoneKind::Library, ZoneKind::Hand, ZoneKind::Battlefield]);

/// Whether the subject of `condition` before `at` is the ability's own object: "this creature", "this card", or its card's
/// name (or the start of it, "Emrakul").
fn itself(condition: &str, at: usize, name: &str) -> bool {
    let subject = condition[..at].trim_start_matches("whenever ").trim_start_matches("when ").trim();
    subject.starts_with("this ") || (!subject.is_empty() && name.starts_with(subject))
}

/// Whether `condition` says that the object an Aura enchants leaves the battlefield ("when enchanted Forest is put into a
/// graveyard", "when enchanted creature dies"): CR 113.6m's other exception, as the Aura follows it into the graveyard only as
/// a state-based action (CR 704.5m) and the ability has triggered from the battlefield by then (CR 603.6c, 400.7f).
fn enchanted_object_leaves(condition: &str) -> bool {
    let subject = condition.trim_start_matches("whenever ").trim_start_matches("when ");
    subject.starts_with("enchanted ")
        && [" dies", " is put into a graveyard", " leaves the battlefield"].iter().any(|leaves| subject.ends_with(leaves))
}

/// The zones one trigger condition functions in (`said_zones`); `text` is the whole ability's.
fn condition_zones(condition: &str, text: &str, name: &str) -> ZoneKinds {
    // One condition of two events, the cast on the stack and the cycling where the card winds up (CR 702.29c): "when you cast or
    // cycle [this card]" (Drownyard Lurker).
    if let Some(what) = condition.strip_prefix("when you cast or cycle ") {
        if what == "this card" || what == name {
            return ON_THE_STACK.union(WHERE_A_DISCARD_ENDS);
        }
    }
    if condition.contains("cast this spell") || (condition == "when you do" && text.contains("this spell")) {
        return ON_THE_STACK;
    }
    if ["you cycle this card", "you discard this card", "you cycle or discard this card", "causes you to discard this card"]
        .iter()
        .any(|w| condition.contains(w))
    {
        // Even when what it does then moves the card out of its graveyard (Sand Golem, Pure Intentions, Mangara's Blessing:
        // "return this card from your graveyard ... at the beginning of the next end step"): the discard is the event, not a
        // move to the graveyard, so it triggers wherever the discard ends (a ruling of the owner's: Megrim triggers when
        // Leyline of the Void exiles the discarded card), and its return finds nothing there.
        return WHERE_A_DISCARD_ENDS;
    }
    // Eminence (CR 113.6b): "if [this] is in the command zone or on the battlefield" (Edgar Markov), or "triggers only if
    // [this] is ..." (Sahir); "if [this] is in the command zone" alone, the command zone alone (Oloro, Ageless Ascetic).
    if let Some(at) = text.find(" is in the command zone") {
        let subject = text[..at].rsplit("if ").next().unwrap_or_default().trim();
        if subject.starts_with("this ") || (!subject.is_empty() && name.starts_with(subject)) {
            return if text[at..].starts_with(" is in the command zone or on the battlefield") {
                ZoneKinds::of(&[ZoneKind::Command, ZoneKind::Battlefield])
            } else {
                ZoneKinds::of(&[ZoneKind::Command])
            };
        }
    }
    // "When this card becomes plotted" (CR 702.170a): a plotted card is in exile, where the plot action put it.
    if condition.contains("this card becomes plotted") {
        return ZoneKinds::of(&[ZoneKind::Exile]);
    }
    // "Triggered abilities of cards with haunt that refer to the haunted creature can trigger in the exile zone" (CR 702.55c).
    if condition.contains("the creature this card haunts dies") {
        return ZoneKinds::of(&[ZoneKind::Exile]);
    }
    if condition.contains("this creature enters or the creature it haunts dies") {
        return ZoneKinds::of(&[ZoneKind::Battlefield, ZoneKind::Exile]);
    }
    // The zones the condition itself puts its own object into (CR 113.6m's exception).
    let mut put_into = ZoneKinds::NONE;
    for (verb, zone) in [
        (" dies", ZoneKind::Graveyard),
        (" is put into a graveyard", ZoneKind::Graveyard),
        (" is put into your graveyard", ZoneKind::Graveyard),
        (" is put into exile", ZoneKind::Exile),
        (" is exiled", ZoneKind::Exile),
        (" is put into your hand", ZoneKind::Hand),
        (" is put into its owner's hand", ZoneKind::Hand),
        (" is returned to", ZoneKind::Hand),
    ] {
        if let Some(at) = condition.find(verb)
            && itself(condition, at, name)
        {
            if zone == ZoneKind::Graveyard && verb != " dies" && !condition[at..].contains("from the battlefield") {
                return IN_A_GRAVEYARD;
            }
            put_into = put_into.with(zone);
        }
    }
    if enchanted_object_leaves(condition) {
        put_into = put_into.with(ZoneKind::Graveyard);
    }
    let mut zones = ZoneKinds::NONE;
    for (words, zone) in [("your graveyard", ZoneKind::Graveyard), ("your hand", ZoneKind::Hand), ("exile", ZoneKind::Exile)] {
        if !put_into.contains(zone)
            && (text.contains(&format!("this card from {words}")) || text.contains(&format!("this card is in {words}"))
                || text.contains(&format!("this creature is in {words}"))
                // CR 113.6b: it says it can be cast from there (Sproutback Trudge).
                || text.contains(&format!("cast this creature from {words}"))
                || zone == ZoneKind::Exile
                    && ["if this card is exiled", "if this card is suspended", "from this card while it's exiled"].iter().any(|w| text.contains(w)))
        {
            zones = zones.with(zone);
        }
    }
    // "If [this] is in your graveyard", by whatever words name it, "or on the battlefield" being the battlefield besides (CR
    // 113.6b, Firemane Angel).
    if !put_into.contains(ZoneKind::Graveyard)
        && let Some((before, after)) = text.split_once(" is in your graveyard")
        && let subject = before.rsplit("if ").next().unwrap_or_default()
        && itself(subject, subject.len(), name)
    {
        zones = zones.with(ZoneKind::Graveyard);
        // Or the battlefield named first: "... is on the battlefield or if [this] is in your graveyard" (Quakebringer).
        if after.starts_with(" or on the battlefield") || before.ends_with(&format!("if {subject} is on the battlefield or if {subject}")) {
            zones = zones.with(ZoneKind::Battlefield);
        }
    }
    if zones == ZoneKinds::NONE { ON_THE_BATTLEFIELD } else { zones }
}

/// The reader's own cases, each a printed form.
#[test]
fn the_reader_reads_the_printed_forms() {
    let both = ZoneKinds(ON_THE_STACK.0 | ON_THE_BATTLEFIELD.0);
    for (text, name, zones) in [
        ("At the beginning of your upkeep, Quakebringer deals 2 damage to each opponent. This ability triggers only if Quakebringer is on the battlefield or if Quakebringer is in your graveyard and you control a Giant.", "Quakebringer", ZoneKinds(IN_A_GRAVEYARD.0 | ON_THE_BATTLEFIELD.0)),
        ("At the beginning of your upkeep, if this card is exiled with a scream counter on it, remove a scream counter from it.", "All Hallow's Eve", ZoneKinds::of(&[ZoneKind::Exile])),
        ("When this card is exiled, you gain 1 life.", "Test", ON_THE_BATTLEFIELD),
        ("When you cast this spell, take an extra turn after this one.", "Emrakul, the Aeons Torn", ON_THE_STACK),
        ("When you do, copy this spell for each creature sacrificed this way.", "Plumb the Forbidden", ON_THE_STACK),
        ("Cascade", "Bloodbraid Elf", ON_THE_STACK),
        ("At the beginning of your upkeep, if this card is exiled with a scream counter on it, remove a scream counter from it.", "All Hallow's Eve", ZoneKinds::of(&[ZoneKind::Exile])),
        ("When this creature is exiled, if this card is exiled, you gain 1 life.", "Test", ON_THE_BATTLEFIELD),
        ("When you cast this spell and whenever this creature attacks, destroy up to one target nonland permanent.", "Cityscape Leveler", both),
        ("When Emrakul is put into a graveyard from anywhere, its owner shuffles their graveyard into their library.", "Emrakul, the Aeons Torn", IN_A_GRAVEYARD),
        ("When this card is put into your graveyard from your library, create a 2/2 black Zombie creature token.", "Test", IN_A_GRAVEYARD),
        ("When this creature is put into a graveyard from the battlefield, you gain 2 life.", "Test", ON_THE_BATTLEFIELD),
        ("At the beginning of your upkeep, if this creature is in your graveyard, you may pay {2}{G}. If you do, return target creature card from your graveyard to your hand.", "Genesis", IN_A_GRAVEYARD),
        ("Whenever another card is put into a graveyard from anywhere, exile it.", "Planar Void", ON_THE_BATTLEFIELD),
        ("Whenever you cast a spell, if it's the second creature spell you cast this turn, you may return this card from your graveyard to the battlefield.", "Vengevine", IN_A_GRAVEYARD),
        ("At the beginning of your upkeep, if this card is in your graveyard, you may pay 1 life. If you do, return it to your hand.", "Master of Death", IN_A_GRAVEYARD),
        ("At the beginning of your upkeep, if Firemane Angel is in your graveyard or on the battlefield, you may gain 1 life.", "Firemane Angel", ZoneKinds(IN_A_GRAVEYARD.0 | ON_THE_BATTLEFIELD.0)),
        ("At the beginning of your end step, if you gained life this turn, you may cast this creature from your graveyard.", "Sproutback Trudge", IN_A_GRAVEYARD),
        // Another object on the battlefield is no zone of this one's.
        ("At the beginning of your upkeep, if your commander is on the battlefield or if this card is in your graveyard, you gain 1 life.", "Test", IN_A_GRAVEYARD),
        ("At the beginning of your upkeep, if Firemane Angel is in your graveyard, you may gain 1 life.", "Firemane Angel", IN_A_GRAVEYARD),
        ("At the beginning of your upkeep, if your commander is in your graveyard or on the battlefield, you gain 1 life.", "Test", ON_THE_BATTLEFIELD),
        // CR 113.6m's exception: the condition puts the card into the graveyard, so it functions where it triggers from.
        ("When this creature dies, return this card from your graveyard to the battlefield.", "Test", ON_THE_BATTLEFIELD),
        // CR 113.6m's exception for an Aura: the object it enchants leaves the battlefield. Another object's leaving is none.
        ("When enchanted Forest is put into a graveyard, you may return this card from your graveyard to your hand.", "Genju of the Cedars", ON_THE_BATTLEFIELD),
        ("When enchanted creature dies, return this card from your graveyard to your hand.", "Test", ON_THE_BATTLEFIELD),
        ("Whenever enchanted creature attacks, return this card from your graveyard to your hand.", "Test", IN_A_GRAVEYARD),
        ("When a Forest is put into a graveyard, you may return this card from your graveyard to your hand.", "Test", IN_A_GRAVEYARD),
        ("When Test dies, return this card from your graveyard to your hand.", "Test", ON_THE_BATTLEFIELD),
        ("Whenever another creature dies, return this card from your graveyard to the battlefield.", "Test", IN_A_GRAVEYARD),
        // A delayed trigger's return from exile is not the ability's own (CR 603.7).
        ("Armour of Shrieking Souls \u{2014} When Lucius the Eternal dies, exile it and choose target creature an opponent controls. When that creature leaves the battlefield, return this card from exile to the battlefield under its owner's control.", "Lucius the Eternal", ON_THE_BATTLEFIELD),
        // CR 702.29c: from whatever zone the card winds up in.
        ("When you cycle this card, draw a card.", "Test", WHERE_A_DISCARD_ENDS),
        ("When you cycle or discard this card, you gain 1 life.", "Test", WHERE_A_DISCARD_ENDS),
        ("When you discard this card, you gain 3 life.", "Titanbones, Towering Heart", WHERE_A_DISCARD_ENDS),
        ("When a spell or ability an opponent controls causes you to discard this card, that player loses 5 life.", "Psychic Purge", WHERE_A_DISCARD_ENDS),
        ("When a spell or ability an opponent controls causes you to discard this card, return it to your hand.", "Quagnoth", WHERE_A_DISCARD_ENDS),
        // Not CR 113.6m's graveyard alone: the discard is the event, wherever the card went.
        ("When a spell or ability an opponent controls causes you to discard this card, return this card from your graveyard to the battlefield with a +1/+1 counter on it at the beginning of the next end step.", "Sand Golem", WHERE_A_DISCARD_ENDS),
        ("When you cast or cycle Drownyard Lurker, draw a card.", "Drownyard Lurker", ON_THE_STACK.union(WHERE_A_DISCARD_ENDS)),
        ("When you cast or cycle this card, draw a card.", "Test", ON_THE_STACK.union(WHERE_A_DISCARD_ENDS)),
        ("When you cast or cycle another card, draw a card.", "Test", ON_THE_BATTLEFIELD),
        ("Whenever you cycle or discard another card, scry 1.", "Test", ON_THE_BATTLEFIELD),
        ("Offspring {2} (You may pay an additional {2} as you cast this spell.)", "Pawpatch Recruit", ON_THE_BATTLEFIELD),
        ("Whenever you cast a colorless spell, exile up to one target permanent that's one or more colors.", "Ugin, Eye of the Storms", ON_THE_BATTLEFIELD),
        ("When this card becomes plotted, target creature gets +3/+2 until end of turn.", "Aloe Alchemist", ZoneKinds::of(&[ZoneKind::Exile])),
        ("When this creature becomes plotted, you gain 1 life.", "Test", ON_THE_BATTLEFIELD),
        // Eminence (CR 113.6b): the command zone and the battlefield, by the card's short name; or the command zone alone.
        ("Eminence \u{2014} Whenever you cast another Vampire spell, if Edgar is in the command zone or on the battlefield, create a 1/1 black Vampire creature token.", "Edgar Markov", ZoneKinds::of(&[ZoneKind::Command, ZoneKind::Battlefield])),
        ("Eminence \u{2014} At the beginning of your upkeep, Sahir deals 1 damage to you. This ability triggers only if Sahir is in the command zone or on the battlefield.", "Sahir, Visitor in Darkness", ZoneKinds::of(&[ZoneKind::Command, ZoneKind::Battlefield])),
        ("At the beginning of your upkeep, if Oloro is in the command zone, you gain 2 life.", "Oloro, Ageless Ascetic", ZoneKinds::of(&[ZoneKind::Command])),
        // Another object's whereabouts are no zone of this one's.
        ("Whenever you cast a spell, if your commander is in the command zone, draw a card.", "Test", ON_THE_BATTLEFIELD),
        // Suspend's two triggered abilities function in exile by CR 702.62a, not by their words.
        ("Suspend: at the beginning of your upkeep, if this card is suspended, remove a time counter from it.", "Lotus Bloom", ZoneKinds::of(&[ZoneKind::Exile])),
        ("Suspend: when the last time counter is removed from this card, if it's exiled, you may cast it without paying its mana cost.", "Lotus Bloom", ZoneKinds::of(&[ZoneKind::Exile])),
        // Recover functions in a graveyard by CR 702.59a, its cost in mana or not.
        ("Recover {2}{U}", "Controvert", IN_A_GRAVEYARD),
        ("Recover\u{2014}Pay half your life, rounded up.", "Garza's Assassin", IN_A_GRAVEYARD),
        // Haunt (CR 702.55): a creature's triggers as it dies, a spell's in the graveyard it was put into, and what refers to
        // the haunted creature in exile.
        ("Haunt (When this creature dies, exile it haunting target creature.)", "Blind Hunter", ON_THE_BATTLEFIELD),
        ("Haunt (When this spell card is put into a graveyard after resolving, exile it haunting target creature.)", "Cry of Contrition", IN_A_GRAVEYARD),
        ("When the creature this card haunts dies, target player discards a card.", "Cry of Contrition", ZoneKinds::of(&[ZoneKind::Exile])),
        ("When this creature enters or the creature it haunts dies, destroy target enchantment.", "Absolver Thrull", ZoneKinds::of(&[ZoneKind::Battlefield, ZoneKind::Exile])),
        // What a card with suspend prints beside it: a suspended card is in exile (CR 702.62b).
        ("Whenever an opponent casts a spell, if this card is suspended, remove a time counter from it.", "Deep-Sea Kraken", ZoneKinds::of(&[ZoneKind::Exile])),
        ("Whenever a time counter is removed from this card while it's exiled, draw a card.", "Aeon Chronicler", ZoneKinds::of(&[ZoneKind::Exile])),
        // Without the keyword's name, the same words are read as any ability's: "if it's exiled" names no zone of its own.
        ("When the last time counter is removed from this card, if it's exiled, you may cast it without paying its mana cost.", "Test", ON_THE_BATTLEFIELD),
        // The quoted ability is the exiled card's, not the trigger's: only it is at home in exile.
        ("When Q enters, shuffle your library, then exile cards from the top of your library until you exile a nonland card. That nonland card gains \"Exile a card from your hand: Create a copy of this card. You may cast the copy. Activate only during your turn and only if this card is exiled.\"", "Q, Stacking the Deck", ON_THE_BATTLEFIELD),
    ] {
        assert_eq!(names(said_zones(text, name)), names(zones), "{text}");
    }
}

/// The text without the abilities it quotes, which are abilities of what the card makes or grants (CR 113.6), not this
/// ability's own words: "That nonland card gains \"... only if this card is exiled.\"" says nothing about where the trigger
/// itself functions.
fn without_quotes(text: &str) -> String {
    let mut out = String::new();
    let mut quoted = false;
    for c in text.chars() {
        match c {
            '"' | '\u{201c}' | '\u{201d}' => quoted = !quoted,
            _ if !quoted => out.push(c),
            _ => {}
        }
    }
    out.trim().to_string()
}

/// The text without its reminder text, which says what a keyword does rather than being an ability (CR 207.2).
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

/// Whether an Oracle text has a keyword whose trigger is its cast, or gives one to spells: "Cascade", "Spells you cast have
/// ripple 4" (Thrumming Stone), "as you cast spells ... they gain cascade" (Yidris, Maelstrom Wielder), or quoted, "Colorless
/// spells you cast ... have \"Cascade, cascade.\"" (Zhulodok, Void Gorger).
/// Any other quoted ability is one of what the card makes or gives to something that is not a spell - a token's, an emblem's,
/// a permanent's or a card's in a hand ("Creatures you control have \"Cascade\"") - and functions on no stack for this card.
fn cast_keyword(text: &str) -> bool {
    let text = text.to_ascii_lowercase();
    let parts: Vec<&str> = text.split(['"', '\u{201c}', '\u{201d}']).collect();
    let unquoted = parts.iter().step_by(2).flat_map(|part| part.split('\n')).any(|line| {
        let line = without_reminders(line);
        starts_with_cast_keyword(&line) || [" have ", " has ", " gain ", " gains "].iter().any(|joint| {
            line.match_indices(joint).any(|(at, _)| starts_with_cast_keyword(&line[at + joint.len()..]))
        })
    });
    unquoted || (1..parts.len()).step_by(2).any(|i| {
        let quoted = without_reminders(parts[i]);
        given_to_spells(parts[i - 1]) && starts_with_cast_keyword(quoted.trim()) || gives_the_next_spell_one(&quoted)
    })
}

/// Whether a quoted ability itself gives a spell one as it is cast: "the next spell they cast this turn has cascade" (Bigger on
/// the Inside), in an ability a permanent is given.
fn gives_the_next_spell_one(quoted: &str) -> bool {
    quoted.split(". ").any(|sentence| {
        let sentence = sentence.trim();
        sentence.starts_with("the next ")
            && sentence.split_once(" has ").is_some_and(|(subject, keyword)| subject.contains("spell") && starts_with_cast_keyword(keyword))
    })
}

/// Whether the words before a quote give the quoted ability to spells: the sentence ends "... have" or "... has", and its
/// subject names spells ("colorless spells you cast from your hand with mana value 7 or greater have").
fn given_to_spells(before: &str) -> bool {
    let sentence = before.rsplit('\n').next().unwrap_or_default();
    let sentence = sentence.rsplit(". ").next().unwrap_or_default().trim_end();
    let Some(subject) = sentence.strip_suffix(" have").or_else(|| sentence.strip_suffix(" has")) else { return false };
    subject.split(|c: char| !c.is_ascii_alphanumeric()).any(|word| word == "spell" || word == "spells")
}

#[test]
fn a_card_name_is_not_a_cast_keyword() {
    for text in ["Storm Seeker deals damage to target player.", "Storm Crow has flying.", "Stormfront Riders has flying."] {
        assert!(!cast_keyword(text), "{text}");
    }
    for text in ["Storm", "Storm (When you cast this spell, copy it.)", "Gravestorm", "Replicate {U}", "Ripple 4", "Casualty X. The copy isn't legendary.", "Spells you cast have cascade."] {
        assert!(cast_keyword(text), "{text}");
    }
    // Quoted and given to spells, it is a spell's, functioning on the stack (Zhulodok, Void Gorger).
    assert!(cast_keyword("Colorless spells you cast from your hand with mana value 7 or greater have \"Cascade, cascade.\" (When you cast one, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order. Then do it again.)"));
    assert!(cast_keyword("Enchanted permanent has \"{T}: Target player adds {G}. The next spell they cast this turn has cascade.\""));
    // Had under a condition, and gained as spells are cast (Bloodbraid Marauder; Yidris, Maelstrom Wielder).
    for text in [
        "This spell has cascade as long as you control a creature.",
        "As you cast spells this turn, they gain cascade.",
        "The next spell you cast this turn has cascade and you may planeswalk.",
    ] {
        assert!(cast_keyword(text), "{text}");
    }
    // Quoted in what the card makes, or given to permanents or cards that are not spells: not a spell's.
    for text in [
        "Create a token with \"Cascade\".",
        "Creatures you control have \"{T}: The next spell you cast this turn costs {1} less.\"",
        "You get an emblem with \"Spells you cast have cascade.\"",
        "Creatures you control have \"Cascade\".",
        "Each nonland card in your hand has \"Cascade\".",
    ] {
        assert!(!cast_keyword(text), "{text}");
    }
}

/// How a delayed trigger begins that watches the creature the sentence before it chose (CR 603.7; Lucius the Eternal). What it does
/// ("return this card from exile") says nothing about where the ability that creates it functions.
const ABOUT_THE_CHOSEN_CREATURE: &str = "when that creature leaves the battlefield, ";

/// The triggered abilities of an Oracle text: each line and quoted ability, its reminder text left out, cut into sentences, a
/// sentence that starts with "when", "whenever" or "at" (after an ability word's dash) beginning one and the sentences after
/// it in the same part continuing it ("If you do, return this card from your graveyard ..."). A delayed trigger an ability
/// creates ("at the beginning of the next end step", "when that creature leaves the battlefield") is no ability of its card and
/// functions from no zone (CR 603.7).
fn oracle_abilities(text: &str) -> Vec<String> {
    // Reminder text is not an ability (CR 207.2): a Role's "(... When this token is put into a graveyard, ...)" describes the
    // token's own ability, not one of the card that makes it.
    let text = without_reminders(&text.to_ascii_lowercase().replace('\u{2014}', "-"));
    let mut abilities = Vec::new();
    for part in text.split(['\n', '"', '\u{201c}', '\u{201d}']) {
        let mut current: Option<String> = None;
        for sentence in part.split(". ") {
            let s = sentence.trim();
            // An ability word or flavor word is up to five words long ("Curse of the Walking Pox", Poxwalkers; CR 207.2c, 207.2d).
            let s = match s.find(" - ") {
                // An ability word or flavor word before the dash ("Curse of the Walking Pox", five words), never a trigger's
                // own words ("whenever you attack, choose one -").
                Some(at) if s[..at].split(' ').count() <= 5 && !s.starts_with("when") && !s.starts_with("at ") => s[at + 3..].trim(),
                _ => s,
            };
            if s.starts_with("when ") || s.starts_with("whenever ") || s.starts_with("at ") {
                let about_what_was_chosen = current.is_some() && s.starts_with(ABOUT_THE_CHOSEN_CREATURE);
                abilities.extend(current.take());
                let delayed = about_what_was_chosen
                    || s.starts_with("at the beginning of the next")
                    || s.starts_with("at the beginning of your next");
                current = (!delayed).then(|| s.to_string());
            } else if let Some(ability) = current.as_mut() {
                ability.push_str(". ");
                ability.push_str(s);
            }
        }
        abilities.extend(current);
    }
    abilities
}

#[test]
fn a_delayed_trigger_an_ability_creates_is_no_ability_of_the_card() {
    let text = "Armour of Shrieking Souls \u{2014} When Lucius the Eternal dies, exile it and choose target creature an opponent controls. When that creature leaves the battlefield, return this card from exile to the battlefield under its owner's control.";
    assert_eq!(oracle_abilities(text), vec!["when lucius the eternal dies, exile it and choose target creature an opponent controls".to_string()]);
    // On its own it is no delayed trigger of the line.
    let text = "When that creature leaves the battlefield, return this card from exile to the battlefield.";
    assert_eq!(oracle_abilities(text).len(), 1);
}

#[test]
fn reminder_text_is_no_ability_of_the_card() {
    // Conceited Witch's Price of Beauty: the Wicked Role's reminder text is that token's ability (CR 207.2, 111.10q), so the card
    // has no triggered ability, and none that functions from a graveyard.
    let text = "Create a Wicked Role token attached to target creature you control. (If you control another Role on it, put that one into the graveyard. Enchanted creature gets +1/+1. When this token is put into a graveyard, each opponent loses 1 life.)";
    assert_eq!(oracle_abilities(text), Vec::<String>::new());
    // A triggered ability outside the parentheses is still read.
    let text = "When this creature enters, draw a card. (Reminder text.)";
    assert_eq!(oracle_abilities(text), vec!["when this creature enters, draw a card.".to_string()]);
}

/// The zones, by name, for a failure's message.
fn names(zones: ZoneKinds) -> Vec<&'static str> {
    [ZoneKind::Battlefield, ZoneKind::Stack, ZoneKind::Hand, ZoneKind::Graveyard, ZoneKind::Exile, ZoneKind::Library, ZoneKind::Command]
        .into_iter()
        .filter(|&z| zones.contains(z))
        .map(ZoneKind::name)
        .collect()
}

fn off_the_battlefield(zones: ZoneKinds) -> ZoneKinds {
    ZoneKinds(zones.0 & !ON_THE_BATTLEFIELD.0)
}

#[test]
fn functioning_zones_are_what_the_words_say() {
    let table = CardTable::new(cantrip_cards::all());
    let mut wrong = Vec::new();
    let (mut stack, mut graveyard) = (0, 0);
    for card in &table.cards {
        let mut declared = ZoneKinds::NONE;
        for a in card.abilities {
            let AbilityDef::Triggered(t) = a else { continue };
            // A state trigger's condition is a state of the permanent (CR 603.8), never a zone's.
            if t.state.is_some() {
                continue;
            }
            let said = said_zones(t.text, card.name);
            if t.functions != said {
                wrong.push(format!("{}: \"{}\" functions in {:?}, its words say {:?}", card.name, t.text, names(t.functions), names(said)));
            }
            declared = declared.union(off_the_battlefield(t.functions));
        }
        // The abilities it gives spells (Thrumming Stone's ripple): one a spell has functions where a spell's does.
        for a in card.delayed {
            if let AbilityDef::Triggered(t) = a
                && t.functions == ON_THE_STACK
            {
                declared = declared.union(ON_THE_STACK);
            }
        }
        if card.text.is_empty() {
            continue;
        }
        let mut oracle = oracle_abilities(card.text).iter().fold(ZoneKinds::NONE, |z, a| z.union(off_the_battlefield(said_zones(a, card.name))));
        if cast_keyword(card.text) {
            oracle = oracle.union(ON_THE_STACK);
        }
        // Recover's trigger is in reminder text only, which is no ability: the keyword says it (CR 702.59a).
        if card.text.to_ascii_lowercase().replace('\u{2014}', "-").lines().any(starts_with_recover) {
            oracle = oracle.union(IN_A_GRAVEYARD);
        }
        // So is haunt's on an instant or sorcery (CR 702.55a).
        if card.text.to_ascii_lowercase().lines().any(starts_with_a_spells_haunt) {
            oracle = oracle.union(IN_A_GRAVEYARD);
        }
        stack += usize::from(oracle.contains(ZoneKind::Stack));
        graveyard += usize::from(oracle.contains(ZoneKind::Graveyard));
        if oracle != declared {
            wrong.push(format!("{}: its Oracle text's triggered abilities function off the battlefield in {:?}, its abilities in {:?}", card.name, names(oracle), names(declared)));
        }
    }
    // The reading finds them at all: Emrakul, the Promised End's cast trigger, Bloodghast's return from the graveyard.
    assert!(stack > 0 && graveyard > 0, "no Oracle text read as functioning on the stack or in a graveyard");
    assert!(wrong.is_empty(), "triggered abilities whose zones differ from their words:\n{}", wrong.join("\n"));
}

/// The zones the words of a card's static cost changes say they function in (CR 113.6, 113.6b), for a card named `name`:
/// "as long as [this] is in the command zone or on the battlefield, ... cost {1} less to cast" (eminence, The Ur-Dragon) is
/// the command zone and the battlefield, "as long as [this] is in the command zone, ..." the command zone alone, "as long as
/// [this] is on the stack, ..." the stack alone (Kaervek's Torch); any other the battlefield (CR 113.6). Another object's whereabouts ("a commander you own on the battlefield or in the command zone")
/// and a triggered ability's ("if Edgar is in the command zone", read by `said_zones`) are no zone of its cost changes.
fn cost_change_zones(text: &str, name: &str) -> ZoneKinds {
    let text = without_reminders(&without_quotes(&text.to_ascii_lowercase().replace('\u{2014}', "-")));
    let name = name.to_ascii_lowercase();
    for line in text.split('\n') {
        let line = line.trim();
        // After an ability word's dash: "eminence - as long as ...".
        let line = match line.find(" - ") {
            Some(at) if line[..at].split(' ').count() <= 3 => line[at + 3..].trim(),
            _ => line,
        };
        let Some(rest) = line.strip_prefix("as long as ") else { continue };
        let Some(at) = rest.find(" is in the command zone").or_else(|| rest.find(" is on the stack")) else { continue };
        let subject = &rest[..at];
        let itself = subject.starts_with("this ") || (!subject.is_empty() && name.starts_with(subject));
        if !itself || !(rest.contains(" less to ") || rest.contains(" more to ")) {
            continue;
        }
        return if rest[at..].starts_with(" is in the command zone or on the battlefield") {
            ZoneKinds::of(&[ZoneKind::Command, ZoneKind::Battlefield])
        } else if rest[at..].starts_with(" is on the stack") {
            ZoneKinds::of(&[ZoneKind::Stack])
        } else {
            ZoneKinds::of(&[ZoneKind::Command])
        };
    }
    ON_THE_BATTLEFIELD
}

/// The reader's own cases, each a printed form.
#[test]
fn the_reader_reads_where_cost_changes_function() {
    let command_or_battlefield = ZoneKinds::of(&[ZoneKind::Command, ZoneKind::Battlefield]);
    for (text, name, zones) in [
        ("Eminence \u{2014} As long as The Ur-Dragon is in the command zone or on the battlefield, other Dragon spells you cast cost {1} less to cast.\nFlying", "The Ur-Dragon", command_or_battlefield),
        ("Eminence \u{2014} As long as The Ur-Sphinx is in the command zone or on the battlefield, other Sphinx spells you cast cost {1} less to cast.", "The Ur-Sphinx", command_or_battlefield),
        ("As long as this creature is in the command zone, other Dragon spells you cast cost {1} less to cast.", "Test", ZoneKinds::of(&[ZoneKind::Command])),
        ("As long as Test is on the stack, spells that target it cost {2} more to cast.\nTest deals X damage to any target.", "Test", ZoneKinds::of(&[ZoneKind::Stack])),
        ("As long as this spell is on the stack, it can't be countered.", "Test", ON_THE_BATTLEFIELD),
        ("Red spells you cast cost {1} less to cast.", "Ruby Medallion", ON_THE_BATTLEFIELD),
        ("Your commander costs {1} less to cast for each time it's been cast from the command zone this game.", "Myth Unbound", ON_THE_BATTLEFIELD),
        // Another object's whereabouts are no zone of this one's.
        ("Flashback {8}{W}{W}. This spell costs {X} less to cast this way, where X is the greatest mana value of a commander you own on the battlefield or in the command zone.", "Visions of Glory", ON_THE_BATTLEFIELD),
        // A triggered ability's eminence is not a cost change's.
        ("Eminence \u{2014} Whenever you cast another Vampire spell, if Edgar is in the command zone or on the battlefield, create a 1/1 black Vampire creature token.", "Edgar Markov", ON_THE_BATTLEFIELD),
    ] {
        assert_eq!(names(cost_change_zones(text, name)), names(zones), "{text}");
    }
}

/// Where a card's cost changes and cost additions function (`CardDef::cost_changes_function_in`, CR 113.6b) is what its Oracle
/// text says: a card whose eminence makes spells cost less from the command zone that forgets the declaration fails here,
/// rather than reducing nothing there, and so does a declaration no words make.
#[test]
fn cost_changes_function_where_the_words_say() {
    let table = CardTable::new(cantrip_cards::all());
    let mut wrong = Vec::new();
    for card in &table.cards {
        let said = cost_change_zones(card.text, card.name);
        if card.cost_changes_function_in != said {
            wrong.push(format!("{}: its cost changes function in {:?}, its words say {:?}", card.name, names(card.cost_changes_function_in), names(said)));
        }
    }
    assert!(wrong.is_empty(), "cost changes whose zones differ from their words:\n{}", wrong.join("\n"));
}
