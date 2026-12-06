//! Rules text as it reads now (CR 109.3, 612): the printed text with the words a text-changing effect replaced. The
//! engine reads a card's words through `Query::words`; this is the same change made to the text a player reads. A name is
//! never changed (CR 612.2) - the card's, each of its faces', and every name its text gives a card or a token (`names`) -
//! and nor is reminder text, which is no rules text.

use cantrip_api::*;

/// `text`, a text of `card` (its rules text, an ability's, a question its card words), as `words` have it: every color
/// word, basic land type and creature type they change, singular or plural, in the case it was printed in, outside every
/// name `card`'s text has (`names`, read in `cards`) and parenthesized reminder text.
pub fn changed_text(text: &str, card: &CardDef, cards: &CardTable, words: Words) -> String {
    if words.is_printed() {
        return text.to_string();
    }
    let names = names(card, cards);
    changed_outside(text, &names, words)
}

/// The names in `card`'s text that a text-changing effect never changes (CR 612.2, which changes words used as color words,
/// basic land types or creature types, and the 2004-10-04 Sleight of Mind ruling: "You can't Sleight proper nouns"): the
/// name of the card and of each of its faces (a back face, an adventure, an omen, a prepare spell, split halves), each
/// with its short form before a comma ("Hades" for Hades, Sorcerer of Eld), and every name its faces' text gives - a card
/// or token "named [name]", a token made by name ("create Scion of the Deep, a legendary 8/8 ... token"), and a Role
/// token by its Role (CR 111.10j-r: "a Young Hero Role token", "a Sorcerer Role token", where "Sorcerer" is the Role's
/// name and not the creature type). The names of other cards and tokens are those `cards` knows: what a card's text
/// names is a card or a token the game has. Read only where a text change is in effect, never on a printed text.
pub fn names(card: &CardDef, cards: &CardTable) -> Vec<String> {
    let mut faces = vec![card];
    faces.extend(card.back.into_iter().chain(card.adventure).chain(card.omen).chain(card.prepare));
    if let Some((left, right)) = card.split {
        faces.extend([left, right]);
    }
    let mut names: Vec<String> = faces.iter().map(|f| f.name.to_string()).collect();
    for text in faces.iter().map(|f| f.text) {
        // "named [name]" and "create [name], a ... token": the longest name the game has that the text goes on with there;
        // "named [name] or [name]" names each (Dragonstorm Forecaster's "a card named Dragonstorm Globe or Boulderborn Dragon").
        for (at, prefix) in text.match_indices("named ").chain(text.match_indices("create ")).chain(text.match_indices("Create ")) {
            let mut rest = &text[at + prefix.len()..];
            let created = prefix != "named ";
            loop {
                if !rest.starts_with(char::is_uppercase) {
                    break;
                }
                let found = cards
                    .cards
                    .iter()
                    .map(|def| def.name)
                    .filter(|name| !name.is_empty() && rest.starts_with(name))
                    .filter(|name| {
                        let after = &rest[name.len()..];
                        if created { after.starts_with(',') } else { !after.starts_with(char::is_alphanumeric) }
                    })
                    .max_by_key(|name| name.len());
                let Some(found) = found else { break };
                names.push(found.to_string());
                match rest[found.len()..].strip_prefix(" or ").filter(|_| !created) {
                    Some(next) => rest = next,
                    None => break,
                }
            }
        }
        // "a [Role] Role token": the Role's name, with the word Role after it, as the text says it.
        for (at, _) in text.match_indices(" Role token") {
            let before = &text[..at];
            let role = cards.cards.iter().filter(|def| def.subtypes.has(Subtype::Role)).map(|def| def.name).filter(|name| {
                !name.is_empty()
                    && before.ends_with(name)
                    && !before[..before.len() - name.len()].ends_with(char::is_alphanumeric)
            });
            names.extend(role.max_by_key(|name| name.len()).map(|name| format!("{name} Role")));
        }
    }
    let shorts: Vec<String> =
        names.iter().filter_map(|name| name.split_once(", ").map(|(short, _)| short.to_string())).collect();
    names.extend(shorts);
    names.retain(|name| !name.is_empty());
    names.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
    names.dedup();
    names
}

