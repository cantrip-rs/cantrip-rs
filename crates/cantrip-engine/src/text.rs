//! Rules text as it reads now (CR 109.3, 612): the printed text with the words a text-changing effect replaced. The
//! engine reads a card's words through `Query::words`; this is the same change made to the text a player reads. A name is
//! never changed (CR 612.2) - the card's, each of its faces', and every name its text gives a card or a token (`names`) -
//! where the text uses it as the name: a name that is also a type word is that type where the text uses it as one
//! (`used_as_type`: Aurochs's "each other attacking Aurochs"). Nor is what is no rules text: reminder text, and the label
//! leading an ability or a mode - an ability word, a flavor word, a mode's or a chapter's name (`labels`). Which words the
//! text has is `cantrip_api::rules_text`'s reading, the one the engine orders an object's text changes on.

use cantrip_api::*;

/// `text`, a text of `card` (its rules text, an ability's, a question its card words), as `words` have it: every color
/// word, basic land type and creature type they change, singular or plural, in the case it was printed in, outside every
/// name `card`'s text has (`names`, read in `cards`), the labels leading its abilities and modes (`labels`) and
/// parenthesized reminder text.
pub fn changed_text(text: &str, card: &CardDef, cards: &CardTable, words: Words) -> String {
    if words.is_printed() {
        return text.to_string();
    }
    let names = names(card, cards);
    changed_outside(text, &names, words)
}

