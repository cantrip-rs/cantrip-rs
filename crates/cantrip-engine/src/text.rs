//! Rules text as it reads now (CR 109.3, 612): the printed text with the words a text-changing effect replaced. The
//! engine reads a card's words through `Query::words`; this is the same change made to the text a player reads. A name is
//! never changed (CR 612.2) - the card's, each of its faces', and every name its text gives a card or a token (`names`) -
//! where the text uses it as the name: a name that is also a type word is that type where the text uses it as one
//! (`used_as_type`: Aurochs's "each other attacking Aurochs"). Nor is reminder text, which is no rules text.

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
        // A name is whole words: what comes before it and after it is no letter. A name that is one word a text change
        // changes (Aurochs, Lizard) is the name only where the text uses it as one (`used_as_type`).
        let starts_word = !text[..i].ends_with(char::is_alphanumeric);
        if depth == 0
            && starts_word
            && let Some(name) = names.iter().find(|name| {
                rest.starts_with(name.as_str())
                    && !rest[name.len()..].starts_with(char::is_alphanumeric)
                    && !(!name.contains(' ') && replaced(name, words, &changed).is_some() && used_as_type(text, i, name.len()))
            })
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
/// "nonblack creature" to "nongreen creature"), after "non-" ("non-Human creatures") or in a landwalk ability ("forestwalk" to "islandwalk", CR 702.14a).
fn replaced(word: &str, words: Words, changed: &[Subtype]) -> Option<String> {
    // "non-Human creatures": the type after the hyphen.
    for prefix in ["non-", "Non-"] {
        if let Some(rest) = word.strip_prefix(prefix) {
            return replaced(rest, words, changed).map(|new| format!("{prefix}{new}"));
        }
    }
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

/// The words before a type word that make it one in Oracle text: an article, a determiner or a quantifier, a number, and
/// the modifiers a type takes there ("each other attacking Aurochs", "a green Lizard creature", "two tapped Goblins").
const TYPE_MODIFIERS: [&str; 41] = [
    "a", "an", "another", "other", "each", "every", "all", "any", "no", "that", "those", "these", "the", "this", "attacking",
    "blocking", "tapped", "untapped", "legendary", "nonlegendary", "token", "nontoken", "chosen", "enchanted", "equipped",
    "basic", "snow", "colorless", "multicolored", "monocolored", "one", "two", "three", "four", "five", "six", "seven",
    "eight", "nine", "ten", "x",
];

/// The nouns a type word before them modifies: "a Lizard creature", "an Elf card", "a Goblin token".
const MODIFIED_NOUNS: [&str; 20] = [
    "creature", "creatures", "card", "cards", "token", "tokens", "spell", "spells", "permanent", "permanents", "source", "sources",
    "artifact", "artifacts", "enchantment", "enchantments", "land", "lands", "planeswalker", "planeswalkers",
];

/// Whether the word at `at` of `text`, `len` bytes long - a name of the card's that is a single word a text change can
/// change, its own (Aurochs) or its short form (Lizard for Lizard, Connors's Curse) - is used there as that word, a type
/// or a color word, and not as the name (#3837). CR 612.2 changes a word used as a type, never a name, and the content
/// marks no self-reference, so it is told by its place in the sentence. Oracle text names a card as a proper noun: a noun
/// phrase by itself, with nothing before it that it needs and no noun after it ("Whenever Rhino attacks", "on Jackal",
/// "Nightmare's power", "Lizard Formula", a flavor word). A type word is a common noun or a modifier, and in Oracle text it
/// always has one of these, which is where it is a type:
/// - the word just before it is an article, a determiner, a quantifier, a number or a modifier of a type
///   (`TYPE_MODIFIERS`), a numeral or a power and toughness ("4/4"), a color word, or a type ("Elf Lizard"); "target"
///   too, but not the verb after "that" or "which" ("abilities that target Cloud");
/// - it is written "non-" ("non-Lizard");
/// - it goes on a list of types after "or", "and", "and/or" or a comma ("a Cat, Elemental, or Beast");
/// - the word after it is a noun it modifies (`MODIFIED_NOUNS`) or a type ("Lizard creature", "Lizard Warrior").
///
/// Wherever any card the engine has says one of its own one-word names, it finds a type in two places, the two the engine
/// reads as one: Aurochs's "each other attacking Aurochs" and Lizard, Connors's Curse's "a green Lizard creature"
/// (`a_cards_own_name_is_kept_only_where_its_text_uses_it_as_the_name`).
pub fn used_as_type(text: &str, at: usize, len: usize) -> bool {
    let is_type = |w: &str| Subtype::ALL.iter().any(|s| s.name() == w);
    let is_color = |w: &str| w.eq_ignore_ascii_case("colorless") || Color::ALL.iter().any(|c| c.name().eq_ignore_ascii_case(w));
    let before = &text[..at];
    if before.ends_with("non-") || before.ends_with("Non-") {
        return true;
    }
    // The words just before it, nearest first, each with what comes after it up to the next ("Cat," then "or").
    let mut previous = before.strip_suffix(' ').unwrap_or("").rsplit(' ');
    if let Some(prev) = previous.next().filter(|p| !p.is_empty()) {
        let bare = prev.trim_end_matches(',');
        let lower = bare.to_ascii_lowercase();
        if lower == "target" {
            if !previous.next().is_some_and(|w| w.eq_ignore_ascii_case("that") || w.eq_ignore_ascii_case("which")) {
                return true;
            }
        } else if bare == prev && (TYPE_MODIFIERS.contains(&lower.as_str()) || is_color(bare) || is_type(bare) || number(bare)) {
            return true;
        }
        // A list of types: the item before the conjunction or the comma is one.
        let item = if bare != prev { Some(bare) } else if ["or", "and", "and/or"].contains(&prev) { previous.next().map(|w| w.trim_end_matches(',')) } else { None };
        if item.is_some_and(is_type) {
            return true;
        }
    }
    let after = &text[at + len..];
    let next = after.strip_prefix(' ').map(|a| a.split(|c: char| !c.is_alphanumeric()).next().unwrap_or(""));
    next.is_some_and(|n| MODIFIED_NOUNS.contains(&n) || is_type(n))
}

/// Whether `word` is a numeral ("2") or a power and toughness ("4/4", "X/X", "*/*").
fn number(word: &str) -> bool {
    let part = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit() || matches!(c, 'X' | '*' | '+' | '-'));
    (!word.is_empty() && word.chars().all(|c| c.is_ascii_digit())) || word.split_once('/').is_some_and(|(p, t)| part(p) && part(t))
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

    /// #3837: a one-word name a text change changes is the name only where the text uses it as one (`used_as_type`): after a
    /// determiner, a number, a power and toughness or "target" (not the verb), "non-", in a list of types, before a noun,
    /// and in the plural it is the type.
    #[test]
    fn a_name_is_a_type_where_the_text_uses_it_as_one() {
        let goblin = change(Word::Subtype(Subtype::Beast), Word::Subtype(Subtype::Goblin));
        assert_eq!(
            changed_text(
                "Whenever Beast attacks, each other Beast and each non-Beast creature, a Cat or Beast, a Cat, Beast, or Elf, two \
                 Beast tokens, other Beasts, a 2/2 Beast, target Beast, a Beast Warrior, abilities that target Beast. Beast's power.",
                "Beast, Erudite Aerialist",
                goblin
            ),
            "Whenever Beast attacks, each other Goblin and each non-Goblin creature, a Cat or Goblin, a Cat, Goblin, or Elf, two \
             Goblin tokens, other Goblins, a 2/2 Goblin, target Goblin, a Goblin Warrior, abilities that target Beast. Beast's power."
        );
    }

    /// Whether `word` is one a text change can change: a color word, a creature type or a basic land type (CR 612.1).
    fn changeable(word: &str) -> bool {
        Color::ALL.iter().any(|c| c.name().eq_ignore_ascii_case(word))
            || Subtype::ALL.iter().any(|s| s.name() == word && (s.is_creature_type() || [Subtype::Plains, Subtype::Island, Subtype::Swamp, Subtype::Mountain, Subtype::Forest].contains(s)))
    }

    /// Every place a card's text says one of its own one-word names (its name, or its short form before a comma; on any of
    /// its faces): the card, the word, the text around it with the word in brackets, and what `used_as_type` decides. Of the
    /// names a text change can change (`changeable`) when `changeable_only`, else of every one-word name.
    fn own_names(changeable_only: bool) -> Vec<String> {
        let mut seen: Vec<(&str, &str)> = Vec::new();
        let mut out = Vec::new();
        for def in &crate::cards().cards {
            let mut faces = vec![*def];
            faces.extend(def.back.into_iter().chain(def.adventure).chain(def.omen).chain(def.prepare));
            if let Some((left, right)) = def.split {
                faces.extend([left, right]);
            }
            let names = names(def, crate::cards());
            for face in &faces {
                let short = face.name.split_once(", ").map(|(short, _)| short);
                for word in [Some(face.name), short].into_iter().flatten() {
                    if word.is_empty() || word.contains(' ') || (changeable_only && !changeable(word)) {
                        continue;
                    }
                    let mut said = out.iter().any(|line: &String| line.starts_with(&format!("{} | {word} | ", face.name)));
                    for text in faces.iter().map(|f| f.text) {
                        if seen.contains(&(word, text)) {
                            continue;
                        }
                        seen.push((word, text));
                        for (at, _) in text.match_indices(word) {
                            let whole = !text[..at].ends_with(char::is_alphanumeric) && !text[at + word.len()..].starts_with(char::is_alphanumeric);
                            // Within a longer name the text has (a face's: Aang's "transform Avatar Aang"), it is that name.
                            let within = names.iter().filter(|n| n.len() > word.len()).any(|n| {
                                n.match_indices(word).any(|(k, _)| k <= at && text[at - k..].starts_with(n.as_str()))
                            });
                            if !whole || within {
                                continue;
                            }
                            let from = text[..at].char_indices().rev().take(28).last().map_or(at, |(i, _)| i);
                            let to = text[at + word.len()..].char_indices().nth(24).map_or(text.len(), |(i, _)| at + word.len() + i);
                            let decided = if used_as_type(text, at, word.len()) { "type" } else { "name" };
                            out.push(format!("{} | {word} | {}[{word}]{} | {decided}", face.name, &text[from..at], &text[at + word.len()..to]).replace('\n', " / "));
                            said = true;
                        }
                    }
                    if changeable_only && !said {
                        out.push(format!("{} | {word} | not in its text | -", face.name));
                    }
                }
            }
        }
        out.sort();
        out.dedup();
        out
    }

    /// #3837: a card's own name, or its short form, that is also a word a text change changes is kept only where the text
    /// uses it as the name (CR 612.2), and changed where it uses it as the type, as the engine reads it (`g.words`):
    /// Aurochs's "each other attacking Aurochs" and Lizard, Connors's Curse's "a green Lizard creature" are the two places.
    /// Every card the engine has whose one-word name or short name is such a word, each place its text says it, and what
    /// `used_as_type` decides there.
    #[test]
    fn a_cards_own_name_is_kept_only_where_its_text_uses_it_as_the_name() {
        const DECIDED: &[&str] = &[
            "Atog | Atog | not in its text | -",
            "Aurochs | Aurochs | rn for each other attacking [Aurochs]. | type",
            "Bard, King of Dale | Bard | not in its text | -",
            "Beast, Erudite Aerialist | Beast | e or more +1/+1 counters on [Beast] this turn, he has flyin | name",
            "Beast, Erudite Aerialist | Beast | rn, he has flying. / Whenever [Beast] deals combat damage to  | name",
            "Camel | Camel | not in its text | -",
            "Cockatrice | Cockatrice | not in its text | -",
            "Forest | Forest | not in its text | -",
            "Homarid | Homarid | not in its text | -",
            "Island | Island | not in its text | -",
            "Jackal, Genius Geneticist | Jackal | Then put a +1/+1 counter on [Jackal]. (The copy becomes a to | name",
            "Jackal, Genius Geneticist | Jackal | ll with mana value equal to [Jackal]'s power, copy that spel | name",
            "Juggernaut | Juggernaut | not in its text | -",
            "Kor, Cause of Vengeance | Kor | not in its text | -",
            "Leviathan | Leviathan | not in its text | -",
            "Lhurgoyf | Lhurgoyf | [Lhurgoyf]'s power is equal to the | name",
            "Lizard, Connors's Curse | Lizard | Trample / [Lizard] Formula \u{2014} When Lizard,  | name",
            "Lizard, Connors's Curse | Lizard | ilities and becomes a green [Lizard] creature with base powe | type",
            "Mountain | Mountain | not in its text | -",
            "Nightmare | Nightmare | ures with flying or reach.) / [Nightmare]'s power and toughness a | name",
            "Orgg | Orgg | not in its text | -",
            "Orion | Orion | not in its text | -",
            "Phoenix, Warden of Fire | Phoenix | d to the battlefield. Exile [Phoenix], then return it to the  | name",
            "Phoenix, Warden of Fire | Phoenix | r.) / I, II \u{2014} Rising Flames \u{2014} [Phoenix] deals 2 damage to each  | name",
            "Plains | Plains | not in its text | -",
            "Q, Stacking the Deck | Q | When [Q] enters, shuffle your li | name",
            "Q, Your Illustrious Host | Q | not in its text | -",
            "Rhino, Barreling Brute | Rhino | ce, trample, haste / Whenever [Rhino] attacks, if you've cast | name",
            "Scarecrow | Scarecrow | not in its text | -",
            "Scorpion, Seething Striker | Scorpion | not in its text | -",
            "Shapeshifter | Shapeshifter | e a number between 0 and 7. / [Shapeshifter]'s power is equal to the | name",
            "Sorcerer | Sorcerer | not in its text | -",
            "Splinter, Hamato Yoshi | Splinter | not in its text | -",
            "Splinter, Radical Rat | Splinter | not in its text | -",
            "Swamp | Swamp | not in its text | -",
            "Vulcan | Vulcan | not in its text | -",
            "Wolverine, Fierce Fighter | Wolverine | Haste / When [Wolverine] enters, he fights up to | name",
            "Wolverine, Fierce Fighter | Wolverine | If damage would be dealt to [Wolverine], instead that damage is | name",
            "Wraith, Vicious Vigilante | Wraith | Double strike / Fear Gas \u{2014} [Wraith] can't be blocked. | name",
        ];
        let found = own_names(true);
        assert_eq!(found, DECIDED, "\n{}\n", found.join("\n"));
        // Of every card's own one-word names, wherever its text says them, only those two are types.
        let every = own_names(false);
        let types: Vec<&String> = every.iter().filter(|line| line.ends_with("| type")).collect();
        assert_eq!(types.len(), 2, "{types:#?}");
        assert!(every.len() > 700, "{}", every.len());

        let cards = crate::cards();
        let to_goblin = |from: Subtype| change(Word::Subtype(from), Word::Subtype(Subtype::Goblin));
        let shown = |name: &str, from: Subtype| {
            let def = cards.cards.iter().find(|d| d.name == name).expect(name);
            super::changed_text(def.text, def, cards, to_goblin(from))
        };
        assert!(shown("Aurochs", Subtype::Aurochs).ends_with("for each other attacking Goblin."));
        let lizard = shown("Lizard, Connors's Curse", Subtype::Lizard);
        assert!(lizard.contains("Lizard Formula \u{2014} When Lizard, Connors's Curse enters"), "{lizard}");
        assert!(lizard.contains("becomes a green Goblin creature with base power and toughness 4/4"), "{lizard}");
        assert!(shown("Rhino, Barreling Brute", Subtype::Rhino).contains("Whenever Rhino attacks"));
        assert!(shown("Nightmare", Subtype::Nightmare).contains("Nightmare's power"));
    }
}