/// `text` as `words` have it, outside each of `names` (the longest first) and parenthesized reminder text.
fn changed_outside(text: &str, names: &[String], words: Words) -> String {
    if words.is_printed() {
        return text.to_string();
    }
    let changed: Vec<Subtype> = Subtype::ALL
        .into_iter()
        .filter(|&s| words.subtype(s) != s)
        .collect();
    let mut out = String::with_capacity(text.len());
    let mut depth = 0usize;
    let mut i = 0;
    while i < text.len() {
        let rest = &text[i..];
        // A name starts a word: what comes before it is no letter.
        let starts_word = !text[..i].ends_with(char::is_alphanumeric);
        if depth == 0
            && starts_word
            && let Some(name) = names.iter().find(|name| rest.starts_with(name.as_str()))
        {
            out.push_str(name);
            i += name.len();
            continue;
        }
        let c = rest.chars().next().unwrap();
        if !c.is_alphabetic() {
            match c {
                '(' => depth += 1,
                ')' if depth > 0 => depth -= 1,
                _ => {}
            }
            out.push(c);
            i += c.len_utf8();
            continue;
        }
        let len = rest
            .find(|ch: char| !(ch.is_alphanumeric() || ch == '\'' || ch == '-'))
            .unwrap_or(rest.len());
        let word = &rest[..len];
        // A word ends before an apostrophe-s ("Goblin's"), which goes on after it unchanged.
        let (word, len) = match word.find('\'') {
            Some(at) if !word.contains("'t") => (&word[..at], at),
            _ => (word, len),
        };
        match (depth == 0)
            .then(|| replaced(word, words, &changed))
            .flatten()
        {
            Some(new) => {
                agree_article(&mut out, &new);
                out.push_str(&new);
            }
            None => out.push_str(word),
        }
        i += len.max(1);
    }
    out
}

/// The word `word` becomes, if `words` change it: a color word or a subtype, alone, in "non[color]" (Mind Bend's
/// "nonblack creature" to "nongreen creature") or in a landwalk ability ("forestwalk" to "islandwalk", CR 702.14a).
fn replaced(word: &str, words: Words, changed: &[Subtype]) -> Option<String> {
    for prefix in ["non", "Non"] {
        if let Some(rest) = word.strip_prefix(prefix)
            && Color::ALL
                .into_iter()
                .any(|c| c.name().eq_ignore_ascii_case(rest))
        {
            return replaced(rest, words, changed).map(|new| format!("{prefix}{new}"));
        }
    }
    if let Some(land) = word.strip_suffix("walk")
        && let Some(&s) = changed.iter().find(|s| s.name().eq_ignore_ascii_case(land))
    {
        return Some(format!("{}walk", in_case_of(land, words.subtype(s).name())));
    }
    if let Some(color) = Color::ALL
        .into_iter()
        .find(|c| c.name().eq_ignore_ascii_case(word))
    {
        let now = words.color(color);
        return (now != color).then(|| in_case_of(word, now.name()));
    }
    for &s in changed {
        let now = words.subtype(s);
        if word == s.name() {
            return Some(now.name().to_string());
        }
        if word == plural(s.name()) {
            return Some(plural(now.name()));
        }
    }
    None
}

/// The article "a" or "an" written just before a word that was replaced, made to agree with the word it is now: "an Elf"
/// reads "a Goblin", and "a Mountain" reads "an Island".
fn agree_article(out: &mut String, new: &str) {
    let Some(before) = out.strip_suffix(' ') else { return };
    let start = before.char_indices().rev().take_while(|&(_, c)| c.is_alphabetic()).last().map_or(before.len(), |(at, _)| at);
    let vowel = new.starts_with(['A', 'E', 'I', 'O', 'a', 'e', 'i', 'o'])
        || (new.starts_with(['U', 'u']) && !new.get(1..3).is_some_and(|s| s.eq_ignore_ascii_case("ni")));
    let article = match (&before[start..], vowel) {
        ("a", true) => "an",
        ("an", false) => "a",
        ("A", true) => "An",
        ("An", false) => "A",
        _ => return,
    };
    let end = before.len();
    out.replace_range(start..end, article);
}

/// `new` written as `old` was: lower case for a color word mid-sentence, capitalized at its start.
fn in_case_of(old: &str, new: &str) -> String {
    if old.chars().next().is_some_and(char::is_lowercase) {
        new.to_lowercase()
    } else {
        new.to_string()
    }
}