/// What `option`'s row says (`describe`), the text of a way a resolved spell or ability gave in the words it was given in (CR 612.1,
/// `lasting_way_text`): "it ... is a Zombie in addition to its other types".
pub fn described(cards: &'static CardTable, state: &GameState, log: &[Record], option: &ActionOption) -> std::borrow::Cow<'static, str> {
    let text = crate::describe(cards, state, log, option);
    match crate::lasting_way_text(cards, state, log, option) {
        Some((printed, card, words)) if !words.is_printed() => text.replacen(printed, &changed_text(printed, cards.get(card), cards, words), 1).into(),
        _ => text,
    }
}

pub use cantrip_api::rules_text::{labels, names, plural, used_as_type};
#[cfg(test)]
use cantrip_api::rules_text::LABEL_DASH;
use cantrip_api::rules_text::{scan, Form, Piece, Written};

/// `text` as `words` have it, outside each of `names` (the longest first), the labels that lead its abilities (`labels`)
/// and parenthesized reminder text: each word a text change can change (`rules_text::scan`, the reading of the text the
/// engine orders text changes on) as `words` read it.
fn changed_outside(text: &str, names: &[String], words: Words) -> String {
    if words.is_printed() {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    scan(text, names, |piece| match piece {
        Piece::Kept(kept) => out.push_str(kept),
        Piece::Word(written) => match replaced(&written, words) {
            Some(new) => {
                agree_article(&mut out, &new);
                out.push_str(&new);
            }
            None => out.push_str(written.text),
        },
    });
    out
}

/// What `written` becomes, if `words` change its word: in the form and case it was written in, with the "non" or "non-"
/// before it (Mind Bend's "nonblack creature" to "nongreen creature", "non-Human creatures"), and as the land type of a
/// landwalk ability ("forestwalk" to "islandwalk", CR 702.14a).
fn replaced(written: &Written<'_>, words: Words) -> Option<String> {
    let now = words.word(written.word);
    if now == written.word {
        return None;
    }
    let core = match (now, written.form) {
        (Word::Subtype(s), Form::Walk) => format!("{}walk", in_case_of(written.core, s.name())),
        (Word::Color(c), _) => in_case_of(written.core, c.name()),
        (Word::Subtype(s), Form::Plural) => plural(s.name()),
        (Word::Subtype(s), Form::Singular) => s.name().to_string(),
    };
    Some(format!("{}{core}", written.prefix))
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
                 Beast tokens, other Beasts, a 2/2 Beast, target Beast, a Beast Warrior, abilities that target Beast. Beast's power. If it was a Cat, Beast gains flying.",
                "Beast, Erudite Aerialist",
                goblin
            ),
            "Whenever Beast attacks, each other Goblin and each non-Goblin creature, a Cat or Goblin, a Cat, Goblin, or Elf, two \
             Goblin tokens, other Goblins, a 2/2 Goblin, target Goblin, a Goblin Warrior, abilities that target Beast. Beast's power. If it was a Cat, Beast gains flying."
        );
    }

    /// #3845: the label leading an ability - an ability word, a flavor word, a mode's or a chapter's name - is no rules text
    /// and keeps its words; what follows its dash, a keyword's cost after an unspaced dash and a modal ability's or an
    /// activated ability's instruction before a dash are rules text and change.
    #[test]
    fn a_label_leading_an_ability_keeps_its_words_and_rules_text_changes() {
        let rat = change(Word::Subtype(Subtype::Rat), Word::Subtype(Subtype::Goblin));
        assert_eq!(
            changed_text("Rat Tail \u{2014} When this Rat dies, create a Treasure token.", "Undercity Dire Rat", rat),
            "Rat Tail \u{2014} When this Goblin dies, create a Treasure token."
        );
        let blue = change(Word::Color(Color::Blue), Word::Color(Color::Red));
        assert_eq!(
            changed_text("Blue Magic \u{2014} Counter target blue spell.\nWard\u{2014}Discard a blue card.", "Quistis Trepe", blue),
            "Blue Magic \u{2014} Counter target red spell.\nWard\u{2014}Discard a red card."
        );
        // A mode's name after its bullet; a mode's own text, as a card writes it, starting with its name.
        let mercenary = change(Word::Subtype(Subtype::Mercenary), Word::Subtype(Subtype::Elf));
        assert_eq!(
            changed_text("Choose one \u{2014}\n\u{2022} Hire a Mercenary \u{2014} Create a 3/2 Mercenary token.", "Connections", mercenary),
            "Choose one \u{2014}\n\u{2022} Hire a Mercenary \u{2014} Create a 3/2 Elf token."
        );
        assert_eq!(changed_text("Hire a Mercenary \u{2014} Create a Mercenary.", "Connections", mercenary), "Hire a Mercenary \u{2014} Create an Elf.");
        // A chapter's numerals and its name; a chapter without one.
        let dragon = change(Word::Subtype(Subtype::Dragon), Word::Subtype(Subtype::Elf));
        assert_eq!(
            changed_text("I, II \u{2014} Dragon Flames \u{2014} Each Dragon gets +1/+0.\nIII \u{2014} Create a Dragon.", "Saga", dragon),
            "I, II \u{2014} Dragon Flames \u{2014} Each Elf gets +1/+0.\nIII \u{2014} Create an Elf."
        );
        // A modal ability's and an activated ability's instruction is rules text; so is the text around a quoted ability,
        // whose own label keeps its words.
        let swamp = change(Word::Subtype(Subtype::Swamp), Word::Subtype(Subtype::Island));
        assert_eq!(
            changed_text("Whenever a Swamp you control enters, choose one \u{2014}\n{2}, Sacrifice a Swamp: Choose one \u{2014}", "Presence", swamp),
            "Whenever an Island you control enters, choose one \u{2014}\n{2}, Sacrifice an Island: Choose one \u{2014}"
        );
        let cat = change(Word::Subtype(Subtype::Cat), Word::Subtype(Subtype::Elf));
        assert_eq!(
            changed_text("Create a green Cat token with \"Cat Nap \u{2014} Whenever a Cat attacks, draw.\"", "Ka-Zar", cat),
            "Create a green Elf token with \"Cat Nap \u{2014} Whenever an Elf attacks, draw.\""
        );
        // A keyword before a spaced dash: the keyword is the label, what follows it rules text.
        assert_eq!(
            changed_text("Companion \u{2014} Each creature card in your starting deck is a Cat.", "Kaheera", cat),
            "Companion \u{2014} Each creature card in your starting deck is an Elf."
        );
        // Champion's quality is a word of the ability (CR 702.72a), before the dash and after it.
        assert_eq!(
            changed_text("Champion a Cat \u{2014} When this permanent enters, sacrifice it unless you exile another Cat you control.", "Clique", cat),
            "Champion an Elf \u{2014} When this permanent enters, sacrifice it unless you exile another Elf you control."
        );
        assert!(labels("Flying\nWhenever a Cat attacks, draw a card.").is_empty());
        // An ellipsis ends no sentence (Captain America, First Avenger's flavor words, CR 207.2d); a period does.
        let captain = "Throw ... \u{2014} {3}: Draw a card.\n... Catch \u{2014} At the beginning of combat on your turn, draw a card.";
        assert_eq!(labels(captain).into_iter().map(|l| &captain[l]).collect::<Vec<_>>(), ["Throw ...", "... Catch"]);
        assert!(labels("Draw a card. Catch \u{2014} Draw a card.").is_empty());
        // A card's own ability text running its modes together: an ability word, its modal instruction, then each mode's name
        // after the instruction, a semicolon (and "or") or a bullet; a mode's cost after its name is rules text.
        let goblin = change(Word::Subtype(Subtype::Goblin), Word::Subtype(Subtype::Elf));
        assert_eq!(
            changed_text(
                "Goblin Tricks \u{2014} Whenever a Goblin attacks, choose one \u{2014} Goblin Net \u{2014} Tap target Goblin; Goblin Bomb \
                 \u{2014} It deals 2 damage to a Goblin; or Goblin Gift \u{2014} Draw. \u{2022} Goblin Ball \u{2014} Untap a Goblin.",
                "Hawkeye",
                goblin
            ),
            "Goblin Tricks \u{2014} Whenever an Elf attacks, choose one \u{2014} Goblin Net \u{2014} Tap target Elf; Goblin Bomb \
             \u{2014} It deals 2 damage to an Elf; or Goblin Gift \u{2014} Draw. \u{2022} Goblin Ball \u{2014} Untap an Elf."
        );
        assert_eq!(
            changed_text("\u{2022} Goblin Fire \u{2014} {0} \u{2014} It deals 1 damage to each Goblin.", "Fire Magic", goblin),
            "\u{2022} Goblin Fire \u{2014} {0} \u{2014} It deals 1 damage to each Elf."
        );
    }

    /// Whether `text` names a word a text change can change, in any case, singular or plural, after "non" or in a landwalk.
    fn names_a_changeable_word(text: &str) -> bool {
        let one = |w: &str| {
            changeable(w)
                || Color::ALL.iter().any(|c| c.name().eq_ignore_ascii_case(w))
                || Subtype::ALL.iter().any(|s| changeable(s.name()) && plural(s.name()) == w)
                || w.to_lowercase().strip_suffix("walk").is_some_and(|land| Subtype::ALL.iter().any(|s| changeable(s.name()) && s.name().eq_ignore_ascii_case(land)))
        };
        text.split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '\''))
            .map(|w| w.split('\'').next().unwrap_or(""))
            .map(|w| w.trim_start_matches("non-").trim_start_matches("Non-"))
            .any(|w| !w.is_empty() && (one(w) || w.strip_prefix("non").is_some_and(|c| Color::ALL.iter().any(|x| x.name().eq_ignore_ascii_case(c)))))
    }

    /// What `labels` decides at every spaced dash of every card's text and its abilities' (each of its faces'): the label
    /// ending at it, or else the rules text before it from the start of its line, its quotation or the dash before it. Listed,
    /// the card, that text and the decision, where the text names a word a text change changes, and where it is rules text
    /// other than a modal instruction (which says "choose"); with how many dashes there are, how many end a label and how many
    /// an instruction.
    fn dashed_starts() -> (Vec<String>, usize, usize, usize) {
        let (mut out, mut labelled, mut all, mut instructions) = (Vec::new(), 0, 0, 0);
        for def in &crate::cards().cards {
            let mut faces = vec![*def];
            faces.extend(def.back.into_iter().chain(def.flip).chain(def.adventure).chain(def.omen).chain(def.prepare));
            if let Some((left, right)) = def.split {
                faces.extend([left, right]);
            }
            for (face, text) in faces.iter().flat_map(|f| std::iter::once((f, f.text)).chain(f.abilities.iter().map(move |a| (f, a.text())))) {
                let found = labels(text);
                for (dash, _) in text.match_indices(LABEL_DASH) {
                    let before = &text[..dash];
                    let from = before.rfind(['\n', '"']).map_or(0, |at| at + 1).max(before.rfind(LABEL_DASH).map_or(0, |at| at + LABEL_DASH.len()));
                    all += 1;
                    let (segment, decided) = match found.iter().find(|l| l.end == dash) {
                        Some(l) => (&text[l.clone()], "label"),
                        None => (&text[from..dash], "rules text"),
                    };
                    labelled += usize::from(decided == "label");
                    let instruction = segment.split(|c: char| !c.is_alphabetic()).any(|w| w.eq_ignore_ascii_case("choose"));
                    instructions += usize::from(instruction && decided == "rules text");
                    if names_a_changeable_word(segment) || (decided == "rules text" && !instruction) {
                        out.push(format!("{} | {segment} | {decided}", face.name));
                    }
                }
            }
        }
        out.sort();
        out.dedup();
        (out, labelled, all, instructions)
    }

    /// #3845: of every card the engine has, wherever its text or an ability's has a spaced dash, what `labels` decides there
    /// (`dashed_starts`): the ability words, flavor words and modes' names that name a word a text change changes are labels
    /// and keep their words; a mode's cost after its name is rules text, and so is every modal instruction (counted).
    #[test]
    fn every_label_that_names_a_changeable_word() {
        const DECIDED: &[&str] = &[
            "Ayula, Queen Among Bears | Whenever another Bear you control enters, choose one | rules text",
            "Black Market Connections | \u{2022} Hire a Mercenary | label",
            "Blue Mage's Cane | Spirit of the Whalaqee | label",
            "Boggart Mob | Champion a Goblin | rules text",
            "Breeches, Eager Pillager | Whenever a Pirate you control attacks, choose one that hasn't been chosen this turn | rules text",
            "Butch DeLoria, Tunnel Snake | Tunnel Snakes Rule! | label",
            "Canoptek Wraith | Transdimensional Scout | label",
            "Canoptek Wraith | Wraith Form | label",
            "Changeling Berserker | Champion a creature | rules text",
            "Changeling Hero | Champion a creature | rules text",
            "Changeling Titan | Champion a creature | rules text",
            "Citadel Siege | Dragons | label",
            "Citadel Siege | \u{2022} Dragons | label",
            "Cloud's Limit Break | {0} | rules text",
            "Cloud's Limit Break | {1} | rules text",
            "Cloud's Limit Break | {3}{W} | rules text",
            "Dathon and Picard at El-Adrel | \u{2022} Shaka, When the Walls Fell | label",
            "Davros, Dalek Creator | At the beginning of your end step, create a 3/3 black Dalek artifact creature token with menace if an opponent lost 3 or more life this turn. Then each opponent who lost 3 or more life this turn faces a villainous choice | rules text",
            "Dr. Eggman | At the beginning of your end step, draw a card. Then each opponent faces a villainous choice | rules text",
            "Dread Presence | Whenever a Swamp you control enters, choose one | rules text",
            "Fire Magic | {0} | rules text",
            "Fire Magic | {2} | rules text",
            "Fire Magic | {5} | rules text",
            "Flash Thompson, Spider-Fan | \u{2022} Hero Worship | label",
            "Frontier Siege | Dragons | label",
            "Frontier Siege | \u{2022} Dragons | label",
            "G'raha Tia | The Allagan Eye | label",
            "Great Intelligence's Plan | Draw three cards. Then target opponent faces a villainous choice | rules text",
            "Green Goblin | Goblin Formula | label",
            "Ice Magic | {0} | rules text",
            "Ice Magic | {2} | rules text",
            "Ice Magic | {5}{U} | rules text",
            "Kastral, the Windcrested | Whenever one or more Birds you control deal combat damage to a player, choose one | rules text",
            "Kenku Artificer | Homunculus Servant | label",
            "Lightning Crafter | Champion a Goblin or Shaman | rules text",
            "Lizard, Connors's Curse | Lizard Formula | label",
            "Midnight Crusader Shuttle | Whenever this Vehicle attacks, defending player faces a villainous choice | rules text",
            "Mirrodin Besieged | Phyrexian | label",
            "Mirrodin Besieged | \u{2022} Phyrexian | label",
            "Mistbind Clique | Champion a Faerie | rules text",
            "Monastery Siege | \u{2022} Dragons | label",
            "Mortarion, Daemon Primarch | Primarch of the Death Guard | label",
            "Neyam Shai Murad | Rogue Trader | label",
            "Nothic | Weird Insight | label",
            "Nova Chaser | Champion an Elemental | rules text",
            "Outpost Siege | Dragons | label",
            "Outpost Siege | \u{2022} Dragons | label",
            "Palace Siege | Dragons | label",
            "Palace Siege | \u{2022} Dragons | label",
            "Paladin's Arms | Lightbringer and Hero's Shield | label",
            "Parapet Thrasher | Whenever one or more Dragons you control deal combat damage to an opponent, choose one that hasn't been chosen this turn | rules text",
            "Plasmancer | Dynastic Advisor | label",
            "Prosper, Tome-Bound | Mystic Arcanum | label",
            "Quistis Trepe | Blue Magic | label",
            "Red Death, Shipwrecker | Alluring Eyes | label",
            "Redemptor Dreadnought | Fallen Warrior | label",
            "Restoration Magic | {0} | rules text",
            "Restoration Magic | {1} | rules text",
            "Restoration Magic | {3}{W} | rules text",
            "Rose Tyler | Bad Wolf | label",
            "Shard of the Void Dragon | Spear of the Void Dragon | label",
            "Stegron the Dinosaur Man | Dinosaur Formula | label",
            "Supreme Exemplar | Champion an Elemental | rules text",
            "Sycorax Commander | When this creature enters, each opponent faces a villainous choice | rules text",
            "Tataru Taru | Scions' Secretary | label",
            "Tervigon | Spawn Termagants | label",
            "Test of Identity | \u{2022} I Am Klingon | label",
            "The Eleventh Doctor | I. AM. TALKING! | rules text",
            "The Unbeatable Squirrel Girl | Do You Like Squirrels? | label",
            "The Unbeatable Squirrel Girl | I LOVE Squirrels! | label",
            "Thijarian Witness | Bear Witness | label",
            "Thoughtweft Trio | Champion a Kithkin | rules text",
            "Thunder Magic | {0} | rules text",
            "Thunder Magic | {3} | rules text",
            "Thunder Magic | {5}{R} | rules text",
            "Tifa's Limit Break | {0} | rules text",
            "Tifa's Limit Break | {2} | rules text",
            "Tifa's Limit Break | {6}{G} | rules text",
            "Treasure Chest | {4}, Sacrifice this artifact: Roll a d20. 1 | Trapped! | rules text",
            "Tyranid Harridan | Shrieking Gargoyles | label",
            "Undercity Dire Rat | Rat Tail | label",
            "Unstoppable Ash | Champion a Treefolk or Warrior | rules text",
            "Venat, Heart of Hydaelyn | Hero's Sundering | label",
            "Vincent's Limit Break | {0} | rules text",
            "Vincent's Limit Break | {1} | rules text",
            "Vincent's Limit Break | {3} | rules text",
            "Vincent's Limit Break | \u{2022} Galian Beast | label",
            "Vislor Turlough | Deal with the Black Guardian | label",
            "Wanderwine Prophets | Champion a Merfolk | rules text",
            "White Widow, Free Agent | When White Widow enters, choose one | rules text",
            "Wren's Run Packmaster | Champion an Elf | rules text",
            "You Find a Cursed Idol | • Steal Its Eyes | label",
        ];
        let (found, labelled, all, instructions) = dashed_starts();
        assert_eq!(found, DECIDED, "\n{}\n", found.iter().map(|l| format!("            {l:?},")).collect::<Vec<_>>().join("\n"));
        assert!(all > 1000 && labelled > 700 && instructions > 50, "{labelled} labels and {instructions} instructions of {all}");

        // As the Oracle text view shows them.
        let cards = crate::cards();
        let shown = |name: &str, from: Word, to: Word| {
            let def = cards.cards.iter().find(|d| d.name == name).expect(name);
            super::changed_text(def.text, def, cards, change(from, to))
        };
        let rat = shown("Undercity Dire Rat", Word::Subtype(Subtype::Rat), Word::Subtype(Subtype::Goblin));
        assert!(rat.starts_with("Rat Tail \u{2014} When this creature dies"), "{rat}");
        let quistis = shown("Quistis Trepe", Word::Color(Color::Blue), Word::Color(Color::Red));
        assert!(quistis.contains("Blue Magic \u{2014}"), "{quistis}");
        let mercenary = shown("Black Market Connections", Word::Subtype(Subtype::Mercenary), Word::Subtype(Subtype::Elf));
        assert!(mercenary.contains("\u{2022} Hire a Mercenary \u{2014} Create a 3/2 colorless Shapeshifter"), "{mercenary}");
        let swamp = shown("Dread Presence", Word::Subtype(Subtype::Swamp), Word::Subtype(Subtype::Island));
        assert!(swamp.starts_with("Whenever an Island you control enters, choose one"), "{swamp}");

        // Nor is a word of a label a word of the object's text, which its text changes are ordered on (CR 207.2c-d,
        // 613.8a): the engine reads the words of a text by the reading the view shows it with (`rules_text::scan`).
        let words = |name: &str| cards.rules_words(cards.find(name).expect(name));
        assert!(!words("Quistis Trepe").has(Word::Color(Color::Blue)));
        assert!(!words("Undercity Dire Rat").has(Word::Subtype(Subtype::Rat)));
        assert!(!words("Black Market Connections").has(Word::Subtype(Subtype::Mercenary)));
        assert!(words("Black Market Connections").has(Word::Subtype(Subtype::Shapeshifter)));
        assert!(words("Dread Presence").has(Word::Subtype(Subtype::Swamp)));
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
            faces.extend(def.back.into_iter().chain(def.flip).chain(def.adventure).chain(def.omen).chain(def.prepare));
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
            "Assembly-Worker | Assembly-Worker | {T}: Target [Assembly-Worker] creature gets +1/+1 unt | type",
            "Atog | Atog | not in its text | -",
            "Aurochs | Aurochs | rn for each other attacking [Aurochs]. | type",
            "Bard, Heir of Girion | Bard | not in its text | -",
            "Bard, King of Dale | Bard | not in its text | -",
            "Beast, Erudite Aerialist | Beast | e or more +1/+1 counters on [Beast] this turn, he has flyin | name",
            "Beast, Erudite Aerialist | Beast | rn, he has flying. / Whenever [Beast] deals combat damage to  | name",
            "Blue, Loyal Raptor | Blue | not in its text | -",
            "Brushwagg | Brushwagg | not in its text | -",
            "Camel | Camel | not in its text | -",
            "Cockatrice | Cockatrice | not in its text | -",
            "Coward | Coward | ock this turn and becomes a [Coward] in addition to its othe | type",
            "Forest | Forest | not in its text | -",
            "Homarid | Homarid | not in its text | -",
            "Illusion | Illusion | not in its text | -",
            "Island | Island | not in its text | -",
            "Jackal, Genius Geneticist | Jackal | Then put a +1/+1 counter on [Jackal]. (The copy becomes a to | name",
            "Jackal, Genius Geneticist | Jackal | ll with mana value equal to [Jackal]'s power, copy that spel | name",
            "Juggernaut | Juggernaut | not in its text | -",
            "Kor, Cause of Vengeance | Kor | not in its text | -",
            "Leviathan | Leviathan | not in its text | -",
            "Lhurgoyf | Lhurgoyf | [Lhurgoyf]'s power is equal to the | name",
            "Lizard, Connors's Curse | Lizard | Trample / [Lizard] Formula \u{2014} When Lizard,  | name",
            "Lizard, Connors's Curse | Lizard | ilities and becomes a green [Lizard] creature with base powe | type",
            "Masticore | Masticore | not in its text | -",
            "Minotaur, Roxxon CEO | Minotaur | not in its text | -",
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
            "Splinter, Aging Champion | Splinter | When [Splinter] enters, destroy up to o | name",
            "Splinter, Aging Champion | Splinter | arget tapped creature. / When [Splinter] leaves the battlefield, | name",
            "Splinter, Hamato Yoshi | Splinter | not in its text | -",
            "Splinter, Radical Rat | Splinter | not in its text | -",
            "Splinter, the Mentor | Splinter | Menace / Whenever [Splinter] or another nontoken cre | name",
            "Swamp | Swamp | not in its text | -",
            "Vulcan | Vulcan | not in its text | -",
            "Wolverine, Best There Is | Wolverine |  on him. / {1}{G}: Regenerate [Wolverine]. (The next time he woul | name",
            "Wolverine, Best There Is | Wolverine | inning of each end step, if [Wolverine] dealt damage to another | name",
            "Wolverine, Best There Is | Wolverine | thality — Double all damage [Wolverine] would deal. / At the begi | name",
            "Wolverine, Fierce Fighter | Wolverine | Haste / When [Wolverine] enters, he fights up to | name",
            "Wolverine, Fierce Fighter | Wolverine | If damage would be dealt to [Wolverine], instead that damage is | name",
            "Wraith, Vicious Vigilante | Wraith | Double strike / Fear Gas \u{2014} [Wraith] can't be blocked. | name",
        ];
        let found = own_names(true);
        assert_eq!(found, DECIDED, "\n{}\n", found.join("\n"));
        // Of every card's own one-word names, wherever its text says them, only these are read as types. No text change changes the
        // planeswalker types Garruk and Gideon (CR 612.2, 205.3j), nor the Feroz that begins the name of a Feroz's Ban token.
        let every = own_names(false);
        const TYPES: &[&str] = &[
            "Assembly-Worker",
            "Aurochs",
            "Coward",
            "Feroz, Ulgrotha's Warden",
            "Garruk, Cursed Huntsman",
            "Gideon, the Oathsworn",
            "Lizard, Connors's Curse",
            "Lukka, Coppercoat Outcast",
        ];
        let types: Vec<&str> = every.iter().filter(|line| line.ends_with("| type")).filter_map(|line| line.split(" | ").next()).collect();
        assert_eq!(types, TYPES);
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
