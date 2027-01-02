//! A token's name is set by the text that creates it (CR 111.4): the name the text gives it ("a ... token named Moloid",
//! "create Boo, a legendary ... token"), or else its subtypes followed by "Token" ("Phyrexian Hydra Token"). A definition
//! the text doesn't name is built with `token!`, which derives the name from the subtypes it writes in the text's order
//! (`CardDef::token_words`), and one it does name writes that name. Each token a card file brings (its `EXTRA`) is held
//! here to the Oracle text of the card that makes it: a derived name to the words "[subtypes] ... token" there, not
//! followed by "named", and a written name to the text naming it. A token named by a definition of the rules (CR 111.10:
//! the Roles, the Walker, an Incubator's Phyrexian Token) is held to the rule's words instead.

use cantrip_api::*;

/// The tokens CR 111.10 names, and the words a card's text makes each one with: the Role tokens by their Role (CR
/// 111.10j-r), the Walker (CR 111.10d), and the Phyrexian Token an Incubator transforms into (CR 111.10i).
const PREDEFINED_NAMED: [(&str, &str); 9] = [
    ("Cursed", "Cursed Role token"),
    ("Monster", "Monster Role token"),
    ("Royal", "Royal Role token"),
    ("Sorcerer", "Sorcerer Role token"),
    ("Virtuous", "Virtuous Role token"),
    ("Wicked", "Wicked Role token"),
    ("Young Hero", "Young Hero Role token"),
    ("Walker", "Walker token"),
    ("Phyrexian Token", "Incubator token"),
];

/// The words a type line's card types and supertypes are, which may come between a token's subtypes and "token".
const TYPE_WORDS: [&str; 9] = ["artifact", "creature", "enchantment", "land", "planeswalker", "battle", "legendary", "snow", "kindred"];

/// The color words a listed token's line may give between its power and toughness and its types, and the colors each says.
const COLOR_WORDS: [(&str, ColorSet); 6] = [
    ("white ", ColorSet::of(Color::White)),
    ("blue ", ColorSet::of(Color::Blue)),
    ("black ", ColorSet::of(Color::Black)),
    ("red ", ColorSet::of(Color::Red)),
    ("green ", ColorSet::of(Color::Green)),
    ("colorless ", ColorSet::NONE),
];

/// The keywords whose rules make a token, as the card's text says them, and the token as the rule says it, for a card printed
/// without reminder text still makes it: the keyword ability job select (CR 702.182a) and the keyword actions
/// empower Jace (CR 701.71a), amass (CR 701.47a, Orcs and Goblins) and investigate (CR 701.16a).
const KEYWORD_TOKENS: [(&str, &str); 5] = [
    ("job select", "a 1/1 colorless Hero creature token"),
    ("empower jace", "a blue Jace planeswalker token"),
    ("amass orcs", "a 0/0 black Orc Army creature token"),
    ("amass goblins", "a 0/0 black Goblin Army creature token"),
    ("investigate", "a Clue token"),
];

/// The Oracle text of a card and every face of it a token could be made by, its meld pair's combined back face among them
/// (CR 713.1a), with the text of what it brings that is no token (a prepare spell, a dungeon's rooms), and the tokens its
/// keyword actions make in the rules' words.
fn texts(card: &'static CardDef, extras: &[&'static CardDef]) -> String {
    let mut all: Vec<&str> = vec![card.text];
    all.extend(card.back.map(|b| b.text));
    all.extend(card.flip.map(|b| b.text));
    all.extend(card.adventure.map(|a| a.text));
    all.extend(card.omen.map(|o| o.text));
    all.extend(card.prepare.map(|p| p.text));
    all.extend(card.meld.map(|m| m.into.text));
    if let Some((left, right)) = card.split {
        all.extend([left.text, right.text]);
    }
    for def in extras.iter().chain([&card]).filter(|def| !is_token(def)) {
        all.push(def.text);
        all.extend(def.labels.iter().copied());
    }
    let mut text = all.join("\n");
    for (keyword, token) in KEYWORD_TOKENS {
        if text.to_lowercase().contains(keyword) {
            text.push('\n');
            text.push_str(token);
        }
    }
    text
}