/// How a subtype is written in the plural: "Goblins", "Elves", "Plains".
pub fn plural(name: &str) -> String {
    match name {
        "Elf" => "Elves".into(),
        "Dwarf" => "Dwarves".into(),
        "Wolf" => "Wolves".into(),
        "Werewolf" => "Werewolves".into(),
        "Fungus" => "Fungi".into(),
        "Ox" => "Oxen".into(),
        "Mouse" => "Mice".into(),
        "Cyclops" => "Cyclopes".into(),
        "Plains" | "Sheep" | "Fish" | "Merfolk" | "Kithkin" | "Moonfolk" | "Samurai" | "Kor"
        | "Aetherborn" => name.into(),
        _ if name.ends_with('s')
            || name.ends_with('x')
            || name.ends_with("ch")
            || name.ends_with("sh") =>
        {
            format!("{name}es")
        }
        _ if name.ends_with('y')
            && !name.ends_with("ey")
            && !name.ends_with("ay")
            && !name.ends_with("oy") =>
        {
            format!("{}ies", &name[..name.len() - 1])
        }
        _ => format!("{name}s"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn change(from: Word, to: Word) -> Words {
        Words::NONE.changed(from, to)
    }

    /// The text outside the one card name `name` (and its short form), as for a card whose text names no other.
    fn changed_text(text: &str, name: &str, words: Words) -> String {
        let mut names = vec![name.to_string()];
        names.extend(name.split_once(", ").map(|(short, _)| short.to_string()));
        names.retain(|n| !n.is_empty());
        changed_outside(text, &names, words)
    }

    static SCION: CardDef = CardDef { name: "Scion of the Deep", types: TypeSet::of(&[CardType::Creature]), subtypes: SubtypeSet::of(&[Subtype::Octopus]), ..CardDef::BLANK };
    static SORCERER_ROLE: CardDef = CardDef { name: "Sorcerer", types: TypeSet::of(&[CardType::Enchantment]), subtypes: SubtypeSet::of(&[Subtype::Aura, Subtype::Role]), ..CardDef::BLANK };
    static YOUNG_HERO_ROLE: CardDef = CardDef { name: "Young Hero", types: TypeSet::of(&[CardType::Enchantment]), subtypes: SubtypeSet::of(&[Subtype::Aura, Subtype::Role]), ..CardDef::BLANK };
    static GOBLIN_TOKEN: CardDef = CardDef { name: "Goblin", types: TypeSet::of(&[CardType::Creature]), subtypes: SubtypeSet::of(&[Subtype::Goblin]), ..CardDef::BLANK };
    static KIORA: CardDef = CardDef {
        name: "Kiora, the Rising Tide",
        text: "Whenever Kiora attacks, you may create Scion of the Deep, a legendary 8/8 blue Octopus creature token. Scions get +1/+1.",
        ..CardDef::BLANK
    };
    static VENDOR: CardDef = CardDef {
        name: "Role Vendor",
        text: "Create a Sorcerer Role token attached to target Sorcerer. Create a Young Hero Role token. Create a Goblin token.",
        ..CardDef::BLANK
    };
    static HADES: CardDef = CardDef { name: "Hades, Sorcerer of Eld", text: "Sorcerers you control have vigilance.", ..CardDef::BLANK };
    static EMET: CardDef = CardDef { name: "Emet-Selch, Unsundered", text: "You may transform Emet-Selch.", back: Some(&HADES), ..CardDef::BLANK };
    static SEEKER: CardDef = CardDef { name: "Scion Seeker", text: "Search your library for a card named Scion of the Deep or a Scion card.", ..CardDef::BLANK };
    static FORECASTER: CardDef = CardDef { name: "Scion Forecaster", text: "Search your library for a card named Scion of the Deep or Goblin, then a Scion.", ..CardDef::BLANK };

    fn table() -> &'static CardTable {
        Box::leak(Box::new(CardTable::new([&SCION, &SORCERER_ROLE, &YOUNG_HERO_ROLE, &GOBLIN_TOKEN, &KIORA, &VENDOR, &HADES, &EMET, &SEEKER, &FORECASTER])))
    }

    /// #3827: a name is never changed (CR 612.2) - a token the text creates by name, a Role's name, a face's name, a card
    /// "named" - while the same word used as a creature type is, in the card's own text and in a caption of the card.
    #[test]
    fn the_names_a_cards_text_gives_are_never_changed() {
        let cards = table();
        let scion = change(Word::Subtype(Subtype::Scion), Word::Subtype(Subtype::Goblin));
        assert_eq!(
            super::changed_text(KIORA.text, &KIORA, cards, scion),
            "Whenever Kiora attacks, you may create Scion of the Deep, a legendary 8/8 blue Octopus creature token. Goblins get +1/+1."
        );
        assert_eq!(super::changed_text("create Scion of the Deep?", &KIORA, cards, scion), "create Scion of the Deep?");
        assert_eq!(
            super::changed_text(SEEKER.text, &SEEKER, cards, scion),
            "Search your library for a card named Scion of the Deep or a Goblin card."
        );

        let sorcerer = change(Word::Subtype(Subtype::Sorcerer), Word::Subtype(Subtype::Elf));
        assert_eq!(
            super::changed_text(VENDOR.text, &VENDOR, cards, sorcerer),
            "Create a Sorcerer Role token attached to target Elf. Create a Young Hero Role token. Create a Goblin token."
        );
        assert_eq!(super::changed_text("pay {cost} to create a Sorcerer Role token?", &VENDOR, cards, sorcerer), "pay {cost} to create a Sorcerer Role token?");
        let hero = change(Word::Subtype(Subtype::Hero), Word::Subtype(Subtype::Goblin));
        assert_eq!(super::changed_text("create a Young Hero Role token?", &VENDOR, cards, hero), "create a Young Hero Role token?");
        // A token named for its creature type is no name the text gives: "a Goblin token" is the creature type.
        let goblin = change(Word::Subtype(Subtype::Goblin), Word::Subtype(Subtype::Elf));
        assert_eq!(super::changed_text("Create a Goblin token.", &VENDOR, cards, goblin), "Create an Elf token.");
        // "Named [name] or [name]" names each (Dragonstorm Forecaster's "Dragonstorm Globe or Boulderborn Dragon").
        assert_eq!(
            super::changed_text(FORECASTER.text, &FORECASTER, cards, goblin.changed(Word::Subtype(Subtype::Scion), Word::Subtype(Subtype::Elf))),
            "Search your library for a card named Scion of the Deep or Goblin, then an Elf."
        );

        // The back face's name, from the front face's caption; the back face's own text still changes.
        assert_eq!(super::changed_text("It becomes Hades, Sorcerer of Eld", &EMET, cards, sorcerer), "It becomes Hades, Sorcerer of Eld");
        assert_eq!(super::changed_text(HADES.text, &HADES, cards, sorcerer), "Elves you control have vigilance.");
        assert!(names(&EMET, cards).iter().any(|n| n == "Hades"), "a face's short name");
    }

    #[test]
    fn a_land_type_in_a_landwalk_and_a_color_after_non_are_replaced() {
        let w = change(
            Word::Subtype(Subtype::Island),
            Word::Subtype(Subtype::Swamp),
        );
        assert_eq!(
            changed_text("Other Merfolk have islandwalk.\nIslandwalk", "Lord", w),
            "Other Merfolk have swampwalk.\nSwampwalk"
        );
        assert_eq!(
            changed_text("Snow islandwalk (a snow Island)", "Walker", w),
            "Snow swampwalk (a snow Island)"
        );
        let w = change(Word::Color(Color::Black), Word::Color(Color::Green));
        assert_eq!(
            changed_text("Destroy target nonblack creature.", "Doom Blade", w),
            "Destroy target nongreen creature."
        );
    }

    #[test]
    fn a_color_word_is_replaced_in_its_case_and_a_mana_symbol_is_not() {
        let w = change(Word::Color(Color::Blue), Word::Color(Color::Red));
        assert_eq!(
            changed_text(
                "Counter target spell if it's blue. Blue creatures get {U}.",
                "Pyroblast",
                w
            ),
            "Counter target spell if it's red. Red creatures get {U}."
        );
    }

    #[test]
    fn a_creature_type_is_replaced_singular_and_plural_and_the_name_and_reminder_text_are_not() {
        let w = change(Word::Subtype(Subtype::Elf), Word::Subtype(Subtype::Goblin));
        assert_eq!(
            changed_text(
                "Other Elves you control get +1/+1. Elf Lord's Elf (an Elf).",
                "Elf Lord",
                w
            ),
            "Other Goblins you control get +1/+1. Elf Lord's Goblin (an Elf)."
        );
    }

    #[test]
    fn a_land_type_is_replaced_in_a_fetch_lands_text() {
        let w = change(
            Word::Subtype(Subtype::Mountain),
            Word::Subtype(Subtype::Island),
        );
        assert_eq!(
            changed_text(
                "Search your library for a Mountain or Plains card. Sacrifice Arid Mesa.",
                "Arid Mesa",
                w
            ),
            "Search your library for an Island or Plains card. Sacrifice Arid Mesa."
        );
    }

    #[test]
    fn an_article_agrees_with_the_word_that_replaced_the_one_after_it() {
        let goblin = change(Word::Subtype(Subtype::Elf), Word::Subtype(Subtype::Goblin));
        assert_eq!(
            changed_text("Create an Elf Warrior. An Elf attacks; a lone Elf.", "Huntmaster", goblin),
            "Create a Goblin Warrior. A Goblin attacks; a lone Goblin."
        );
        let elf = change(Word::Subtype(Subtype::Goblin), Word::Subtype(Subtype::Elf));
        assert_eq!(changed_text("Create a Goblin. A Goblin.", "Krenko", elf), "Create an Elf. An Elf.");
        let unicorn = change(Word::Subtype(Subtype::Elf), Word::Subtype(Subtype::Unicorn));
        assert_eq!(changed_text("Create an Elf.", "Huntmaster", unicorn), "Create a Unicorn.");
        // A word ending in "a" is no article: "Banana" is left as it is.
        assert_eq!(changed_text("Banana Elf", "Huntmaster", goblin), "Banana Goblin");
    }

    #[test]
    fn nameless_text_still_advances_and_changes_words() {
        let words = change(Word::Subtype(Subtype::Wall), Word::Subtype(Subtype::Elf));
        assert_eq!(
            changed_text("1/6 Wall artifact creature", "", words),
            "1/6 Elf artifact creature"
        );
    }
}