/// Whether `text` makes a token whose name is its subtypes `words` (CR 111.4): "[words] [type words] token", not then
/// "named ...".
fn makes_unnamed(text: &str, words: &str) -> bool {
    let lower = text.to_lowercase();
    let words = words.to_lowercase();
    let mut from = 0;
    while let Some(at) = lower[from..].find(&words) {
        let start = from + at;
        from = start + words.len();
        // The subtypes start a word.
        if lower[..start].chars().next_back().is_some_and(char::is_alphanumeric) {
            continue;
        }
        let mut rest = &lower[from..];
        while let Some(next) = TYPE_WORDS.iter().find_map(|w| rest.strip_prefix(' ').and_then(|r| r.strip_prefix(w))) {
            rest = next;
        }
        // A list of kinds shares the one "token": "a Clue, Food, or Treasure token" names each of the three.
        while let Some(next) = [", or ", ", and ", ", ", " or ", " and "].iter().find_map(|sep| rest.strip_prefix(sep)) {
            let word = next.find(|c: char| !c.is_alphabetic()).unwrap_or(next.len());
            if word == 0 {
                break;
            }
            rest = &next[word..];
            while let Some(next) = TYPE_WORDS.iter().find_map(|w| rest.strip_prefix(' ').and_then(|r| r.strip_prefix(w))) {
                rest = next;
            }
        }
        if let Some(after) = rest.strip_prefix(" token") {
            let after = after.strip_prefix('s').unwrap_or(after);
            if !after.starts_with(" named ") && !after.starts_with(char::is_alphanumeric) {
                return true;
            }
        }
    }
    false
}

/// Whether `text` makes a token whose creature type a player chose: its definition writes a stand-in for the chosen type, and
/// the token made is named for the type that takes its place (CR 111.4).
fn makes_one_of_a_chosen_type(text: &str) -> bool {
    text.contains("creature token of the chosen color and type")
}

/// Whether `text` lists the token's characteristics apart from the "create ... token" ("Create a red and white creature token with
/// those characteristics. • 3/1 Human Warrior with trample and haste.", Outlaws' Merriment; "• 2/2 white Fox with vigilance.",
/// Genku, Future Shaper): the token is named for the types its line gives (CR 111.4), all of them, after the power and toughness
/// the line gives `def` and the color the line may give, which is then `def`'s.
fn lists_the_characteristics_of(text: &str, def: &CardDef, words: &str) -> bool {
    let (Some(power), Some(toughness)) = (def.power, def.toughness) else { return false };
    let numbers = format!("\u{2022} {power}/{toughness} ");
    let types = format!("{words} with ");
    text.contains("creature token with those characteristics")
        && text.lines().filter_map(|l| l.strip_prefix(&numbers)).any(|rest| {
            let color = COLOR_WORDS.iter().find_map(|&(word, colors)| rest.strip_prefix(word).map(|rest| (rest, colors)));
            match color {
                Some((rest, colors)) => def.colors == Some(colors) && rest.starts_with(&types),
                None => rest.starts_with(&types),
            }
        })
}

/// Whether `text` names a token `name`: "a ... token named [name]", or "create [name], a ... token"; or
/// "create a [name] token" where the token is the Oracle card of that name (CR 111.11), which the reminder text then gives a mana cost
/// ("It's a {6} artifact ...").
fn names(text: &str, name: &str) -> bool {
    text.contains(&format!("named {name}")) || text.contains(&format!("{name}, a ")) || text.contains(&format!("{name} token. (It's a {{"))
}

/// Whether `def` is a token's definition: a permanent's characteristics written in code, not a card's, an emblem's (which
/// has no card type), what a card is while face down (CR 708.2a) or a copy effect's exception.
fn is_token(def: &CardDef) -> bool {
    !def.oracle && !def.face_down && def.dungeon.is_empty() && [CardType::Artifact, CardType::Creature, CardType::Enchantment, CardType::Land, CardType::Planeswalker, CardType::Battle].iter().any(|&t| def.types.has(t)) && !def.name.contains("(copy exception)")
}

#[test]
fn token_names_are_what_the_creating_text_says() {
    let mut wrong = Vec::new();
    let mut checked = 0;
    for (card, extras) in cantrip_cards::files() {
        let text = texts(card, extras);
        let tokens = extras.iter().flat_map(|&def| std::iter::once(def).chain(def.back));
        for def in tokens.filter(|def| is_token(def)) {
            checked += 1;
            if !def.token_words.is_empty() {
                let words: Vec<&str> = def.token_words.iter().map(|s| s.name()).collect();
                let words = words.join(" ");
                if def.name != format!("{words} Token") {
                    wrong.push(format!("{}: its token {} is not named for its subtypes, {words}", card.name, def.name));
                } else if !makes_unnamed(&text, &words) && !makes_one_of_a_chosen_type(&text) && !lists_the_characteristics_of(&text, def, &words) {
                    wrong.push(format!("{}: no \"{words} ... token\" in its text names {} (written with `token!`)", card.name, def.name));
                }
            } else if let Some(&(_, said)) = PREDEFINED_NAMED.iter().find(|(name, _)| *name == def.name) {
                if !text.contains(said) && !text.to_lowercase().contains(&said.to_lowercase()) {
                    wrong.push(format!("{}: makes the predefined {} (CR 111.10) without saying \"{said}\"", card.name, def.name));
                }
            } else if !names(&text, def.name) {
                wrong.push(format!(
                    "{}: its token is written as named {:?}, which its text doesn't name; a token the text doesn't name is `token!(..)` (CR 111.4)",
                    card.name, def.name
                ));
            }
        }
    }
    assert!(checked > 100, "only {checked} token definitions found");
    assert!(wrong.is_empty(), "token names that differ from the text making them (CR 111.4):\n{}", wrong.join("\n"));
}

#[test]
fn a_list_of_kinds_before_one_token_names_each_of_them() {
    let text = "If you would create a Clue, Food, or Treasure token, instead create one of each.";
    for kind in ["Clue", "Food", "Treasure"] {
        assert!(makes_unnamed(text, kind), "{kind}");
    }
    assert!(!makes_unnamed(text, "Blood"));
    assert!(makes_unnamed("Create a Food or Treasure artifact token.", "Food"));
    // A kind in a list that never reaches "token" names nothing, and neither does one whose token is then named.
    assert!(!makes_unnamed("Sacrifice a Clue, Food, or Treasure.", "Clue"));
    assert!(!makes_unnamed("Create a Clue or Food token named Lunch.", "Clue"));
}

#[test]
fn a_token_listed_by_its_characteristics_is_held_to_its_whole_line() {
    static WARRIOR: CardDef = CardDef { types: TypeSet::of(&[CardType::Creature]), power: Some(3), toughness: Some(1), ..token!(Human Warrior) };
    static SMALL: CardDef = CardDef { power: Some(2), ..WARRIOR };
    let text = "Create a red and white creature token with those characteristics.\n\u{2022} 3/1 Human Warrior with trample and haste.";
    assert!(lists_the_characteristics_of(text, &WARRIOR, "Human Warrior"));
    // A name with a type left out or another type, other numbers, and a text that creates no token from its list.
    assert!(!lists_the_characteristics_of(text, &WARRIOR, "Warrior"));
    assert!(!lists_the_characteristics_of(text, &WARRIOR, "Human Cleric"));
    assert!(!lists_the_characteristics_of(text, &SMALL, "Human Warrior"));
    assert!(!lists_the_characteristics_of("\u{2022} 3/1 Human Warrior with trample and haste.", &WARRIOR, "Human Warrior"));
    // The line may give the color itself, and the token is then that color.
    static WHITE: CardDef = CardDef { colors: Some(ColorSet::of(Color::White)), ..WARRIOR };
    static RED: CardDef = CardDef { colors: Some(ColorSet::of(Color::Red)), ..WARRIOR };
    let colored = "Create a creature token with those characteristics.\n\u{2022} 3/1 white Human Warrior with haste.";
    assert!(lists_the_characteristics_of(colored, &WHITE, "Human Warrior"));
    assert!(!lists_the_characteristics_of(colored, &WHITE, "Warrior"));
    assert!(!lists_the_characteristics_of(colored, &WHITE, "Human Cleric"));
    assert!(!lists_the_characteristics_of(colored, &RED, "Human Warrior"));
}

#[test]
fn a_token_is_named_for_its_subtypes_in_the_texts_order() {
    static HYDRA: CardDef = CardDef { types: TypeSet::of(&[CardType::Creature]), ..token!(Phyrexian Hydra) };
    assert_eq!(HYDRA.name, "Phyrexian Hydra Token");
    assert_eq!(HYDRA.token_words, &[Subtype::Phyrexian, Subtype::Hydra]);
    assert!(HYDRA.subtypes.has(Subtype::Phyrexian) && HYDRA.subtypes.has(Subtype::Hydra));
    assert!(!HYDRA.has_cost);
    // A text change of a creature type the creating text names renames it (CR 612.2a); one of a word it doesn't, doesn't.
    let elf = Words::NONE.changed(Word::Subtype(Subtype::Hydra), Word::Subtype(Subtype::Elf));
    assert_eq!(HYDRA.token_name_under(elf), Some("Phyrexian Elf Token"));
    assert!(std::ptr::eq(HYDRA.token_name_under(elf).unwrap(), HYDRA.token_name_under(elf).unwrap()), "made once");
    let goblin = Words::NONE.changed(Word::Subtype(Subtype::Goblin), Word::Subtype(Subtype::Elf));
    assert_eq!(HYDRA.token_name_under(goblin), None);
    static TWO_WORDS: CardDef = CardDef { types: TypeSet::of(&[CardType::Creature]), ..token!(TimeLord AssemblyWorker) };
    assert_eq!(TWO_WORDS.name, "Time Lord Assembly-Worker Token");
}
